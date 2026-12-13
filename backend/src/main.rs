use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{
        ws::{Message as WsMsg, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqlitePoolOptions, FromRow, SqlitePool};
use std::sync::Arc;
use tokio::sync::broadcast;
use tower_http::{cors::CorsLayer, services::{ServeDir, ServeFile}};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
    tx: broadcast::Sender<String>,
}

#[derive(Serialize, FromRow, Clone)]
struct UserDto {
    id: i64,
    username: String,
    color: String,
}

#[derive(FromRow)]
struct UserAuthRow {
    id: i64,
    username: String,
    password_hash: String,
    color: String,
}

#[derive(Serialize, FromRow)]
struct ServerRow { id: String, name: String, abbr: String }

#[derive(Serialize, FromRow)]
struct ChannelRow { id: String, server_id: String, name: String, topic: String, kind: String }

#[derive(Serialize, FromRow)]
struct MessageRow {
    id: i64, channel_id: String, author: String, color: String,
    is_bot: i64, content: String, reply_to_id: Option<i64>, pinned: i64, created_at: String,
}

#[derive(Serialize, FromRow)]
struct ReactionRow { message_id: i64, emoji: String, count: i64 }

#[derive(Serialize)]
struct BootstrapPayload {
    servers: Vec<ServerRow>,
    channels: Vec<ChannelRow>,
    messages: Vec<MessageRow>,
    reactions: Vec<ReactionRow>,
}

#[derive(Deserialize)]
struct AuthReq {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct AuthResp {
    token: String,
    user: UserDto,
}

#[derive(Deserialize)]
struct CreateMessageReq {
    channel_id: String,
    content: String,
    reply_to_id: Option<i64>,
}

#[derive(Deserialize)]
struct ReactReq { emoji: String }

fn hash_password(pw: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .expect("hash error")
        .to_string()
}

fn verify_password(pw: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else { return false; };
    Argon2::default().verify_password(pw.as_bytes(), &parsed).is_ok()
}

async fn get_auth_user(db: &SqlitePool, headers: &HeaderMap) -> Option<UserDto> {
    let auth = headers.get("authorization")?.to_str().ok()?;
    let token = auth.strip_prefix("Bearer ")?;
    sqlx::query_as::<_, UserDto>(
        "SELECT u.id, u.username, u.color FROM sessions s JOIN users u ON s.user_id = u.id WHERE s.token = ?"
    )
    .bind(token)
    .fetch_optional(db)
    .await
    .ok()?
}

#[tokio::main]
async fn main() {
    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite:rustcord.db?mode=rwc")
        .await
        .expect("Không thể kết nối SQLite");

    sqlx::raw_sql(include_str!("../migrations/001_init.sql"))
        .execute(&db)
        .await
        .expect("Lỗi khởi tạo bảng SQLite");

    // Seed demo user Ferris / 123456 nếu chưa có
    let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM users WHERE username = 'Ferris'")
        .fetch_optional(&db)
        .await
        .unwrap_or(None);
    if exists.is_none() {
        let hash = hash_password("123456");
        let _ = sqlx::query("INSERT INTO users (username, password_hash, color) VALUES ('Ferris', ?, '#f97316')")
            .bind(hash)
            .execute(&db)
            .await;
    }

    let (tx, _) = broadcast::channel::<String>(128);
    let state = Arc::new(AppState { db, tx });

    let app = Router::new()
        .route("/api/register", post(register))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/me", get(me))
        .route("/api/bootstrap", get(bootstrap))
        .route("/api/messages", post(create_message))
        .route("/api/messages/:id/react", post(toggle_reaction))
        .route("/api/messages/:id/pin", post(toggle_pin))
        .route("/ws", get(ws_handler))
        .fallback_service(ServeDir::new("dist").fallback(ServeFile::new("dist/index.html")))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("RustCord Fullstack đang chạy tại http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AuthReq>,
) -> Result<Json<AuthResp>, (StatusCode, String)> {
    let username = req.username.trim();
    if username.len() < 2 || req.password.len() < 4 {
        return Err((StatusCode::BAD_REQUEST, "Tên tối thiểu 2 ký tự và mật khẩu >= 4 ký tự".into()));
    }
    let palette = ["#5865f2", "#23a55a", "#f97316", "#ec4899", "#00a8fc"];
    let color = palette[username.len() % palette.len()];
    let hash = hash_password(&req.password);

    let res = sqlx::query("INSERT INTO users (username, password_hash, color) VALUES (?, ?, ?)")
        .bind(username)
        .bind(hash)
        .bind(color)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::CONFLICT, "Tên tài khoản đã tồn tại".into()))?;

    let user_id = res.last_insert_rowid();
    let token = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO sessions (token, user_id) VALUES (?, ?)")
        .bind(&token)
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi tạo session".into()))?;

    Ok(Json(AuthResp {
        token,
        user: UserDto { id: user_id, username: username.to_string(), color: color.to_string() },
    }))
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AuthReq>,
) -> Result<Json<AuthResp>, (StatusCode, String)> {
    let row = sqlx::query_as::<_, UserAuthRow>(
        "SELECT id, username, password_hash, color FROM users WHERE username = ?"
    )
    .bind(req.username.trim())
    .fetch_optional(&state.db)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi database".into()))?
    .ok_or((StatusCode::UNAUTHORIZED, "Sai tên đăng nhập hoặc mật khẩu".into()))?;

    if !verify_password(&req.password, &row.password_hash) {
        return Err((StatusCode::UNAUTHORIZED, "Sai tên đăng nhập hoặc mật khẩu".into()));
    }

    let token = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO sessions (token, user_id) VALUES (?, ?)")
        .bind(&token)
        .bind(row.id)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi tạo session".into()))?;

    Ok(Json(AuthResp {
        token,
        user: UserDto { id: row.id, username: row.username, color: row.color },
    }))
}

async fn logout(State(state): State<Arc<AppState>>, headers: HeaderMap) -> StatusCode {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(token) = auth.strip_prefix("Bearer ") {
            let _ = sqlx::query("DELETE FROM sessions WHERE token = ?").bind(token).execute(&state.db).await;
        }
    }
    StatusCode::OK
}

async fn me(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Result<Json<UserDto>, StatusCode> {
    get_auth_user(&state.db, &headers).await.map(Json).ok_or(StatusCode::UNAUTHORIZED)
}

async fn bootstrap(State(state): State<Arc<AppState>>) -> Json<BootstrapPayload> {
    let servers = sqlx::query_as::<_, ServerRow>("SELECT id, name, abbr FROM servers")
        .fetch_all(&state.db).await.unwrap_or_default();
    let channels = sqlx::query_as::<_, ChannelRow>("SELECT id, server_id, name, topic, kind FROM channels")
        .fetch_all(&state.db).await.unwrap_or_default();
    let messages = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, author, color, is_bot, content, reply_to_id, pinned, created_at FROM messages ORDER BY id ASC"
    ).fetch_all(&state.db).await.unwrap_or_default();
    let reactions = sqlx::query_as::<_, ReactionRow>("SELECT message_id, emoji, count FROM reactions")
        .fetch_all(&state.db).await.unwrap_or_default();

    Json(BootstrapPayload { servers, channels, messages, reactions })
}

async fn create_message(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<CreateMessageReq>,
) -> Result<Json<MessageRow>, StatusCode> {
    let user = get_auth_user(&state.db, &headers).await.ok_or(StatusCode::UNAUTHORIZED)?;

    let res = sqlx::query(
        "INSERT INTO messages (channel_id, author, color, content, reply_to_id) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&req.channel_id)
    .bind(&user.username)
    .bind(&user.color)
    .bind(&req.content)
    .bind(req.reply_to_id)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let id = res.last_insert_rowid();
    let row = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, author, color, is_bot, content, reply_to_id, pinned, created_at FROM messages WHERE id = ?"
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = state.tx.send(serde_json::json!({ "type": "new_message", "message": &row }).to_string());
    Ok(Json(row))
}

async fn toggle_reaction(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<ReactReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let _user = get_auth_user(&state.db, &headers).await.ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query(
        "INSERT INTO reactions (message_id, emoji, count) VALUES (?, ?, 1) ON CONFLICT(message_id, emoji) DO UPDATE SET count = count + 1"
    )
    .bind(id)
    .bind(&req.emoji)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = state.tx.send(serde_json::json!({ "type": "refresh" }).to_string());
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn toggle_pin(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let _user = get_auth_user(&state.db, &headers).await.ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("UPDATE messages SET pinned = CASE WHEN pinned = 1 THEN 0 ELSE 1 END WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = state.tx.send(serde_json::json!({ "type": "refresh" }).to_string());
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(WsMsg::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(_)) = receiver.next().await {}
    send_task.abort();
}

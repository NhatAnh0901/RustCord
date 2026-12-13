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
    routing::{delete, get, patch, post},
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqlitePoolOptions, FromRow, SqlitePool};
use std::sync::Arc;
use tokio::sync::broadcast;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};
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
    display_name: String,
    bio: String,
    custom_status: String,
    status: String,
    color: String,
    avatar_url: String,
}

#[derive(FromRow)]
struct UserAuthRow {
    id: i64,
    username: String,
    password_hash: String,
    display_name: String,
    bio: String,
    custom_status: String,
    status: String,
    color: String,
    avatar_url: String,
}

#[derive(Serialize, FromRow)]
struct ServerRow {
    id: String,
    name: String,
    abbr: String,
    owner_id: i64,
    invite_code: String,
}

#[derive(Serialize, FromRow)]
struct ServerMemberRow {
    server_id: String,
    user_id: i64,
    username: String,
    display_name: String,
    bio: String,
    custom_status: String,
    status: String,
    color: String,
    avatar_url: String,
    role: String,
}

#[derive(Serialize, FromRow)]
struct ChannelRow {
    id: String,
    server_id: String,
    name: String,
    topic: String,
    kind: String,
}

#[derive(Serialize, FromRow)]
struct MessageRow {
    id: i64,
    channel_id: String,
    user_id: i64,
    author: String,
    color: String,
    content: String,
    reply_to_id: Option<i64>,
    pinned: i64,
    edited: i64,
    created_at: String,
}

#[derive(Serialize, FromRow)]
struct ReactionRow {
    message_id: i64,
    emoji: String,
    count: i64,
}

#[derive(Serialize, FromRow)]
struct FriendRow {
    friendship_id: i64,
    user_id: i64,
    friend_id: i64,
    status: String,
    other_id: i64,
    username: String,
    display_name: String,
    bio: String,
    custom_status: String,
    user_status: String,
    color: String,
    avatar_url: String,
    incoming: i64,
}

#[derive(Serialize, FromRow)]
struct DmMessageRow {
    id: i64,
    sender_id: i64,
    receiver_id: i64,
    sender_name: String,
    sender_color: String,
    content: String,
    created_at: String,
}

#[derive(Serialize)]
struct BootstrapPayload {
    user: UserDto,
    servers: Vec<ServerRow>,
    channels: Vec<ChannelRow>,
    server_members: Vec<ServerMemberRow>,
    messages: Vec<MessageRow>,
    reactions: Vec<ReactionRow>,
    friends: Vec<FriendRow>,
    dm_messages: Vec<DmMessageRow>,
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
struct ProfileReq {
    display_name: String,
    bio: String,
    custom_status: String,
    status: String,
    color: String,
    avatar_url: String,
}

#[derive(Deserialize)]
struct CreateServerReq {
    name: String,
    abbr: String,
}

#[derive(Deserialize)]
struct JoinServerReq {
    invite_code: String,
}

#[derive(Deserialize)]
struct CreateChannelReq {
    name: String,
    topic: String,
    kind: String,
}

#[derive(Deserialize)]
struct CreateMessageReq {
    channel_id: String,
    content: String,
    reply_to_id: Option<i64>,
}

#[derive(Deserialize)]
struct EditMessageReq {
    content: String,
}

#[derive(Deserialize)]
struct ReactReq {
    emoji: String,
}

#[derive(Deserialize)]
struct FriendReq {
    username: String,
}

#[derive(Deserialize)]
struct SendDmReq {
    content: String,
}

fn hash_password(pw: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .expect("hash error")
        .to_string()
}

fn verify_password(pw: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default().verify_password(pw.as_bytes(), &parsed).is_ok()
}

async fn get_auth_user(db: &SqlitePool, headers: &HeaderMap) -> Option<UserDto> {
    let auth = headers.get("authorization")?.to_str().ok()?;
    let token = auth.strip_prefix("Bearer ")?;
    sqlx::query_as::<_, UserDto>(
        "SELECT u.id, u.username, u.display_name, u.bio, u.custom_status, u.status, u.color, u.avatar_url
         FROM sessions s JOIN users u ON s.user_id = u.id WHERE s.token = ?",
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

    let (tx, _) = broadcast::channel::<String>(256);
    let state = Arc::new(AppState { db, tx });

    let app = Router::new()
        .route("/api/register", post(register))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/me", get(me))
        .route("/api/profile", post(update_profile))
        .route("/api/bootstrap", get(bootstrap))
        .route("/api/servers", post(create_server))
        .route("/api/servers/join", post(join_server))
        .route("/api/servers/:id", delete(delete_server))
        .route("/api/servers/:id/channels", post(create_channel))
        .route("/api/messages", post(create_message))
        .route("/api/messages/:id", patch(edit_message).delete(delete_message))
        .route("/api/messages/:id/react", post(toggle_reaction))
        .route("/api/messages/:id/pin", post(toggle_pin))
        .route("/api/friends/request", post(send_friend_request))
        .route("/api/friends/:id/accept", post(accept_friend))
        .route("/api/friends/:id/remove", post(remove_friend))
        .route("/api/dms/:friend_id", post(send_dm))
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
        return Err((
            StatusCode::BAD_REQUEST,
            "Tên tối thiểu 2 ký tự và mật khẩu >= 4 ký tự".into(),
        ));
    }
    let palette = ["#5865f2", "#23a55a", "#f97316", "#ec4899", "#00a8fc"];
    let color = palette[username.len() % palette.len()];
    let hash = hash_password(&req.password);

    let res = sqlx::query(
        "INSERT INTO users (username, password_hash, display_name, color) VALUES (?, ?, ?, ?)",
    )
    .bind(username)
    .bind(hash)
    .bind(username)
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
        user: UserDto {
            id: user_id,
            username: username.to_string(),
            display_name: username.to_string(),
            bio: String::new(),
            custom_status: String::new(),
            status: "online".to_string(),
            color: color.to_string(),
            avatar_url: String::new(),
        },
    }))
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AuthReq>,
) -> Result<Json<AuthResp>, (StatusCode, String)> {
    let row = sqlx::query_as::<_, UserAuthRow>(
        "SELECT id, username, password_hash, display_name, bio, custom_status, status, color, avatar_url
         FROM users WHERE username = ?",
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
        user: UserDto {
            id: row.id,
            username: row.username,
            display_name: row.display_name,
            bio: row.bio,
            custom_status: row.custom_status,
            status: row.status,
            color: row.color,
            avatar_url: row.avatar_url,
        },
    }))
}

async fn logout(State(state): State<Arc<AppState>>, headers: HeaderMap) -> StatusCode {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(token) = auth.strip_prefix("Bearer ") {
            let _ = sqlx::query("DELETE FROM sessions WHERE token = ?")
                .bind(token)
                .execute(&state.db)
                .await;
        }
    }
    StatusCode::OK
}

async fn me(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Result<Json<UserDto>, StatusCode> {
    get_auth_user(&state.db, &headers)
        .await
        .map(Json)
        .ok_or(StatusCode::UNAUTHORIZED)
}

async fn update_profile(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<ProfileReq>,
) -> Result<Json<UserDto>, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let display_name = if req.display_name.trim().is_empty() {
        user.username.clone()
    } else {
        req.display_name.trim().to_string()
    };

    sqlx::query(
        "UPDATE users SET display_name = ?, bio = ?, custom_status = ?, status = ?, color = ?, avatar_url = ? WHERE id = ?",
    )
    .bind(&display_name)
    .bind(req.bio.trim())
    .bind(req.custom_status.trim())
    .bind(req.status.trim())
    .bind(req.color.trim())
    .bind(req.avatar_url.trim())
    .bind(user.id)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let updated = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(Json(updated))
}

async fn bootstrap(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<BootstrapPayload>, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let servers = sqlx::query_as::<_, ServerRow>(
        "SELECT s.id, s.name, s.abbr, s.owner_id, s.invite_code
         FROM servers s
         JOIN server_members sm ON s.id = sm.server_id
         WHERE sm.user_id = ?
         ORDER BY s.created_at ASC",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let channels = sqlx::query_as::<_, ChannelRow>(
        "SELECT c.id, c.server_id, c.name, c.topic, c.kind
         FROM channels c
         JOIN server_members sm ON c.server_id = sm.server_id
         WHERE sm.user_id = ?",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let server_members = sqlx::query_as::<_, ServerMemberRow>(
        "SELECT sm.server_id, u.id AS user_id, u.username, u.display_name, u.bio, u.custom_status, u.status, u.color, u.avatar_url, sm.role
         FROM server_members sm
         JOIN users u ON sm.user_id = u.id
         WHERE sm.server_id IN (SELECT server_id FROM server_members WHERE user_id = ?)",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let messages = sqlx::query_as::<_, MessageRow>(
        "SELECT m.id, m.channel_id, m.user_id, COALESCE(NULLIF(u.display_name, ''), m.author) AS author, COALESCE(u.color, m.color) AS color, m.content, m.reply_to_id, m.pinned, m.edited, m.created_at
         FROM messages m
         LEFT JOIN users u ON m.user_id = u.id
         ORDER BY m.id ASC",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let reactions = sqlx::query_as::<_, ReactionRow>("SELECT message_id, emoji, count FROM reactions")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let friends = sqlx::query_as::<_, FriendRow>(
        "SELECT f.id AS friendship_id, f.user_id, f.friend_id, f.status,
                CASE WHEN f.user_id = ? THEN f.friend_id ELSE f.user_id END AS other_id,
                u.username, u.display_name, u.bio, u.custom_status, u.status AS user_status, u.color, u.avatar_url,
                CASE WHEN f.friend_id = ? AND f.status = 'pending' THEN 1 ELSE 0 END AS incoming
         FROM friendships f
         JOIN users u ON u.id = (CASE WHEN f.user_id = ? THEN f.friend_id ELSE f.user_id END)
         WHERE f.user_id = ? OR f.friend_id = ?",
    )
    .bind(user.id)
    .bind(user.id)
    .bind(user.id)
    .bind(user.id)
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let dm_messages = sqlx::query_as::<_, DmMessageRow>(
        "SELECT d.id, d.sender_id, d.receiver_id,
                COALESCE(NULLIF(u.display_name, ''), u.username) AS sender_name,
                u.color AS sender_color, d.content, d.created_at
         FROM dm_messages d
         JOIN users u ON d.sender_id = u.id
         WHERE d.sender_id = ? OR d.receiver_id = ?
         ORDER BY d.id ASC",
    )
    .bind(user.id)
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    Ok(Json(BootstrapPayload {
        user,
        servers,
        channels,
        server_members,
        messages,
        reactions,
        friends,
        dm_messages,
    }))
}

async fn create_server(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<CreateServerReq>,
) -> Result<Json<ServerRow>, (StatusCode, String)> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".into()))?;
    let name = req.name.trim();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Tên máy chủ không được trống".into()));
    }
    let abbr = if req.abbr.trim().is_empty() {
        name.chars().next().unwrap_or('S').to_string().to_uppercase()
    } else {
        req.abbr.trim().chars().take(2).collect()
    };

    let server_id = format!("srv-{}", &Uuid::new_v4().to_string()[..8]);
    let invite_code = format!("RC-{}", &Uuid::new_v4().to_string()[..6].to_uppercase());
    let text_ch_id = format!("ch-{}", &Uuid::new_v4().to_string()[..8]);
    let voice_ch_id = format!("vc-{}", &Uuid::new_v4().to_string()[..8]);

    sqlx::query("INSERT INTO servers (id, name, abbr, owner_id, invite_code) VALUES (?, ?, ?, ?, ?)")
        .bind(&server_id)
        .bind(name)
        .bind(&abbr)
        .bind(user.id)
        .bind(&invite_code)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi tạo máy chủ".into()))?;

    sqlx::query("INSERT INTO server_members (server_id, user_id, role) VALUES (?, ?, 'owner')")
        .bind(&server_id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .ok();

    sqlx::query("INSERT INTO channels (id, server_id, name, topic, kind) VALUES (?, ?, 'general', 'Kênh trò chuyện chung', 'text')")
        .bind(&text_ch_id)
        .bind(&server_id)
        .execute(&state.db)
        .await
        .ok();

    sqlx::query("INSERT INTO channels (id, server_id, name, topic, kind) VALUES (?, ?, 'Phòng Chờ', '', 'voice')")
        .bind(&voice_ch_id)
        .bind(&server_id)
        .execute(&state.db)
        .await
        .ok();

    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(Json(ServerRow {
        id: server_id,
        name: name.to_string(),
        abbr,
        owner_id: user.id,
        invite_code,
    }))
}

async fn join_server(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<JoinServerReq>,
) -> Result<Json<ServerRow>, (StatusCode, String)> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".into()))?;
    let code = req.invite_code.trim().to_uppercase();
    let srv = sqlx::query_as::<_, ServerRow>(
        "SELECT id, name, abbr, owner_id, invite_code FROM servers WHERE UPPER(invite_code) = ?",
    )
    .bind(&code)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "DB error".into()))?
    .ok_or((StatusCode::NOT_FOUND, "Mã mời không tồn tại".into()))?;

    sqlx::query("INSERT OR IGNORE INTO server_members (server_id, user_id, role) VALUES (?, ?, 'member')")
        .bind(&srv.id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .ok();

    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(Json(srv))
}

async fn delete_server(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("DELETE FROM servers WHERE id = ? AND owner_id = ?")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn create_channel(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(server_id): Path<String>,
    Json(req): Json<CreateChannelReq>,
) -> Result<StatusCode, StatusCode> {
    let _user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let name = req.name.trim().to_lowercase().replace(' ', "-");
    if name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let ch_id = format!("ch-{}", &Uuid::new_v4().to_string()[..8]);
    let kind = if req.kind == "voice" { "voice" } else { "text" };

    sqlx::query("INSERT INTO channels (id, server_id, name, topic, kind) VALUES (?, ?, ?, ?, ?)")
        .bind(&ch_id)
        .bind(&server_id)
        .bind(&name)
        .bind(req.topic.trim())
        .bind(kind)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn create_message(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<CreateMessageReq>,
) -> Result<StatusCode, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if req.content.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let author = if user.display_name.is_empty() {
        user.username
    } else {
        user.display_name
    };
    sqlx::query(
        "INSERT INTO messages (channel_id, user_id, author, color, content, reply_to_id) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&req.channel_id)
    .bind(user.id)
    .bind(&author)
    .bind(&user.color)
    .bind(req.content.trim())
    .bind(req.reply_to_id)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn edit_message(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<EditMessageReq>,
) -> Result<StatusCode, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("UPDATE messages SET content = ?, edited = 1 WHERE id = ? AND user_id = ?")
        .bind(req.content.trim())
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn delete_message(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("DELETE FROM messages WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn toggle_reaction(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<ReactReq>,
) -> Result<StatusCode, StatusCode> {
    let _user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query(
        "INSERT INTO reactions (message_id, emoji, count) VALUES (?, ?, 1) ON CONFLICT(message_id, emoji) DO UPDATE SET count = count + 1",
    )
    .bind(id)
    .bind(&req.emoji)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn toggle_pin(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    let _user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("UPDATE messages SET pinned = CASE WHEN pinned = 1 THEN 0 ELSE 1 END WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn send_friend_request(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<FriendReq>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".into()))?;
    let target_name = req.username.trim();
    let target: Option<(i64,)> = sqlx::query_as("SELECT id FROM users WHERE LOWER(username) = LOWER(?)")
        .bind(target_name)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "DB error".into()))?;

    let Some((target_id,)) = target else {
        return Err((StatusCode::NOT_FOUND, "Không tìm thấy người dùng này".into()));
    };
    if target_id == user.id {
        return Err((StatusCode::BAD_REQUEST, "Không thể tự kết bạn với chính mình".into()));
    }

    let existing: Option<(i64,)> = sqlx::query_as(
        "SELECT id FROM friendships WHERE (user_id = ? AND friend_id = ?) OR (user_id = ? AND friend_id = ?)",
    )
    .bind(user.id)
    .bind(target_id)
    .bind(target_id)
    .bind(user.id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    if existing.is_some() {
        return Err((StatusCode::CONFLICT, "Đã gửi lời mời hoặc đã là bạn bè".into()));
    }

    sqlx::query("INSERT INTO friendships (user_id, friend_id, status) VALUES (?, ?, 'pending')")
        .bind(user.id)
        .bind(target_id)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi gửi lời mời".into()))?;

    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn accept_friend(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("UPDATE friendships SET status = 'accepted' WHERE id = ? AND friend_id = ?")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn remove_friend(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("DELETE FROM friendships WHERE id = ? AND (user_id = ? OR friend_id = ?)")
        .bind(id)
        .bind(user.id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
}

async fn send_dm(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(friend_id): Path<i64>,
    Json(req): Json<SendDmReq>,
) -> Result<StatusCode, StatusCode> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if req.content.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    sqlx::query("INSERT INTO dm_messages (sender_id, receiver_id, content) VALUES (?, ?, ?)")
        .bind(user.id)
        .bind(friend_id)
        .bind(req.content.trim())
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.tx.send(r#"{"type":"refresh"}"#.to_string());
    Ok(StatusCode::OK)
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

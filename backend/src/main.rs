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
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions},
    FromRow, PgPool,
};
use std::{str::FromStr, sync::Arc};
use tokio::sync::broadcast;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: PgPool,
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
    banner_color: String,
    banner_url: String,
    avatar_frame: String,
    name_effect: String,
    profile_effect: String,
    profile_theme: String,
    badges: String,
    pronouns: String,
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
    banner_color: String,
    banner_url: String,
    avatar_frame: String,
    name_effect: String,
    profile_effect: String,
    profile_theme: String,
    badges: String,
    pronouns: String,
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
    banner_color: String,
    banner_url: String,
    avatar_frame: String,
    name_effect: String,
    profile_effect: String,
    profile_theme: String,
    badges: String,
    pronouns: String,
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
    banner_color: String,
    banner_url: String,
    avatar_frame: String,
    name_effect: String,
    profile_effect: String,
    profile_theme: String,
    badges: String,
    pronouns: String,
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
    banner_color: String,
    banner_url: String,
    avatar_frame: String,
    name_effect: String,
    profile_effect: String,
    profile_theme: String,
    badges: String,
    pronouns: String,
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
struct SendMessageReq {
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
struct FriendRequestReq {
    username: String,
}

#[derive(Deserialize)]
struct SendDmReq {
    content: String,
}

fn extract_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.trim().to_string())
}

async fn get_auth_user(db: &PgPool, headers: &HeaderMap) -> Result<UserDto, StatusCode> {
    let token = extract_token(headers).ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query_as::<_, UserDto>(
        "SELECT u.id, u.username, u.display_name, u.bio, u.custom_status, u.status, u.color, u.avatar_url,
                u.banner_color, u.banner_url, u.avatar_frame, u.name_effect, u.profile_effect, u.profile_theme, u.badges, u.pronouns
         FROM sessions s
         JOIN users u ON u.id = s.user_id
         WHERE s.token = $1",
    )
    .bind(token)
    .fetch_optional(db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)
}

#[tokio::main]
async fn main() {
    let db_url = std::env::var("DATABASE_URL")
        .expect("Thiếu biến môi trường DATABASE_URL (chuỗi kết nối PostgreSQL từ Supabase)");

    let connect_opts = PgConnectOptions::from_str(&db_url)
        .expect("DATABASE_URL không hợp lệ")
        .statement_cache_capacity(0);

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect_with(connect_opts)
        .await
        .expect("Không thể kết nối tới Supabase PostgreSQL");

    sqlx::raw_sql(include_str!("../migrations/001_init.sql"))
        .execute(&pool)
        .await
        .expect("Không thể chạy migration PostgreSQL");

    let alter_stmts = [
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS banner_color TEXT NOT NULL DEFAULT 'linear-gradient(135deg, #5865f2, #ec4899)'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS banner_url TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS avatar_frame TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS name_effect TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS profile_effect TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS profile_theme TEXT NOT NULL DEFAULT 'liquid-dark'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS badges TEXT NOT NULL DEFAULT 'rustacean'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS pronouns TEXT NOT NULL DEFAULT ''",
    ];
    for stmt in alter_stmts {
        let _ = sqlx::query(stmt).execute(&pool).await;
    }

    let (tx, _rx) = broadcast::channel::<String>(256);
    let state = Arc::new(AppState { db: pool, tx });

    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "../frontend/dist".to_string());
    let index_file = format!("{}/index.html", static_dir);

    let app = Router::new()
        .route("/api/register", post(register))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/me", get(get_me))
        .route("/api/profile", patch(update_profile))
        .route("/api/users/:id", get(get_user_by_id))
        .route("/api/bootstrap", get(bootstrap))
        .route("/api/servers", post(create_server))
        .route("/api/servers/join", post(join_server))
        .route("/api/servers/:id", delete(delete_server))
        .route("/api/servers/:id/leave", post(leave_server))
        .route("/api/servers/:id/channels", post(create_channel))
        .route("/api/channels/:id", delete(delete_channel))
        .route("/api/messages", post(send_message))
        .route("/api/messages/:id", patch(edit_message).delete(delete_message))
        .route("/api/messages/:id/react", post(toggle_reaction))
        .route("/api/messages/:id/pin", post(toggle_pin))
        .route("/api/friends/request", post(send_friend_request))
        .route("/api/friends/:id/accept", post(accept_friend_request))
        .route("/api/friends/:id/remove", post(remove_friend))
        .route("/api/dms/:friend_id", post(send_dm))
        .route("/ws", get(ws_handler))
        .fallback_service(ServeDir::new(&static_dir).not_found_service(ServeFile::new(index_file)))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    println!("RustCord Fullstack (Supabase PostgreSQL) đang chạy tại http://{}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AuthReq>,
) -> Result<Json<AuthResp>, (StatusCode, String)> {
    let username = req.username.trim().to_string();
    if username.len() < 2 || req.password.len() < 4 {
        return Err((StatusCode::BAD_REQUEST, "Tên tối thiểu 2 ký tự, mật khẩu tối thiểu 4 ký tự".into()));
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(req.password.as_bytes(), &salt)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Hash error".into()))?
        .to_string();

    let colors = ["#5865f2", "#eb459e", "#3ba55d", "#faa61a", "#ed4245", "#00b0f4"];
    let color = colors[username.len() % colors.len()];

    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, display_name, color) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(&username)
    .bind(&hash)
    .bind(&username)
    .bind(color)
    .fetch_one(&state.db)
    .await
    .map_err(|_| (StatusCode::CONFLICT, "Tên đăng nhập đã tồn tại".into()))?;

    let token = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO sessions (token, user_id) VALUES ($1, $2)")
        .bind(&token)
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Session error".into()))?;

    let user = sqlx::query_as::<_, UserDto>(
        "SELECT id, username, display_name, bio, custom_status, status, color, avatar_url,
                banner_color, banner_url, avatar_frame, name_effect, profile_effect, profile_theme, badges, pronouns
         FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Fetch user error".into()))?;

    let _ = state.tx.send("refresh".to_string());
    Ok(Json(AuthResp { token, user }))
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AuthReq>,
) -> Result<Json<AuthResp>, (StatusCode, String)> {
    let username = req.username.trim().to_string();
    let row = sqlx::query_as::<_, UserAuthRow>(
        "SELECT id, username, password_hash, display_name, bio, custom_status, status, color, avatar_url,
                banner_color, banner_url, avatar_frame, name_effect, profile_effect, profile_theme, badges, pronouns
         FROM users WHERE username = $1",
    )
    .bind(&username)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "DB error".into()))?
    .ok_or((StatusCode::UNAUTHORIZED, "Sai tên đăng nhập hoặc mật khẩu".into()))?;

    let parsed_hash = PasswordHash::new(&row.password_hash)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Hash parse error".into()))?;
    Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed_hash)
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Sai tên đăng nhập hoặc mật khẩu".into()))?;

    let token = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO sessions (token, user_id) VALUES ($1, $2)")
        .bind(&token)
        .bind(row.id)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Session error".into()))?;

    let _ = sqlx::query("UPDATE users SET status = 'online' WHERE id = $1")
        .bind(row.id)
        .execute(&state.db)
        .await;

    let user = UserDto {
        id: row.id,
        username: row.username,
        display_name: row.display_name,
        bio: row.bio,
        custom_status: row.custom_status,
        status: "online".to_string(),
        color: row.color,
        avatar_url: row.avatar_url,
        banner_color: row.banner_color,
        banner_url: row.banner_url,
        avatar_frame: row.avatar_frame,
        name_effect: row.name_effect,
        profile_effect: row.profile_effect,
        profile_theme: row.profile_theme,
        badges: row.badges,
        pronouns: row.pronouns,
    };

    let _ = state.tx.send("refresh".to_string());
    Ok(Json(AuthResp { token, user }))
}

async fn logout(State(state): State<Arc<AppState>>, headers: HeaderMap) -> StatusCode {
    if let Some(token) = extract_token(&headers) {
        let _ = sqlx::query("DELETE FROM sessions WHERE token = $1")
            .bind(token)
            .execute(&state.db)
            .await;
    }
    StatusCode::NO_CONTENT
}

async fn get_me(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<UserDto>, StatusCode> {
    let user = get_auth_user(&state.db, &headers).await?;
    Ok(Json(user))
}

async fn get_user_by_id(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<UserDto>, StatusCode> {
    let _ = get_auth_user(&state.db, &headers).await?;
    let user = sqlx::query_as::<_, UserDto>(
        "SELECT id, username, display_name, bio, custom_status, status, color, avatar_url,
                banner_color, banner_url, avatar_frame, name_effect, profile_effect, profile_theme, badges, pronouns
         FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(user))
}

async fn update_profile(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<ProfileReq>,
) -> Result<Json<UserDto>, StatusCode> {
    let user = get_auth_user(&state.db, &headers).await?;
    let display_name = if req.display_name.trim().is_empty() {
        user.username.clone()
    } else {
        req.display_name.trim().to_string()
    };

    sqlx::query(
        "UPDATE users SET display_name = $1, bio = $2, custom_status = $3, status = $4, color = $5, avatar_url = $6,
                          banner_color = $7, banner_url = $8, avatar_frame = $9, name_effect = $10, profile_effect = $11,
                          profile_theme = $12, badges = $13, pronouns = $14
         WHERE id = $15",
    )
    .bind(&display_name)
    .bind(req.bio.trim())
    .bind(req.custom_status.trim())
    .bind(req.status.trim())
    .bind(req.color.trim())
    .bind(req.avatar_url.trim())
    .bind(req.banner_color.trim())
    .bind(req.banner_url.trim())
    .bind(req.avatar_frame.trim())
    .bind(req.name_effect.trim())
    .bind(req.profile_effect.trim())
    .bind(req.profile_theme.trim())
    .bind(req.badges.trim())
    .bind(req.pronouns.trim())
    .bind(user.id)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let updated = get_auth_user(&state.db, &headers).await?;
    let _ = state.tx.send("refresh".to_string());
    Ok(Json(updated))
}

async fn bootstrap(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<BootstrapPayload>, StatusCode> {
    let user = get_auth_user(&state.db, &headers).await?;

    let servers = sqlx::query_as::<_, ServerRow>(
        "SELECT s.id, s.name, s.abbr, s.owner_id, s.invite_code
         FROM servers s
         JOIN server_members sm ON sm.server_id = s.id
         WHERE sm.user_id = $1
         ORDER BY s.created_at ASC",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let channels = sqlx::query_as::<_, ChannelRow>(
        "SELECT c.id, c.server_id, c.name, c.topic, c.kind
         FROM channels c
         JOIN server_members sm ON sm.server_id = c.server_id
         WHERE sm.user_id = $1
         ORDER BY c.kind ASC, c.name ASC",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let server_members = sqlx::query_as::<_, ServerMemberRow>(
        "SELECT sm.server_id, u.id AS user_id, u.username, u.display_name, u.bio, u.custom_status, u.status, u.color, u.avatar_url,
                u.banner_color, u.banner_url, u.avatar_frame, u.name_effect, u.profile_effect, u.profile_theme, u.badges, u.pronouns,
                sm.role
         FROM server_members sm
         JOIN users u ON u.id = sm.user_id
         WHERE sm.server_id IN (SELECT server_id FROM server_members WHERE user_id = $1)",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let messages = sqlx::query_as::<_, MessageRow>(
        "SELECT m.id, m.channel_id, m.user_id, m.author, m.color, m.content, m.reply_to_id, m.pinned, m.edited, m.created_at
         FROM messages m
         JOIN channels c ON c.id = m.channel_id
         JOIN server_members sm ON sm.server_id = c.server_id
         WHERE sm.user_id = $1
         ORDER BY m.id ASC",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let reactions = sqlx::query_as::<_, ReactionRow>(
        "SELECT message_id, emoji, count FROM reactions",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let friends = sqlx::query_as::<_, FriendRow>(
        "SELECT f.id AS friendship_id, f.user_id, f.friend_id, f.status,
                u.id AS other_id, u.username, u.display_name, u.bio, u.custom_status,
                u.status AS user_status, u.color, u.avatar_url,
                u.banner_color, u.banner_url, u.avatar_frame, u.name_effect, u.profile_effect, u.profile_theme, u.badges, u.pronouns,
                CASE WHEN f.friend_id = $1 THEN 1::BIGINT ELSE 0::BIGINT END AS incoming
         FROM friendships f
         JOIN users u ON u.id = CASE WHEN f.user_id = $1 THEN f.friend_id ELSE f.user_id END
         WHERE f.user_id = $1 OR f.friend_id = $1
         ORDER BY f.id DESC",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let dm_messages = sqlx::query_as::<_, DmMessageRow>(
        "SELECT d.id, d.sender_id, d.receiver_id,
                CASE WHEN u.display_name != '' THEN u.display_name ELSE u.username END AS sender_name,
                u.color AS sender_color, d.content, d.created_at
         FROM dm_messages d
         JOIN users u ON u.id = d.sender_id
         WHERE d.sender_id = $1 OR d.receiver_id = $1
         ORDER BY d.id ASC",
    )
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
) -> Result<Json<ServerRow>, StatusCode> {
    let user = get_auth_user(&state.db, &headers).await?;
    let name = req.name.trim();
    if name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let id = format!("srv-{}", &Uuid::new_v4().to_string()[..8]);
    let abbr = if req.abbr.trim().is_empty() {
        name.chars().take(2).collect::<String>().to_uppercase()
    } else {
        req.abbr.trim().chars().take(4).collect::<String>().to_uppercase()
    };
    let invite_code = Uuid::new_v4().to_string()[..6].to_uppercase();

    sqlx::query("INSERT INTO servers (id, name, abbr, owner_id, invite_code) VALUES ($1, $2, $3, $4, $5)")
        .bind(&id)
        .bind(name)
        .bind(&abbr)
        .bind(user.id)
        .bind(&invite_code)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    sqlx::query("INSERT INTO server_members (server_id, user_id, role) VALUES ($1, $2, 'owner')")
        .bind(&id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let ch_id = format!("ch-{}", &Uuid::new_v4().to_string()[..8]);
    sqlx::query("INSERT INTO channels (id, server_id, name, topic, kind) VALUES ($1, $2, 'general', 'Kênh thảo luận chung', 'text')")
        .bind(&ch_id)
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let vc_id = format!("vc-{}", &Uuid::new_v4().to_string()[..8]);
    sqlx::query("INSERT INTO channels (id, server_id, name, topic, kind) VALUES ($1, $2, 'Phòng Chờ', 'Kênh thoại', 'voice')")
        .bind(&vc_id)
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = state.tx.send("refresh".to_string());
    Ok(Json(ServerRow {
        id,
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
        .map_err(|s| (s, "Chưa đăng nhập".into()))?;
    let code = req.invite_code.trim().to_uppercase();

    let server = sqlx::query_as::<_, ServerRow>(
        "SELECT id, name, abbr, owner_id, invite_code FROM servers WHERE invite_code = $1",
    )
    .bind(&code)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "DB error".into()))?
    .ok_or((StatusCode::NOT_FOUND, "Mã mời không tồn tại".into()))?;

    let _ = sqlx::query("INSERT INTO server_members (server_id, user_id, role) VALUES ($1, $2, 'member') ON CONFLICT DO NOTHING")
        .bind(&server.id)
        .bind(user.id)
        .execute(&state.db)
        .await;

    let _ = state.tx.send("refresh".to_string());
    Ok(Json(server))
}

async fn delete_server(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let res = sqlx::query("DELETE FROM servers WHERE id = $1 AND owner_id = $2")
        .bind(&id)
        .bind(user.id)
        .execute(&state.db)
        .await;

    match res {
        Ok(r) if r.rows_affected() > 0 => {
            let _ = state.tx.send("refresh".to_string());
            StatusCode::NO_CONTENT
        }
        Ok(_) => StatusCode::FORBIDDEN,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn leave_server(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let _ = sqlx::query("DELETE FROM server_members WHERE server_id = $1 AND user_id = $2 AND role != 'owner'")
        .bind(&id)
        .bind(user.id)
        .execute(&state.db)
        .await;
    let _ = state.tx.send("refresh".to_string());
    StatusCode::NO_CONTENT
}

async fn create_channel(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(server_id): Path<String>,
    Json(req): Json<CreateChannelReq>,
) -> Result<Json<ChannelRow>, StatusCode> {
    let user = get_auth_user(&state.db, &headers).await?;
    let is_member: Option<(i64,)> = sqlx::query_as(
        "SELECT user_id FROM server_members WHERE server_id = $1 AND user_id = $2",
    )
    .bind(&server_id)
    .bind(user.id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if is_member.is_none() {
        return Err(StatusCode::FORBIDDEN);
    }

    let name = req.name.trim().to_lowercase().replace(' ', "-");
    if name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let kind = if req.kind == "voice" { "voice" } else { "text" };
    let id = format!("ch-{}", &Uuid::new_v4().to_string()[..8]);

    sqlx::query("INSERT INTO channels (id, server_id, name, topic, kind) VALUES ($1, $2, $3, $4, $5)")
        .bind(&id)
        .bind(&server_id)
        .bind(&name)
        .bind(req.topic.trim())
        .bind(kind)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = state.tx.send("refresh".to_string());
    Ok(Json(ChannelRow {
        id,
        server_id,
        name,
        topic: req.topic.trim().to_string(),
        kind: kind.to_string(),
    }))
}

async fn delete_channel(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let res = sqlx::query(
        "DELETE FROM channels WHERE id = $1 AND server_id IN (SELECT id FROM servers WHERE owner_id = $2)",
    )
    .bind(&id)
    .bind(user.id)
    .execute(&state.db)
    .await;
    match res {
        Ok(r) if r.rows_affected() > 0 => {
            let _ = state.tx.send("refresh".to_string());
            StatusCode::NO_CONTENT
        }
        _ => StatusCode::FORBIDDEN,
    }
}

async fn send_message(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SendMessageReq>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let content = req.content.trim();
    if content.is_empty() {
        return StatusCode::BAD_REQUEST;
    }

    let author = if user.display_name.is_empty() {
        user.username.clone()
    } else {
        user.display_name.clone()
    };

    let res = sqlx::query(
        "INSERT INTO messages (channel_id, user_id, author, color, content, reply_to_id) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&req.channel_id)
    .bind(user.id)
    .bind(author)
    .bind(&user.color)
    .bind(content)
    .bind(req.reply_to_id)
    .execute(&state.db)
    .await;

    match res {
        Ok(_) => {
            let _ = state.tx.send("refresh".to_string());
            StatusCode::CREATED
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn edit_message(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<EditMessageReq>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let res = sqlx::query("UPDATE messages SET content = $1, edited = 1 WHERE id = $2 AND user_id = $3")
        .bind(req.content.trim())
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await;

    match res {
        Ok(r) if r.rows_affected() > 0 => {
            let _ = state.tx.send("refresh".to_string());
            StatusCode::OK
        }
        _ => StatusCode::FORBIDDEN,
    }
}

async fn delete_message(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let res = sqlx::query("DELETE FROM messages WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await;

    match res {
        Ok(r) if r.rows_affected() > 0 => {
            let _ = state.tx.send("refresh".to_string());
            StatusCode::NO_CONTENT
        }
        _ => StatusCode::FORBIDDEN,
    }
}

async fn toggle_pin(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> StatusCode {
    let Ok(_) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let _ = sqlx::query("UPDATE messages SET pinned = CASE WHEN pinned = 1 THEN 0 ELSE 1 END WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await;
    let _ = state.tx.send("refresh".to_string());
    StatusCode::OK
}

async fn toggle_reaction(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(message_id): Path<i64>,
    Json(req): Json<ReactReq>,
) -> StatusCode {
    if get_auth_user(&state.db, &headers).await.is_err() {
        return StatusCode::UNAUTHORIZED;
    }

    let existing: Option<(i64,)> =
        sqlx::query_as("SELECT count FROM reactions WHERE message_id = $1 AND emoji = $2")
            .bind(message_id)
            .bind(&req.emoji)
            .fetch_optional(&state.db)
            .await
            .unwrap_or(None);

    if let Some((count,)) = existing {
        let _ = sqlx::query("UPDATE reactions SET count = $1 WHERE message_id = $2 AND emoji = $3")
            .bind(count + 1)
            .bind(message_id)
            .bind(&req.emoji)
            .execute(&state.db)
            .await;
    } else {
        let _ = sqlx::query("INSERT INTO reactions (message_id, emoji, count) VALUES ($1, $2, 1)")
            .bind(message_id)
            .bind(&req.emoji)
            .execute(&state.db)
            .await;
    }

    let _ = state.tx.send("refresh".to_string());
    StatusCode::OK
}

async fn send_friend_request(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<FriendRequestReq>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = get_auth_user(&state.db, &headers)
        .await
        .map_err(|s| (s, "Chưa đăng nhập".into()))?;
    let target_name = req.username.trim();
    if target_name == user.username {
        return Err((StatusCode::BAD_REQUEST, "Không thể tự kết bạn với chính mình".into()));
    }

    let target: Option<(i64,)> = sqlx::query_as("SELECT id FROM users WHERE username = $1")
        .bind(target_name)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "DB error".into()))?;

    let Some((target_id,)) = target else {
        return Err((StatusCode::NOT_FOUND, "Không tìm thấy người dùng này".into()));
    };

    let exists: Option<(i64,)> = sqlx::query_as(
        "SELECT id FROM friendships WHERE (user_id = $1 AND friend_id = $2) OR (user_id = $2 AND friend_id = $1)",
    )
    .bind(user.id)
    .bind(target_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    if exists.is_some() {
        return Err((StatusCode::CONFLICT, "Đã có lời mời hoặc đã là bạn bè".into()));
    }

    sqlx::query("INSERT INTO friendships (user_id, friend_id, status) VALUES ($1, $2, 'pending')")
        .bind(user.id)
        .bind(target_id)
        .execute(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "DB error".into()))?;

    let _ = state.tx.send("refresh".to_string());
    Ok(StatusCode::CREATED)
}

async fn accept_friend_request(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let _ = sqlx::query("UPDATE friendships SET status = 'accepted' WHERE id = $1 AND friend_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await;
    let _ = state.tx.send("refresh".to_string());
    StatusCode::OK
}

async fn remove_friend(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let _ = sqlx::query("DELETE FROM friendships WHERE id = $1 AND (user_id = $2 OR friend_id = $2)")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await;
    let _ = state.tx.send("refresh".to_string());
    StatusCode::NO_CONTENT
}

async fn send_dm(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(friend_id): Path<i64>,
    Json(req): Json<SendDmReq>,
) -> StatusCode {
    let Ok(user) = get_auth_user(&state.db, &headers).await else {
        return StatusCode::UNAUTHORIZED;
    };
    let content = req.content.trim();
    if content.is_empty() {
        return StatusCode::BAD_REQUEST;
    }

    let _ = sqlx::query("INSERT INTO dm_messages (sender_id, receiver_id, content) VALUES ($1, $2, $3)")
        .bind(user.id)
        .bind(friend_id)
        .bind(content)
        .execute(&state.db)
        .await;

    let _ = state.tx.send("refresh".to_string());
    StatusCode::CREATED
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();
    let tx_clone = state.tx.clone();

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(WsMsg::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(WsMsg::Text(txt))) = receiver.next().await {
        if txt.contains("\"typing\"") {
            let _ = tx_clone.send(txt);
        }
    }

    send_task.abort();
}

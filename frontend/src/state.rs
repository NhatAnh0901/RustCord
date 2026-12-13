use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Deserialize)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub color: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct AuthResp {
    pub token: String,
    pub user: UserDto,
}

#[derive(Serialize)]
pub struct AuthReq {
    pub username: String,
    pub password: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct ServerDto { pub id: String, pub name: String, pub abbr: String }

#[derive(Clone, PartialEq, Deserialize)]
pub struct ChannelDto { pub id: String, pub server_id: String, pub name: String, pub topic: String, pub kind: String }

#[derive(Clone, PartialEq, Deserialize)]
pub struct MessageDto {
    pub id: i64, pub channel_id: String, pub author: String, pub color: String,
    pub is_bot: i64, pub content: String, pub reply_to_id: Option<i64>, pub pinned: i64, pub created_at: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct ReactionDto { pub message_id: i64, pub emoji: String, pub count: i64 }

#[derive(Clone, PartialEq, Deserialize)]
pub struct BootstrapPayload {
    pub servers: Vec<ServerDto>,
    pub channels: Vec<ChannelDto>,
    pub messages: Vec<MessageDto>,
    pub reactions: Vec<ReactionDto>,
}

#[derive(Serialize)]
pub struct CreateMessageReq {
    pub channel_id: String,
    pub content: String,
    pub reply_to_id: Option<i64>,
}

#[derive(Clone, PartialEq)]
pub enum ChannelKind { Text, Voice }

#[derive(Clone, PartialEq)]
pub struct Channel { pub id: String, pub name: String, pub topic: String, pub kind: ChannelKind }

#[derive(Clone, PartialEq)]
pub struct Server { pub id: String, pub name: String, pub abbr: String, pub channels: Vec<Channel> }

#[derive(Clone, PartialEq)]
pub struct Member {
    pub name: &'static str, pub color: &'static str, pub status: &'static str, pub activity: &'static str, pub online: bool,
}

pub fn default_members() -> Vec<Member> {
    vec![
        Member { name: "Ferris", color: "#f97316", status: "online", activity: "Axum + SQLite", online: true },
        Member { name: "DiscordGuard", color: "#5865f2", status: "online", activity: "Auth Guard", online: true },
        Member { name: "NekoDev", color: "#ec4899", status: "offline", activity: "", online: false },
    ]
}

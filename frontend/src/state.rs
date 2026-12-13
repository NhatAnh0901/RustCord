use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub bio: String,
    pub custom_status: String,
    pub status: String,
    pub color: String,
    pub avatar_url: String,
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
pub struct ServerDto {
    pub id: String,
    pub name: String,
    pub abbr: String,
    pub owner_id: i64,
    pub invite_code: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct ChannelDto {
    pub id: String,
    pub server_id: String,
    pub name: String,
    pub topic: String,
    pub kind: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct ServerMemberDto {
    pub server_id: String,
    pub user_id: i64,
    pub username: String,
    pub display_name: String,
    pub bio: String,
    pub custom_status: String,
    pub status: String,
    pub color: String,
    pub avatar_url: String,
    pub role: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct MessageDto {
    pub id: i64,
    pub channel_id: String,
    pub user_id: i64,
    pub author: String,
    pub color: String,
    pub content: String,
    pub reply_to_id: Option<i64>,
    pub pinned: i64,
    pub edited: i64,
    pub created_at: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct ReactionDto {
    pub message_id: i64,
    pub emoji: String,
    pub count: i64,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct FriendDto {
    pub friendship_id: i64,
    pub user_id: i64,
    pub friend_id: i64,
    pub status: String,
    pub other_id: i64,
    pub username: String,
    pub display_name: String,
    pub bio: String,
    pub custom_status: String,
    pub user_status: String,
    pub color: String,
    pub avatar_url: String,
    pub incoming: i64,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct DmMessageDto {
    pub id: i64,
    pub sender_id: i64,
    pub receiver_id: i64,
    pub sender_name: String,
    pub sender_color: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct BootstrapPayload {
    pub user: UserDto,
    pub servers: Vec<ServerDto>,
    pub channels: Vec<ChannelDto>,
    pub server_members: Vec<ServerMemberDto>,
    pub messages: Vec<MessageDto>,
    pub reactions: Vec<ReactionDto>,
    pub friends: Vec<FriendDto>,
    pub dm_messages: Vec<DmMessageDto>,
}

#[derive(Clone, PartialEq)]
pub enum ViewMode {
    HomeFriends,
    Dm(i64),
    Server(String),
}

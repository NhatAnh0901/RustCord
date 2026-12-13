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
    pub banner_color: String,
    pub banner_url: String,
    pub avatar_frame: String,
    pub name_effect: String,
    pub profile_effect: String,
    pub profile_theme: String,
    pub badges: String,
    pub pronouns: String,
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
    pub banner_color: String,
    pub banner_url: String,
    pub avatar_frame: String,
    pub name_effect: String,
    pub profile_effect: String,
    pub profile_theme: String,
    pub badges: String,
    pub pronouns: String,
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
    pub banner_color: String,
    pub banner_url: String,
    pub avatar_frame: String,
    pub name_effect: String,
    pub profile_effect: String,
    pub profile_theme: String,
    pub badges: String,
    pub pronouns: String,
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct TypingEvent {
    #[serde(rename = "type")]
    pub kind: String,
    pub channel_id: String,
    pub dm_user_id: Option<i64>,
    pub user_id: i64,
    pub username: String,
}

impl From<UserDto> for ServerMemberDto {
    fn from(u: UserDto) -> Self {
        Self {
            server_id: String::new(),
            user_id: u.id,
            username: u.username,
            display_name: u.display_name,
            bio: u.bio,
            custom_status: u.custom_status,
            status: u.status,
            color: u.color,
            avatar_url: u.avatar_url,
            banner_color: u.banner_color,
            banner_url: u.banner_url,
            avatar_frame: u.avatar_frame,
            name_effect: u.name_effect,
            profile_effect: u.profile_effect,
            profile_theme: u.profile_theme,
            badges: u.badges,
            pronouns: u.pronouns,
            role: "member".to_string(),
        }
    }
}

impl From<FriendDto> for UserDto {
    fn from(f: FriendDto) -> Self {
        Self {
            id: f.other_id,
            username: f.username,
            display_name: f.display_name,
            bio: f.bio,
            custom_status: f.custom_status,
            status: f.user_status,
            color: f.color,
            avatar_url: f.avatar_url,
            banner_color: f.banner_color,
            banner_url: f.banner_url,
            avatar_frame: f.avatar_frame,
            name_effect: f.name_effect,
            profile_effect: f.profile_effect,
            profile_theme: f.profile_theme,
            badges: f.badges,
            pronouns: f.pronouns,
        }
    }
}

impl From<ServerMemberDto> for UserDto {
    fn from(m: ServerMemberDto) -> Self {
        Self {
            id: m.user_id,
            username: m.username,
            display_name: m.display_name,
            bio: m.bio,
            custom_status: m.custom_status,
            status: m.status,
            color: m.color,
            avatar_url: m.avatar_url,
            banner_color: m.banner_color,
            banner_url: m.banner_url,
            avatar_frame: m.avatar_frame,
            name_effect: m.name_effect,
            profile_effect: m.profile_effect,
            profile_theme: m.profile_theme,
            badges: m.badges,
            pronouns: m.pronouns,
        }
    }
}

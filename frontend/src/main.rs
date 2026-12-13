mod components;
mod state;

use futures::{channel::mpsc, SinkExt, StreamExt};
use gloo_net::{
    http::Request,
    websocket::{futures::WebSocket, Message as WsMessage},
};
use leptos::*;
use components::{
    auth_screen::AuthScreen,
    channel_sidebar::ChannelSidebar,
    chat_area::ChatArea,
    member_list::MemberList,
    modals::{ChannelModal, ProfileModal, ServerModal},
    profile_card::ProfileCardModal,
    server_rail::ServerRail,
};
use state::{
    BootstrapPayload, ChannelDto, DmMessageDto, FriendDto, MessageDto, ReactionDto, ServerDto,
    ServerMemberDto, TypingEvent, UserDto, ViewMode,
};

#[component]
fn App() -> impl IntoView {
    let saved_tok = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("rustcord_token").ok().flatten());

    let (token, set_token) = create_signal(saved_tok.clone());
    let (user, set_user) = create_signal(None::<UserDto>);
    let (servers, set_servers) = create_signal(Vec::<ServerDto>::new());
    let (channels, set_channels) = create_signal(Vec::<ChannelDto>::new());
    let (server_members, set_server_members) = create_signal(Vec::<ServerMemberDto>::new());
    let (messages, set_messages) = create_signal(Vec::<MessageDto>::new());
    let (reactions, set_reactions) = create_signal(Vec::<ReactionDto>::new());
    let (friends, set_friends) = create_signal(Vec::<FriendDto>::new());
    let (dm_messages, set_dm_messages) = create_signal(Vec::<DmMessageDto>::new());

    let (view_mode, set_view_mode) = create_signal(ViewMode::HomeFriends);
    let (active_channel, set_active_channel) = create_signal(String::new());
    let (voice_channel, set_voice_channel) = create_signal(None::<String>);
    let (muted, set_muted) = create_signal(false);
    let (deafened, set_deafened) = create_signal(false);
    let (show_members, set_show_members) = create_signal(true);
    let (show_server_modal, set_show_server_modal) = create_signal(false);
    let (show_channel_modal, set_show_channel_modal) = create_signal(false);
    let (show_profile_modal, set_show_profile_modal) = create_signal(false);
    let (inspect_profile, set_inspect_profile) = create_signal(None::<UserDto>);
    let (typing_text, set_typing_text) = create_signal(String::new());
    let (ws_tx, set_ws_tx) = create_signal(None::<mpsc::UnboundedSender<String>>);

    let load_data = Callback::new(move |_: ()| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            if let Ok(resp) = Request::get("/api/bootstrap")
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await
            {
                if resp.ok() {
                    if let Ok(data) = resp.json::<BootstrapPayload>().await {
                        set_user.set(Some(data.user));
                        set_servers.set(data.servers);
                        set_channels.set(data.channels);
                        set_server_members.set(data.server_members);
                        set_messages.set(data.messages);
                        set_reactions.set(data.reactions);
                        set_friends.set(data.friends);
                        set_dm_messages.set(data.dm_messages);
                    }
                } else {
                    set_token.set(None);
                    set_user.set(None);
                }
            }
        });
    });

    let start_ws = Callback::new(move |_: ()| {
        let (tx, mut rx) = mpsc::unbounded::<String>();
        set_ws_tx.set(Some(tx));
        spawn_local(async move {
            let ws_url = web_sys::window()
                .map(|w| w.location())
                .and_then(|loc| {
                    let proto = if loc.protocol().unwrap_or_default() == "https:" { "wss" } else { "ws" };
                    loc.host().ok().map(|h| format!("{}://{}/ws", proto, h))
                })
                .unwrap_or_else(|| "ws://127.0.0.1:8080/ws".to_string());
            if let Ok(ws) = WebSocket::open(&ws_url) {
                let (mut write, mut read) = ws.split();
                spawn_local(async move {
                    while let Some(msg) = rx.next().await {
                        let _ = write.send(WsMessage::Text(msg)).await;
                    }
                });
                while let Some(Ok(WsMessage::Text(txt))) = read.next().await {
                    if txt == "refresh" {
                        set_typing_text.set(String::new());
                        load_data.call(());
                    } else if let Ok(ev) = serde_json::from_str::<TypingEvent>(&txt) {
                        let me_id = user.get_untracked().map(|u| u.id).unwrap_or(-1);
                        if ev.user_id != me_id {
                            let is_here = match view_mode.get_untracked() {
                                ViewMode::Server(_) => !ev.channel_id.is_empty() && ev.channel_id == active_channel.get_untracked(),
                                ViewMode::Dm(fid) => ev.dm_user_id == Some(me_id) && ev.user_id == fid,
                                ViewMode::HomeFriends => false,
                            };
                            if is_here {
                                set_typing_text.set(format!(" {} đang nhập...", ev.username));
                            }
                        }
                    }
                }
            }
        });
    });

    let send_typing = Callback::new(move |(ch_id, dm_uid): (String, Option<i64>)| {
        let Some(u) = user.get_untracked() else { return; };
        let Some(tx) = ws_tx.get_untracked() else { return; };
        let dname = if u.display_name.is_empty() { u.username } else { u.display_name };
        let ev = TypingEvent {
            kind: "typing".into(),
            channel_id: ch_id,
            dm_user_id: dm_uid,
            user_id: u.id,
            username: dname,
        };
        if let Ok(s) = serde_json::to_string(&ev) {
            let _ = tx.unbounded_send(s);
        }
    });

    if saved_tok.is_some() {
        load_data.call(());
        start_ws.call(());
    }

    let on_auth_success = Callback::new(move |(tok, usr): (String, UserDto)| {
        if let Some(ls) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = ls.set_item("rustcord_token", &tok);
        }
        set_token.set(Some(tok));
        set_user.set(Some(usr));
        load_data.call(());
        start_ws.call(());
    });

    let on_logout = Callback::new(move |_: ()| {
        if let Some(tok) = token.get() {
            spawn_local(async move {
                let _ = Request::post("/api/logout")
                    .header("Authorization", &format!("Bearer {}", tok))
                    .send()
                    .await;
            });
        }
        if let Some(ls) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = ls.remove_item("rustcord_token");
        }
        set_token.set(None);
        set_user.set(None);
    });

    view! {
        {move || match user.get() {
            None => view! { <AuthScreen on_success=on_auth_success /> }.into_view(),
            Some(_) => view! {
                <div class="discord-app">
                    <ServerRail
                        servers=servers
                        channels=channels
                        view_mode=view_mode
                        set_view_mode=set_view_mode
                        set_active_channel=set_active_channel
                        set_show_server_modal=set_show_server_modal
                    />
                    <ChannelSidebar
                        token=token
                        user=user
                        on_logout=on_logout
                        on_refresh=load_data
                        servers=servers
                        channels=channels
                        friends=friends
                        view_mode=view_mode
                        set_view_mode=set_view_mode
                        active_channel=active_channel
                        set_active_channel=set_active_channel
                        voice_channel=voice_channel
                        set_voice_channel=set_voice_channel
                        muted=muted
                        set_muted=set_muted
                        deafened=deafened
                        set_deafened=set_deafened
                        set_show_profile_modal=set_show_profile_modal
                        set_show_channel_modal=set_show_channel_modal
                        set_inspect_profile=set_inspect_profile
                    />
                    <ChatArea
                        token=token
                        user=user
                        view_mode=view_mode
                        set_view_mode=set_view_mode
                        channels=channels
                        active_channel=active_channel
                        messages=messages
                        reactions=reactions
                        friends=friends
                        dm_messages=dm_messages
                        server_members=server_members
                        on_refresh=load_data
                        show_members=show_members
                        set_show_members=set_show_members
                        set_show_server_modal=set_show_server_modal
                        set_inspect_profile=set_inspect_profile
                        typing_text=typing_text
                        send_typing=send_typing
                    />
                    {move || if show_members.get() {
                        Some(view! { <MemberList view_mode=view_mode members=server_members set_inspect_profile=set_inspect_profile /> })
                    } else {
                        None
                    }}
                    {move || if show_server_modal.get() {
                        Some(view! { <ServerModal token=token set_show=set_show_server_modal set_view_mode=set_view_mode on_refresh=load_data /> })
                    } else { None }}
                    {move || if show_channel_modal.get() {
                        Some(view! { <ChannelModal token=token view_mode=view_mode set_show=set_show_channel_modal on_refresh=load_data /> })
                    } else { None }}
                    {move || if show_profile_modal.get() {
                        Some(view! { <ProfileModal token=token user=user set_user=set_user set_show=set_show_profile_modal on_refresh=load_data /> })
                    } else { None }}
                    <ProfileCardModal
                        token=token
                        current_user=user
                        target=inspect_profile
                        set_target=set_inspect_profile
                        set_view_mode=set_view_mode
                        set_show_profile_editor=set_show_profile_modal
                        on_refresh=load_data
                    />
                </div>
            }.into_view(),
        }}
    }
}

fn main() {
    mount_to_body(|| view! { <App /> });
}

mod components;
mod state;

use futures::StreamExt;
use gloo_net::{http::Request, websocket::{futures::WebSocket, Message as WsMessage}};
use leptos::*;
use components::{
    auth_screen::AuthScreen,
    channel_sidebar::ChannelSidebar,
    chat_area::ChatArea,
    member_list::MemberList,
    server_rail::ServerRail,
};
use state::{default_members, BootstrapPayload, Channel, ChannelKind, MessageDto, ReactionDto, Server, UserDto};

#[component]
fn App() -> impl IntoView {
    let (token, set_token) = create_signal(None::<String>);
    let (user, set_user) = create_signal(None::<UserDto>);
    let (servers, set_servers) = create_signal(Vec::<Server>::new());
    let (active_server, set_active_server) = create_signal("rust".to_string());
    let (active_channel, set_active_channel) = create_signal("general".to_string());
    let (messages, set_messages) = create_signal(Vec::<MessageDto>::new());
    let (reactions, set_reactions) = create_signal(Vec::<ReactionDto>::new());
    let (members, _) = create_signal(default_members());
    let (voice_channel, set_voice_channel) = create_signal(None::<String>);
    let (muted, set_muted) = create_signal(false);
    let (deafened, set_deafened) = create_signal(false);
    let (show_members, set_show_members) = create_signal(true);

    let load_data = Callback::new(move |_: ()| {
        spawn_local(async move {
            if let Ok(resp) = Request::get("/api/bootstrap").send().await {
                if let Ok(data) = resp.json::<BootstrapPayload>().await {
                    let built = data.servers.into_iter().map(|s| {
                        let chs = data.channels.iter()
                            .filter(|c| c.server_id == s.id)
                            .map(|c| Channel {
                                id: c.id.clone(),
                                name: c.name.clone(),
                                topic: c.topic.clone(),
                                kind: if c.kind == "voice" { ChannelKind::Voice } else { ChannelKind::Text },
                            })
                            .collect();
                        Server { id: s.id, name: s.name, abbr: s.abbr, channels: chs }
                    }).collect();
                    set_servers.set(built);
                    set_messages.set(data.messages);
                    set_reactions.set(data.reactions);
                }
            }
        });
    });

    let on_auth_success = Callback::new(move |(tok, usr): (String, UserDto)| {
        set_token.set(Some(tok));
        set_user.set(Some(usr));
        load_data.call(());
        spawn_local(async move {
            let ws_url = web_sys::window()
                .map(|w| w.location())
                .and_then(|loc| {
                    let proto = if loc.protocol().unwrap_or_default() == "https:" { "wss" } else { "ws" };
                    loc.host().ok().map(|h| format!("{}://{}/ws", proto, h))
                })
                .unwrap_or_else(|| "ws://127.0.0.1:8080/ws".to_string());
            if let Ok(ws) = WebSocket::open(&ws_url) {
                let (_, mut read) = ws.split();
                while let Some(Ok(WsMessage::Text(_))) = read.next().await {
                    load_data.call(());
                }
            }
        });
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
                        active_server=active_server
                        set_active_server=set_active_server
                        set_active_channel=set_active_channel
                    />
                    <ChannelSidebar
                        user=user
                        on_logout=on_logout
                        servers=servers
                        active_server=active_server
                        active_channel=active_channel
                        set_active_channel=set_active_channel
                        voice_channel=voice_channel
                        set_voice_channel=set_voice_channel
                        muted=muted
                        set_muted=set_muted
                        deafened=deafened
                        set_deafened=set_deafened
                    />
                    <ChatArea
                        token=token
                        servers=servers
                        active_server=active_server
                        active_channel=active_channel
                        messages=messages
                        reactions=reactions
                        on_refresh=load_data
                        show_members=show_members
                        set_show_members=set_show_members
                    />
                    {move || if show_members.get() {
                        Some(view! { <MemberList members=members /> })
                    } else {
                        None
                    }}
                </div>
            }.into_view(),
        }}
    }
}

fn main() {
    mount_to_body(|| view! { <App /> });
}

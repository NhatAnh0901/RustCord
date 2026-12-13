use gloo_net::http::Request;
use leptos::*;
use crate::state::{CreateMessageReq, MessageDto, ReactionDto, Server};

#[component]
pub fn ChatArea(
    token: ReadSignal<Option<String>>,
    servers: ReadSignal<Vec<Server>>,
    active_server: ReadSignal<String>,
    active_channel: ReadSignal<String>,
    messages: ReadSignal<Vec<MessageDto>>,
    reactions: ReadSignal<Vec<ReactionDto>>,
    on_refresh: Callback<()>,
    show_members: ReadSignal<bool>,
    set_show_members: WriteSignal<bool>,
) -> impl IntoView {
    let (draft, set_draft) = create_signal(String::new());
    let (search, set_search) = create_signal(String::new());

    let channel_info = move || {
        servers.get().into_iter()
            .find(|s| s.id == active_server.get())
            .and_then(|s| s.channels.into_iter().find(|c| c.id == active_channel.get()))
    };

    let filtered_msgs = move || {
        let ch = active_channel.get();
        let q = search.get().to_lowercase();
        messages.get().into_iter()
            .filter(|m| m.channel_id == ch && (q.is_empty() || m.content.to_lowercase().contains(&q)))
            .collect::<Vec<_>>()
    };

    let send_msg = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let text = draft.get().trim().to_string();
        let Some(tok) = token.get() else { return; };
        if text.is_empty() { return; }
        let ch = active_channel.get();
        set_draft.set(String::new());
        spawn_local(async move {
            let body = CreateMessageReq { channel_id: ch, content: text, reply_to_id: None };
            let _ = Request::post("/api/messages")
                .header("Authorization", &format!("Bearer {}", tok))
                .json(&body)
                .unwrap()
                .send()
                .await;
            on_refresh.call(());
        });
    };

    view! {
        <main class="chat-area">
            <header class="chat-header">
                <div class="chat-title-wrap">
                    <span class="channel-icon">"#"</span>
                    <span class="chat-title">{move || channel_info().map(|c| c.name).unwrap_or_else(|| "general".into())}</span>
                    <span class="chat-topic">{move || channel_info().map(|c| c.topic).unwrap_or_default()}</span>
                </div>
                <div class="chat-actions">
                    <input
                        class="search-box"
                        placeholder="Tìm kiếm"
                        prop:value=search
                        on:input=move |e| set_search.set(event_target_value(&e))
                    />
                    <button
                        class="icon-btn"
                        title="Danh sách thành viên"
                        on:click=move |_| set_show_members.update(|v| *v = !*v)
                    >"👥"</button>
                </div>
            </header>

            <div class="messages-scroll">
                {move || filtered_msgs().into_iter().map(|m| {
                    let mid = m.id;
                    let first_char = m.author.chars().next().unwrap_or('U').to_string();
                    let msg_rx = reactions.get().into_iter().filter(|r| r.message_id == mid).collect::<Vec<_>>();
                    view! {
                        <div class="msg-group">
                            <div class="msg-avatar" style=format!("background:{}", m.color)>{first_char}</div>
                            <div class="msg-header">
                                <span class="msg-author" style=format!("color:{}", m.color)>{m.author}</span>
                                {if m.is_bot == 1 { Some(view! { <span class="bot-tag">"BOT"</span> }) } else { None }}
                                <span class="msg-time">{m.created_at}</span>
                            </div>
                            <div class="msg-text">{m.content}</div>
                            <div class="reactions">
                                {msg_rx.into_iter().map(|r| {
                                    let em = r.emoji.clone();
                                    view! {
                                        <button class="reaction-pill active" on:click=move |_| {
                                            let em2 = em.clone();
                                            let cb = on_refresh;
                                            let Some(tok) = token.get() else { return; };
                                            spawn_local(async move {
                                                let _ = Request::post(&format!("/api/messages/{}/react", mid))
                                                    .header("Authorization", &format!("Bearer {}", tok))
                                                    .json(&serde_json::json!({ "emoji": em2 }))
                                                    .unwrap()
                                                    .send()
                                                    .await;
                                                cb.call(());
                                            });
                                        }>
                                            <span>{r.emoji}</span>
                                            <span>{r.count}</span>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>

            <form class="composer-wrap" on:submit=send_msg>
                <div class="composer">
                    <button type="button" class="icon-btn">"⊕"</button>
                    <input
                        placeholder=move || format!("Nhắn tin tới #{}", channel_info().map(|c| c.name).unwrap_or_else(|| "general".into()))
                        prop:value=draft
                        on:input=move |e| set_draft.set(event_target_value(&e))
                    />
                </div>
            </form>
        </main>
    }
}

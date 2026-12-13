use crate::components::profile_card::{avatar_frame_class, name_effect_class};
use crate::state::{
    ChannelDto, DmMessageDto, FriendDto, MessageDto, ReactionDto, ServerMemberDto, TypingEvent,
    UserDto, ViewMode,
};
use gloo_net::http::Request;
use leptos::*;

fn apply_slash_command(raw: &str) -> String {
    let t = raw.trim();
    if t == "/shrug" {
        "¯\\_(ツ)_/¯".to_string()
    } else if t == "/tableflip" {
        "(╯°□°)╯︵ ┻━┻".to_string()
    } else if t == "/unflip" {
        "┬─┬ ノ( ゜-゜ノ)".to_string()
    } else if t == "/lenny" {
        "( ͡° ͜ʖ ͡°)".to_string()
    } else if let Some(rest) = t.strip_prefix("/shrug ") {
        format!("{} ¯\\_(ツ)_/¯", rest)
    } else {
        t.to_string()
    }
}

#[component]
pub fn ChatArea(
    token: ReadSignal<Option<String>>,
    user: ReadSignal<Option<UserDto>>,
    view_mode: ReadSignal<ViewMode>,
    set_view_mode: WriteSignal<ViewMode>,
    channels: ReadSignal<Vec<ChannelDto>>,
    active_channel: ReadSignal<String>,
    messages: ReadSignal<Vec<MessageDto>>,
    reactions: ReadSignal<Vec<ReactionDto>>,
    friends: ReadSignal<Vec<FriendDto>>,
    dm_messages: ReadSignal<Vec<DmMessageDto>>,
    server_members: ReadSignal<Vec<ServerMemberDto>>,
    on_refresh: Callback<()>,
    show_members: ReadSignal<bool>,
    set_show_members: WriteSignal<bool>,
    set_show_server_modal: WriteSignal<bool>,
    set_inspect_profile: WriteSignal<Option<UserDto>>,
    typing_text: ReadSignal<String>,
    send_typing: Callback<(String, Option<i64>)>,
) -> impl IntoView {
    let (draft, set_draft) = create_signal(String::new());
    let (reply_to, set_reply_to) = create_signal(None::<MessageDto>);
    let (editing_id, set_editing_id) = create_signal(None::<i64>);
    let (edit_text, set_edit_text) = create_signal(String::new());
    let (friend_input, set_friend_input) = create_signal(String::new());
    let (friend_msg, set_friend_msg) = create_signal(String::new());
    let (friend_tab, set_friend_tab) = create_signal("all");
    let (search_query, set_search_query) = create_signal(String::new());
    let (show_pinned, set_show_pinned) = create_signal(false);
    let (show_emoji_picker, set_show_emoji_picker) = create_signal(false);

    let find_user_profile = move |uid: i64| -> Option<UserDto> {
        if let Some(u) = user.get() {
            if u.id == uid {
                return Some(u);
            }
        }
        if let Some(m) = server_members.get().into_iter().find(|m| m.user_id == uid) {
            return Some(m.into());
        }
        if let Some(f) = friends.get().into_iter().find(|f| f.other_id == uid) {
            return Some(f.into());
        }
        None
    };

    let open_user_profile = move |uid: i64| {
        if let Some(p) = find_user_profile(uid) {
            set_inspect_profile.set(Some(p));
            return;
        }
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            if let Ok(resp) = Request::get(&format!("/api/users/{}", uid))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await
            {
                if resp.ok() {
                    if let Ok(u) = resp.json::<UserDto>().await {
                        set_inspect_profile.set(Some(u));
                    }
                }
            }
        });
    };

    let send_msg = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let Some(tok) = token.get() else { return; };
        let content = apply_slash_command(&draft.get());
        if content.trim().is_empty() {
            return;
        }
        set_draft.set(String::new());
        set_show_emoji_picker.set(false);

        match view_mode.get() {
            ViewMode::Server(_) => {
                let ch_id = active_channel.get();
                if ch_id.is_empty() {
                    return;
                }
                let r_id = reply_to.get().map(|m| m.id);
                set_reply_to.set(None);
                spawn_local(async move {
                    let body = serde_json::json!({
                        "channel_id": ch_id,
                        "content": content,
                        "reply_to_id": r_id,
                    });
                    let _ = Request::post("/api/messages")
                        .header("Authorization", &format!("Bearer {}", tok))
                        .header("Content-Type", "application/json")
                        .body(body.to_string())
                        .unwrap()
                        .send()
                        .await;
                    on_refresh.call(());
                });
            }
            ViewMode::Dm(fid) => {
                spawn_local(async move {
                    let body = serde_json::json!({ "content": content });
                    let _ = Request::post(&format!("/api/dms/{}", fid))
                        .header("Authorization", &format!("Bearer {}", tok))
                        .header("Content-Type", "application/json")
                        .body(body.to_string())
                        .unwrap()
                        .send()
                        .await;
                    on_refresh.call(());
                });
            }
            ViewMode::HomeFriends => {}
        }
    };

    let save_edit = move |msg_id: i64| {
        let Some(tok) = token.get() else { return; };
        let content = edit_text.get();
        set_editing_id.set(None);
        spawn_local(async move {
            let body = serde_json::json!({ "content": content });
            let _ = Request::patch(&format!("/api/messages/{}", msg_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .header("Content-Type", "application/json")
                .body(body.to_string())
                .unwrap()
                .send()
                .await;
            on_refresh.call(());
        });
    };

    let delete_msg = move |msg_id: i64| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let _ = Request::delete(&format!("/api/messages/{}", msg_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await;
            on_refresh.call(());
        });
    };

    let toggle_pin = move |msg_id: i64| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let _ = Request::post(&format!("/api/messages/{}/pin", msg_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await;
            on_refresh.call(());
        });
    };

    let react_msg = move |msg_id: i64, emoji: &'static str| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let body = serde_json::json!({ "emoji": emoji });
            let _ = Request::post(&format!("/api/messages/{}/react", msg_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .header("Content-Type", "application/json")
                .body(body.to_string())
                .unwrap()
                .send()
                .await;
            on_refresh.call(());
        });
    };

    let send_friend_req = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let Some(tok) = token.get() else { return; };
        let uname = friend_input.get();
        spawn_local(async move {
            let body = serde_json::json!({ "username": uname });
            if let Ok(resp) = Request::post("/api/friends/request")
                .header("Authorization", &format!("Bearer {}", tok))
                .header("Content-Type", "application/json")
                .body(body.to_string())
                .unwrap()
                .send()
                .await
            {
                if resp.ok() {
                    set_friend_input.set(String::new());
                    set_friend_msg.set("Đã gửi lời mời kết bạn!".into());
                    on_refresh.call(());
                } else {
                    set_friend_msg.set(resp.text().await.unwrap_or_else(|_| "Lỗi gửi lời mời".into()));
                }
            }
        });
    };

    let accept_friend = move |id: i64| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let _ = Request::post(&format!("/api/friends/{}/accept", id))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await;
            on_refresh.call(());
        });
    };

    let remove_friend = move |id: i64| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let _ = Request::post(&format!("/api/friends/{}/remove", id))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await;
            on_refresh.call(());
        });
    };

    let quick_emojis = ["👍", "❤️", "😂", "🔥", "🦀", "🚀", "💎", "✨", "🎉", "👀", "😎", "💯"];

    view! {
        <main class="chat-area glass-panel">
            {move || match view_mode.get() {
                ViewMode::HomeFriends => {
                    let all_friends = friends.get();
                    let pending_count = all_friends.iter().filter(|f| f.status == "pending").count();
                    let shown: Vec<FriendDto> = all_friends
                        .into_iter()
                        .filter(|f| match friend_tab.get() {
                            "pending" => f.status == "pending",
                            _ => f.status == "accepted",
                        })
                        .collect();

                    view! {
                        <div class="chat-header">
                            <div class="header-left">
                                <span class="ch-icon">"👋"</span>
                                <strong>"Bạn bè"</strong>
                                <div class="friend-tabs">
                                    <button class=move || if friend_tab.get() == "all" { "active" } else { "" } on:click=move |_| set_friend_tab.set("all")>"Tất cả"</button>
                                    <button class=move || if friend_tab.get() == "pending" { "active" } else { "" } on:click=move |_| set_friend_tab.set("pending")>
                                        {format!("Đang chờ ({})", pending_count)}
                                    </button>
                                </div>
                            </div>
                            <button class="btn-primary small" on:click=move |_| set_show_server_modal.set(true)>"+ Tạo / Tham gia Server"</button>
                        </div>

                        <div class="friends-body">
                            <form class="add-friend-bar" on:submit=send_friend_req>
                                <input type="text" placeholder="Nhập username để kết bạn (vd: nanh0901)..." prop:value=friend_input on:input=move |e| set_friend_input.set(event_target_value(&e)) />
                                <button type="submit" class="btn-primary">"Gửi lời mời kết bạn"</button>
                            </form>
                            {move || if !friend_msg.get().is_empty() { Some(view! { <div class="friend-feedback">{friend_msg}</div> }) } else { None }}

                            <div class="friend-list">
                                {if shown.is_empty() {
                                    view! { <div class="empty-state">"Chưa có mục nào. Hãy kết bạn hoặc bấm + ở thanh bên trái để tạo Máy chủ!"</div> }.into_view()
                                } else {
                                    shown.into_iter().map(|f| {
                                        let fid = f.friendship_id;
                                        let other_id = f.other_id;
                                        let dname = if f.display_name.is_empty() { f.username.clone() } else { f.display_name.clone() };
                                        let init = dname.chars().next().unwrap_or('?').to_uppercase().to_string();
                                        let is_pending = f.status == "pending";
                                        let is_incoming = f.incoming == 1;
                                        let f_user: UserDto = f.clone().into();
                                        let f_frame = f.avatar_frame.clone();
                                        let f_name_fx = f.name_effect.clone();

                                        view! {
                                            <div class="friend-card">
                                                <div class="friend-left" on:click=move |_| set_inspect_profile.set(Some(f_user.clone())) style="cursor:pointer;">
                                                    <div class=format!("{} mini", avatar_frame_class(&f_frame))>
                                                        <div class="mini-avt" style=format!("background: {}", f.color)>
                                                            {init}
                                                            <span class=format!("status-dot status-{}", f.user_status)></span>
                                                        </div>
                                                    </div>
                                                    <div>
                                                        <div class=format!("{} mini-name", name_effect_class(&f_name_fx))>{dname}</div>
                                                        <div class="user-sub">{if f.custom_status.is_empty() { format!("@{}", f.username) } else { f.custom_status }}</div>
                                                    </div>
                                                </div>
                                                <div class="friend-actions">
                                                    {if is_pending {
                                                        if is_incoming {
                                                            view! {
                                                                <button class="btn-primary small" on:click=move |_| accept_friend(fid)>"Chấp nhận"</button>
                                                                <button class="btn-ghost small" on:click=move |_| remove_friend(fid)>"Từ chối"</button>
                                                            }.into_view()
                                                        } else {
                                                            view! {
                                                                <span class="pending-tag">"Đã gửi lời mời"</span>
                                                                <button class="btn-ghost small" on:click=move |_| remove_friend(fid)>"Hủy"</button>
                                                            }.into_view()
                                                        }
                                                    } else {
                                                        view! {
                                                            <button class="btn-primary small" on:click=move |_| set_view_mode.set(ViewMode::Dm(other_id))>"Nhắn DM"</button>
                                                            <button class="btn-ghost small" on:click=move |_| remove_friend(fid)>"Xóa bạn"</button>
                                                        }.into_view()
                                                    }}
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()
                                }}
                            </div>
                        </div>
                    }.into_view()
                }
                ViewMode::Dm(fid) => {
                    let me_id = user.get().map(|u| u.id).unwrap_or(-1);
                    let friend_opt = friends.get().into_iter().find(|f| f.other_id == fid);
                    let friend_name = friend_opt
                        .as_ref()
                        .map(|f| if f.display_name.is_empty() { f.username.clone() } else { f.display_name.clone() })
                        .unwrap_or_else(|| "DM".into());
                    let friend_user_opt: Option<UserDto> = friend_opt.map(|f| f.into());

                    let q = search_query.get().to_lowercase();
                    let list: Vec<DmMessageDto> = dm_messages
                        .get()
                        .into_iter()
                        .filter(|d| (d.sender_id == me_id && d.receiver_id == fid) || (d.sender_id == fid && d.receiver_id == me_id))
                        .filter(|d| q.is_empty() || d.content.to_lowercase().contains(&q) || d.sender_name.to_lowercase().contains(&q))
                        .collect();

                    view! {
                        <div class="chat-header">
                            <div class="header-left" style="cursor:pointer;" on:click=move |_| {
                                if let Some(fu) = friend_user_opt.clone() {
                                    set_inspect_profile.set(Some(fu));
                                }
                            }>
                                <span class="ch-icon">"@"</span>
                                <strong>{friend_name.clone()}</strong>
                                <span class="header-hint">"(Bấm để xem Hồ sơ)"</span>
                            </div>
                            <div class="header-right">
                                <input class="header-search" type="text" placeholder="🔍 Tìm tin nhắn..." prop:value=search_query on:input=move |e| set_search_query.set(event_target_value(&e)) />
                            </div>
                        </div>

                        <div class="messages-scroll">
                            {list.into_iter().map(|d| {
                                let init = d.sender_name.chars().next().unwrap_or('?').to_uppercase().to_string();
                                let sid = d.sender_id;
                                let prof = find_user_profile(sid);
                                let frame = prof.as_ref().map(|p| p.avatar_frame.clone()).unwrap_or_else(|| "none".into());
                                let name_fx = prof.as_ref().map(|p| p.name_effect.clone()).unwrap_or_else(|| "none".into());

                                view! {
                                    <div class="msg-row">
                                        <div class=format!("{} msg-avt-wrap", avatar_frame_class(&frame)) on:click=move |_| open_user_profile(sid)>
                                            <div class="msg-avt" style=format!("background: {}", d.sender_color)>{init}</div>
                                        </div>
                                        <div class="msg-body">
                                            <div class="msg-meta">
                                                <span class=format!("{} msg-author-link", name_effect_class(&name_fx)) on:click=move |_| open_user_profile(sid)>{d.sender_name}</span>
                                                <span class="msg-time">{d.created_at}</span>
                                            </div>
                                            <div class="msg-content">{d.content}</div>
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>

                        {move || {
                            let t = typing_text.get();
                            if t.is_empty() { None } else { Some(view! { <div class="typing-bar"><span class="typing-dots">"•••"</span>{t}</div> }) }
                        }}

                        {move || if show_emoji_picker.get() {
                            Some(view! {
                                <div class="emoji-picker-pop">
                                    {quick_emojis.into_iter().map(|em| view! {
                                        <button type="button" on:click=move |_| {
                                            set_draft.update(|d| d.push_str(em));
                                            set_show_emoji_picker.set(false);
                                        }>{em}</button>
                                    }).collect_view()}
                                </div>
                            })
                        } else { None }}

                        <form class="chat-input-bar" on:submit=send_msg>
                            <button type="button" class="icon-btn" title="Chọn Emoji" on:click=move |_| set_show_emoji_picker.update(|v| *v = !*v)>"😊"</button>
                            <input type="text" placeholder=format!("Nhắn tin tới @{}...", friend_name) prop:value=draft on:input=move |e| {
                                set_draft.set(event_target_value(&e));
                                send_typing.call((String::new(), Some(fid)));
                            } />
                            <button type="submit" class="btn-primary small">"Gửi"</button>
                        </form>
                    }.into_view()
                }
                ViewMode::Server(_) => {
                    let ch_id = active_channel.get();
                    let ch = channels.get().into_iter().find(|c| c.id == ch_id);
                    let ch_name = ch.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| "general".into());
                    let ch_topic = ch.as_ref().map(|c| c.topic.clone()).unwrap_or_default();

                    let all_msgs: Vec<MessageDto> = messages
                        .get()
                        .into_iter()
                        .filter(|m| m.channel_id == ch_id)
                        .collect();
                    let pinned_msgs: Vec<MessageDto> = all_msgs.iter().filter(|m| m.pinned == 1).cloned().collect();
                    let pinned_count = pinned_msgs.len();

                    let q = search_query.get().to_lowercase();
                    let list: Vec<MessageDto> = all_msgs
                        .iter()
                        .filter(|m| q.is_empty() || m.content.to_lowercase().contains(&q) || m.author.to_lowercase().contains(&q))
                        .cloned()
                        .collect();

                    let all_reacts = reactions.get();
                    let me_id = user.get().map(|u| u.id).unwrap_or(-1);

                    view! {
                        <div class="chat-header">
                            <div class="header-left">
                                <span class="ch-icon">"#"</span>
                                <strong>{ch_name.clone()}</strong>
                                <span class="ch-topic">{ch_topic}</span>
                            </div>
                            <div class="header-right">
                                <input class="header-search" type="text" placeholder="🔍 Tìm tin nhắn..." prop:value=search_query on:input=move |e| set_search_query.set(event_target_value(&e)) />
                                <button class=move || if show_pinned.get() { "icon-btn active" } else { "icon-btn" } title="Tin nhắn đã ghim" on:click=move |_| set_show_pinned.update(|v| *v = !*v)>
                                    {format!("📌 {}", pinned_count)}
                                </button>
                                <button class="icon-btn" title="Ẩn/Hiện thành viên" on:click=move |_| set_show_members.update(|v| *v = !*v)>
                                    {move || if show_members.get() { "👥" } else { "👤" }}
                                </button>
                            </div>
                        </div>

                        {move || if show_pinned.get() {
                            Some(view! {
                                <div class="pinned-drawer">
                                    <div class="pinned-drawer-head">
                                        <strong>{format!("📌 Tin nhắn đã ghim ({})", pinned_count)}</strong>
                                        <button class="icon-btn" on:click=move |_| set_show_pinned.set(false)>"✕"</button>
                                    </div>
                                    {if pinned_msgs.is_empty() {
                                        view! { <div class="empty-hint">"Chưa có tin nhắn nào được ghim trong kênh này."</div> }.into_view()
                                    } else {
                                        pinned_msgs.clone().into_iter().map(|pm| {
                                            let pid = pm.id;
                                            view! {
                                                <div class="pinned-item">
                                                    <div>
                                                        <strong>{pm.author}</strong>": "{pm.content}
                                                    </div>
                                                    <button class="btn-ghost small" on:click=move |_| toggle_pin(pid)>"Bỏ ghim"</button>
                                                </div>
                                            }
                                        }).collect_view()
                                    }}
                                </div>
                            })
                        } else { None }}

                        <div class="messages-scroll">
                            {if list.is_empty() {
                                view! { <div class="empty-state">{format!("Chào mừng tới #{}. Hãy gửi tin nhắn đầu tiên!", ch_name)}</div> }.into_view()
                            } else {
                                list.into_iter().map(|m| {
                                    let mid = m.id;
                                    let is_mine = m.user_id == me_id;
                                    let m_uid = m.user_id;
                                    let init = m.author.chars().next().unwrap_or('?').to_uppercase().to_string();
                                    let msg_reacts: Vec<ReactionDto> = all_reacts.iter().filter(|r| r.message_id == mid).cloned().collect();
                                    let reply_snippet = m.reply_to_id.and_then(|rid| all_msgs.iter().find(|x| x.id == rid).map(|x| format!("{}: {}", x.author, x.content)));
                                    let m_for_reply = m.clone();
                                    let m_for_edit = m.content.clone();

                                    let prof = find_user_profile(m_uid);
                                    let frame = prof.as_ref().map(|p| p.avatar_frame.clone()).unwrap_or_else(|| "none".into());
                                    let name_fx = prof.as_ref().map(|p| p.name_effect.clone()).unwrap_or_else(|| "none".into());
                                    let avt_url = prof.as_ref().map(|p| p.avatar_url.clone()).unwrap_or_default();

                                    view! {
                                        <div class=if m.pinned == 1 { "msg-row pinned" } else { "msg-row" }>
                                            <div class=format!("{} msg-avt-wrap", avatar_frame_class(&frame)) on:click=move |_| open_user_profile(m_uid)>
                                                <div class="msg-avt" style=format!("background: {}", m.color)>
                                                    {if avt_url.trim().is_empty() {
                                                        view! { <span>{init}</span> }.into_view()
                                                    } else {
                                                        view! { <img src=avt_url alt="avt" class="avt-img" /> }.into_view()
                                                    }}
                                                </div>
                                            </div>
                                            <div class="msg-body">
                                                {reply_snippet.map(|rs| view! { <div class="reply-preview">"↪ "{rs}</div> })}
                                                <div class="msg-meta">
                                                    <span class=format!("{} msg-author-link", name_effect_class(&name_fx)) on:click=move |_| open_user_profile(m_uid)>{m.author}</span>
                                                    <span class="msg-time">{m.created_at}</span>
                                                    {if m.edited == 1 { Some(view! { <span class="edited-tag">"(đã sửa)"</span> }) } else { None }}
                                                    {if m.pinned == 1 { Some(view! { <span class="pinned-tag">"📌 Đã ghim"</span> }) } else { None }}
                                                </div>

                                                {move || if editing_id.get() == Some(mid) {
                                                    view! {
                                                        <div class="edit-box">
                                                            <input type="text" prop:value=edit_text on:input=move |e| set_edit_text.set(event_target_value(&e)) />
                                                            <button class="btn-primary small" on:click=move |_| save_edit(mid)>"Lưu"</button>
                                                            <button class="btn-ghost small" on:click=move |_| set_editing_id.set(None)>"Hủy"</button>
                                                        </div>
                                                    }.into_view()
                                                } else {
                                                    view! { <div class="msg-content">{m.content.clone()}</div> }.into_view()
                                                }}

                                                <div class="msg-reactions">
                                                    {msg_reacts.into_iter().map(|r| {
                                                        let em = r.emoji.clone();
                                                        let em_static: &'static str = match em.as_str() {
                                                            "👍" => "👍",
                                                            "❤️" => "❤️",
                                                            "🔥" => "🔥",
                                                            "🦀" => "🦀",
                                                            _ => "👍",
                                                        };
                                                        view! {
                                                            <button class="react-pill" on:click=move |_| react_msg(mid, em_static)>
                                                                {format!("{} {}", r.emoji, r.count)}
                                                            </button>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>

                                            <div class="msg-hover-actions">
                                                <button title="Thả 👍" on:click=move |_| react_msg(mid, "👍")>"👍"</button>
                                                <button title="Thả 🔥" on:click=move |_| react_msg(mid, "🔥")>"🔥"</button>
                                                <button title="Thả 🦀" on:click=move |_| react_msg(mid, "🦀")>"🦀"</button>
                                                <button title="Trả lời" on:click=move |_| set_reply_to.set(Some(m_for_reply.clone()))>"↩"</button>
                                                <button title="Ghim / Bỏ ghim" on:click=move |_| toggle_pin(mid)>"📌"</button>
                                                {if is_mine {
                                                    let txt = m_for_edit.clone();
                                                    Some(view! {
                                                        <button title="Sửa" on:click=move |_| {
                                                            set_editing_id.set(Some(mid));
                                                            set_edit_text.set(txt.clone());
                                                        }>"✏"</button>
                                                        <button title="Xóa" on:click=move |_| delete_msg(mid)>"🗑"</button>
                                                    })
                                                } else { None }}
                                            </div>
                                        </div>
                                    }
                                }).collect_view()
                            }}
                        </div>

                        {move || reply_to.get().map(|rm| view! {
                            <div class="reply-banner">
                                <span>{format!("Đang trả lời {}: {}", rm.author, rm.content)}</span>
                                <button class="icon-btn" on:click=move |_| set_reply_to.set(None)>"✕"</button>
                            </div>
                        })}

                        {move || {
                            let t = typing_text.get();
                            if t.is_empty() { None } else { Some(view! { <div class="typing-bar"><span class="typing-dots">"•••"</span>{t}</div> }) }
                        }}

                        {move || if show_emoji_picker.get() {
                            Some(view! {
                                <div class="emoji-picker-pop">
                                    {quick_emojis.into_iter().map(|em| view! {
                                        <button type="button" on:click=move |_| {
                                            set_draft.update(|d| d.push_str(em));
                                            set_show_emoji_picker.set(false);
                                        }>{em}</button>
                                    }).collect_view()}
                                </div>
                            })
                        } else { None }}

                        <form class="chat-input-bar" on:submit=send_msg>
                            <button type="button" class="icon-btn" title="Chọn Emoji" on:click=move |_| set_show_emoji_picker.update(|v| *v = !*v)>"😊"</button>
                            <input type="text" placeholder=format!("Nhắn tin tới #{} (gõ /shrug, /tableflip...)", ch_name) prop:value=draft on:input=move |e| {
                                set_draft.set(event_target_value(&e));
                                send_typing.call((ch_id.clone(), None));
                            } />
                            <button type="submit" class="btn-primary small">"Gửi"</button>
                        </form>
                    }.into_view()
                }
            }}
        </main>
    }
}

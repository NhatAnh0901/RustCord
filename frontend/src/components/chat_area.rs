use gloo_net::http::Request;
use leptos::*;
use crate::state::{ChannelDto, DmMessageDto, FriendDto, MessageDto, ReactionDto, UserDto, ViewMode};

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
    on_refresh: Callback<()>,
    show_members: ReadSignal<bool>,
    set_show_members: WriteSignal<bool>,
    set_show_server_modal: WriteSignal<bool>,
) -> impl IntoView {
    let (draft, set_draft) = create_signal(String::new());
    let (search, set_search) = create_signal(String::new());
    let (reply_to, set_reply_to) = create_signal(None::<MessageDto>);
    let (editing_id, set_editing_id) = create_signal(None::<i64>);
    let (edit_text, set_edit_text) = create_signal(String::new());
    let (show_pins, set_show_pins) = create_signal(false);
    let (friend_tab, set_friend_tab) = create_signal("all");
    let (friend_input, set_friend_input) = create_signal(String::new());
    let (friend_msg, set_friend_msg) = create_signal(None::<String>);

    let send_friend_req = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let name = friend_input.get().trim().to_string();
        let Some(tok) = token.get() else { return; };
        if name.is_empty() { return; }
        spawn_local(async move {
            match Request::post("/api/friends/request")
                .header("Authorization", &format!("Bearer {}", tok))
                .json(&serde_json::json!({ "username": name })).unwrap().send().await
            {
                Ok(r) if r.ok() => {
                    set_friend_msg.set(Some("✅ Đã gửi lời mời kết bạn!".into()));
                    set_friend_input.set(String::new());
                    on_refresh.call(());
                }
                Ok(r) => {
                    let t = r.text().await.unwrap_or_else(|_| "Không thể gửi lời mời".into());
                    set_friend_msg.set(Some(t));
                }
                Err(_) => set_friend_msg.set(Some("Lỗi kết nối".into())),
            }
        });
    };

    view! {
        <main class="chat-area">
            {move || match view_mode.get() {
                ViewMode::HomeFriends => view! {
                    <header class="chat-header">
                        <div class="chat-title-wrap">
                            <span class="chat-title">"👥 Bạn bè"</span>
                            <div class="friends-tabs">
                                <button class="tab-pill" class:active=move || friend_tab.get() == "all" on:click=move |_| set_friend_tab.set("all")>"Tất cả"</button>
                                <button class="tab-pill" class:active=move || friend_tab.get() == "pending" on:click=move |_| set_friend_tab.set("pending")>"Đang chờ"</button>
                                <button class="tab-pill" class:active=move || friend_tab.get() == "add" on:click=move |_| set_friend_tab.set("add")>"Thêm bạn bè"</button>
                            </div>
                        </div>
                        <button class="btn-primary" on:click=move |_| set_show_server_modal.set(true)>"+ Tạo / Tham gia máy chủ"</button>
                    </header>
                    <div class="messages-scroll">
                        {move || match friend_tab.get() {
                            "add" => view! {
                                <form class="friend-add-box" on:submit=send_friend_req>
                                    <h3>"THÊM BẠN BÈ"</h3>
                                    <p style="font-size:13px;color:var(--header-secondary);margin-top:4px;">"Nhập chính xác tên đăng nhập RustCord của bạn bè."</p>
                                    <div class="friend-add-row">
                                        <input placeholder="Ví dụ: nanh0901" prop:value=friend_input on:input=move |e| set_friend_input.set(event_target_value(&e)) />
                                        <button class="btn-primary" type="submit">"Gửi lời mời"</button>
                                    </div>
                                    {move || friend_msg.get().map(|m| view! { <p style="margin-top:10px;font-size:13px;">{m}</p> })}
                                </form>
                            }.into_view(),
                            "pending" => {
                                let list = friends.get().into_iter().filter(|f| f.status == "pending").collect::<Vec<_>>();
                                if list.is_empty() {
                                    view! { <div class="empty-state"><h2>"Không có lời mời nào"</h2><p>"Chuyển sang tab Thêm bạn bè hoặc bấm + để tạo máy chủ mới."</p></div> }.into_view()
                                } else {
                                    list.into_iter().map(|f| {
                                        let fid = f.friendship_id;
                                        view! {
                                            <div class="friend-card">
                                                <div>
                                                    <strong>{f.username}</strong>
                                                    <div style="font-size:12px;color:var(--text-muted)">{if f.incoming == 1 { "Lời mời đến" } else { "Đã gửi lời mời" }}</div>
                                                </div>
                                                <div style="display:flex;gap:8px;">
                                                    {if f.incoming == 1 {
                                                        Some(view! {
                                                            <button class="btn-primary" on:click=move |_| {
                                                                let Some(tok) = token.get() else { return; };
                                                                spawn_local(async move {
                                                                    let _ = Request::post(&format!("/api/friends/{}/accept", fid))
                                                                        .header("Authorization", &format!("Bearer {}", tok)).send().await;
                                                                    on_refresh.call(());
                                                                });
                                                            }>"Chấp nhận"</button>
                                                        })
                                                    } else { None }}
                                                    <button class="btn-danger" on:click=move |_| {
                                                        let Some(tok) = token.get() else { return; };
                                                        spawn_local(async move {
                                                            let _ = Request::post(&format!("/api/friends/{}/remove", fid))
                                                                .header("Authorization", &format!("Bearer {}", tok)).send().await;
                                                            on_refresh.call(());
                                                        });
                                                    }>"Hủy"</button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()
                                }
                            }
                            _ => {
                                let list = friends.get().into_iter().filter(|f| f.status == "accepted").collect::<Vec<_>>();
                                if list.is_empty() {
                                    view! {
                                        <div class="empty-state">
                                            <h2>"Chào mừng tới RustCord!"</h2>
                                            <p>"Bạn chưa có máy chủ hay bạn bè nào. Hãy bấm + ở thanh bên trái để tạo máy chủ hoặc thêm bạn bè để nhắn DM."</p>
                                            <button class="btn-primary" on:click=move |_| set_friend_tab.set("add")>"Thêm bạn bè ngay"</button>
                                        </div>
                                    }.into_view()
                                } else {
                                    list.into_iter().map(|f| {
                                        let oid = f.other_id;
                                        let fid = f.friendship_id;
                                        let name = if f.display_name.is_empty() { f.username.clone() } else { f.display_name.clone() };
                                        view! {
                                            <div class="friend-card">
                                                <div style="display:flex;align-items:center;gap:10px;">
                                                    <div class="avatar-circle" style=format!("background:{}", f.color)>{name.chars().next().unwrap_or('U').to_string()}</div>
                                                    <div>
                                                        <strong>{name}</strong>
                                                        <div style="font-size:12px;color:var(--text-muted)">{if f.custom_status.is_empty() { f.user_status } else { f.custom_status }}</div>
                                                    </div>
                                                </div>
                                                <div style="display:flex;gap:8px;">
                                                    <button class="btn-primary" on:click=move |_| set_view_mode.set(ViewMode::Dm(oid))>"Nhắn DM"</button>
                                                    <button class="btn-secondary" on:click=move |_| {
                                                        let Some(tok) = token.get() else { return; };
                                                        spawn_local(async move {
                                                            let _ = Request::post(&format!("/api/friends/{}/remove", fid))
                                                                .header("Authorization", &format!("Bearer {}", tok)).send().await;
                                                            on_refresh.call(());
                                                        });
                                                    }>"Xóa bạn"</button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()
                                }
                            }
                        }}
                    </div>
                }.into_view(),

                ViewMode::Dm(friend_id) => {
                    let friend_name = friends.get().into_iter()
                        .find(|f| f.other_id == friend_id)
                        .map(|f| if f.display_name.is_empty() { f.username } else { f.display_name })
                        .unwrap_or_else(|| "Tin nhắn riêng".into());
                    let my_id = user.get().map(|u| u.id).unwrap_or(0);
                    let list = dm_messages.get().into_iter()
                        .filter(|d| (d.sender_id == my_id && d.receiver_id == friend_id) || (d.sender_id == friend_id && d.receiver_id == my_id))
                        .collect::<Vec<_>>();
                    let fn_ph = friend_name.clone();
                    view! {
                        <header class="chat-header">
                            <div class="chat-title-wrap">
                                <span class="channel-icon">"@"</span>
                                <span class="chat-title">{friend_name}</span>
                            </div>
                        </header>
                        <div class="messages-scroll">
                            {list.into_iter().map(|d| view! {
                                <div class="msg-group">
                                    <div class="msg-avatar" style=format!("background:{}", d.sender_color)>{d.sender_name.chars().next().unwrap_or('U').to_string()}</div>
                                    <div class="msg-header">
                                        <span class="msg-author" style=format!("color:{}", d.sender_color)>{d.sender_name}</span>
                                        <span class="msg-time">{d.created_at}</span>
                                    </div>
                                    <div class="msg-text">{d.content}</div>
                                </div>
                            }).collect_view()}
                        </div>
                        <form class="composer-wrap" on:submit=move |ev: ev::SubmitEvent| {
                            ev.prevent_default();
                            let text = draft.get().trim().to_string();
                            let Some(tok) = token.get() else { return; };
                            if text.is_empty() { return; }
                            set_draft.set(String::new());
                            spawn_local(async move {
                                let _ = Request::post(&format!("/api/dms/{}", friend_id))
                                    .header("Authorization", &format!("Bearer {}", tok))
                                    .json(&serde_json::json!({ "content": text })).unwrap().send().await;
                                on_refresh.call(());
                            });
                        }>
                            <div class="composer">
                                <input placeholder=format!("Nhắn tin tới @{}", fn_ph) prop:value=draft on:input=move |e| set_draft.set(event_target_value(&e)) />
                            </div>
                        </form>
                    }.into_view()
                }

                ViewMode::Server(_) => {
                    let ch = channels.get().into_iter().find(|c| c.id == active_channel.get());
                    let ch_name = ch.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| "general".into());
                    let ch_topic = ch.as_ref().map(|c| c.topic.clone()).unwrap_or_default();
                    let q = search.get().to_lowercase();
                    let cur_ch = active_channel.get();
                    let list = messages.get().into_iter()
                        .filter(|m| m.channel_id == cur_ch && (q.is_empty() || m.content.to_lowercase().contains(&q)))
                        .collect::<Vec<_>>();
                    let pinned_list = messages.get().into_iter().filter(|m| m.channel_id == cur_ch && m.pinned == 1).collect::<Vec<_>>();
                    let my_id = user.get().map(|u| u.id).unwrap_or(0);

                    view! {
                        <header class="chat-header">
                            <div class="chat-title-wrap">
                                <span class="channel-icon">"#"</span>
                                <span class="chat-title">{ch_name.clone()}</span>
                                <span class="chat-topic">{ch_topic}</span>
                            </div>
                            <div class="chat-actions">
                                <button class="icon-btn" title="Tin nhắn đã ghim" on:click=move |_| set_show_pins.update(|v| *v = !*v)>"📌"</button>
                                <button class="icon-btn" title="Thành viên" on:click=move |_| set_show_members.update(|v| *v = !*v)>"👥"</button>
                                <input class="search-box" placeholder="Tìm kiếm" prop:value=search on:input=move |e| set_search.set(event_target_value(&e)) />
                            </div>
                        </header>

                        {move || if show_pins.get() {
                            Some(view! {
                                <div class="popover">
                                    <strong style="display:block;margin-bottom:8px;">"📌 Tin nhắn đã ghim"</strong>
                                    {if pinned_list.is_empty() {
                                        view! { <div style="font-size:13px;color:var(--text-muted)">"Chưa có tin nhắn ghim."</div> }.into_view()
                                    } else {
                                        pinned_list.clone().into_iter().map(|pm| view! {
                                            <div style="padding:8px;background:rgba(255,255,255,0.06);border-radius:8px;margin-bottom:6px;font-size:13px;">
                                                <strong>{pm.author}": "</strong>{pm.content}
                                            </div>
                                        }).collect_view()
                                    }}
                                </div>
                            })
                        } else { None }}

                        <div class="messages-scroll">
                            {list.into_iter().map(|m| {
                                let mid = m.id;
                                let is_mine = m.user_id == my_id;
                                let m_clone = m.clone();
                                let m_edit_txt = m.content.clone();
                                let msg_rx = reactions.get().into_iter().filter(|r| r.message_id == mid).collect::<Vec<_>>();
                                let reply_preview = m.reply_to_id.and_then(|rid| messages.get().into_iter().find(|x| x.id == rid));
                                view! {
                                    <div class="msg-group">
                                        <div class="msg-hover-actions">
                                            <button class="hover-btn" on:click=move |_| {
                                                let Some(tok) = token.get() else { return; };
                                                spawn_local(async move {
                                                    let _ = Request::post(&format!("/api/messages/{}/react", mid))
                                                        .header("Authorization", &format!("Bearer {}", tok))
                                                        .json(&serde_json::json!({ "emoji": "👍" })).unwrap().send().await;
                                                    on_refresh.call(());
                                                });
                                            }>"👍"</button>
                                            <button class="hover-btn" on:click=move |_| {
                                                let Some(tok) = token.get() else { return; };
                                                spawn_local(async move {
                                                    let _ = Request::post(&format!("/api/messages/{}/react", mid))
                                                        .header("Authorization", &format!("Bearer {}", tok))
                                                        .json(&serde_json::json!({ "emoji": "🦀" })).unwrap().send().await;
                                                    on_refresh.call(());
                                                });
                                            }>"🦀"</button>
                                            <button class="hover-btn" title="Trả lời" on:click=move |_| set_reply_to.set(Some(m_clone.clone()))>"↩️"</button>
                                            <button class="hover-btn" title="Ghim" on:click=move |_| {
                                                let Some(tok) = token.get() else { return; };
                                                spawn_local(async move {
                                                    let _ = Request::post(&format!("/api/messages/{}/pin", mid))
                                                        .header("Authorization", &format!("Bearer {}", tok)).send().await;
                                                    on_refresh.call(());
                                                });
                                            }>"📌"</button>
                                            {if is_mine {
                                                Some(view! {
                                                    <button class="hover-btn" title="Sửa" on:click=move |_| {
                                                        set_editing_id.set(Some(mid));
                                                        set_edit_text.set(m_edit_txt.clone());
                                                    }>"✏️"</button>
                                                    <button class="hover-btn" title="Xóa" on:click=move |_| {
                                                        let Some(tok) = token.get() else { return; };
                                                        spawn_local(async move {
                                                            let _ = Request::delete(&format!("/api/messages/{}", mid))
                                                                .header("Authorization", &format!("Bearer {}", tok)).send().await;
                                                            on_refresh.call(());
                                                        });
                                                    }>"🗑️"</button>
                                                })
                                            } else { None }}
                                        </div>

                                        {reply_preview.map(|rp| view! {
                                            <div style="font-size:12px;color:var(--text-muted);margin-bottom:3px;">
                                                "↩️ Trả lời "<strong>{rp.author}</strong>": "{rp.content}
                                            </div>
                                        })}

                                        <div class="msg-avatar" style=format!("background:{}", m.color)>{m.author.chars().next().unwrap_or('U').to_string()}</div>
                                        <div class="msg-header">
                                            <span class="msg-author" style=format!("color:{}", m.color)>{m.author}</span>
                                            <span class="msg-time">{m.created_at}</span>
                                            {if m.edited == 1 { Some(view! { <span class="edited-tag">"(đã chỉnh sửa)"</span> }) } else { None }}
                                        </div>

                                        {if editing_id.get() == Some(mid) {
                                            view! {
                                                <form style="display:flex;gap:6px;margin-top:4px;" on:submit=move |ev: ev::SubmitEvent| {
                                                    ev.prevent_default();
                                                    let txt = edit_text.get().trim().to_string();
                                                    let Some(tok) = token.get() else { return; };
                                                    set_editing_id.set(None);
                                                    spawn_local(async move {
                                                        let _ = Request::patch(&format!("/api/messages/{}", mid))
                                                            .header("Authorization", &format!("Bearer {}", tok))
                                                            .json(&serde_json::json!({ "content": txt })).unwrap().send().await;
                                                        on_refresh.call(());
                                                    });
                                                }>
                                                    <input style="flex:1;padding:6px 10px;border-radius:8px;border:1px solid var(--glass-border);background:rgba(0,0,0,0.4);color:#fff;" prop:value=edit_text on:input=move |e| set_edit_text.set(event_target_value(&e)) />
                                                    <button class="btn-primary" type="submit">"Lưu"</button>
                                                </form>
                                            }.into_view()
                                        } else {
                                            view! { <div class="msg-text">{m.content}</div> }.into_view()
                                        }}

                                        <div class="reactions">
                                            {msg_rx.into_iter().map(|r| {
                                                let em = r.emoji.clone();
                                                view! {
                                                    <button class="reaction-pill active" on:click=move |_| {
                                                        let em2 = em.clone();
                                                        let Some(tok) = token.get() else { return; };
                                                        spawn_local(async move {
                                                            let _ = Request::post(&format!("/api/messages/{}/react", mid))
                                                                .header("Authorization", &format!("Bearer {}", tok))
                                                                .json(&serde_json::json!({ "emoji": em2 })).unwrap().send().await;
                                                            on_refresh.call(());
                                                        });
                                                    }>
                                                        <span>{r.emoji}</span><span>{r.count}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>

                        <form class="composer-wrap" on:submit=move |ev: ev::SubmitEvent| {
                            ev.prevent_default();
                            let text = draft.get().trim().to_string();
                            let Some(tok) = token.get() else { return; };
                            if text.is_empty() { return; }
                            let ch_id = active_channel.get();
                            let rep = reply_to.get().map(|r| r.id);
                            set_draft.set(String::new());
                            set_reply_to.set(None);
                            spawn_local(async move {
                                let _ = Request::post("/api/messages")
                                    .header("Authorization", &format!("Bearer {}", tok))
                                    .json(&serde_json::json!({ "channel_id": ch_id, "content": text, "reply_to_id": rep }))
                                    .unwrap().send().await;
                                on_refresh.call(());
                            });
                        }>
                            {move || reply_to.get().map(|r| view! {
                                <div class="reply-banner">
                                    <span>"Đang trả lời "<strong>{r.author}</strong></span>
                                    <button type="button" class="hover-btn" on:click=move |_| set_reply_to.set(None)>"✕"</button>
                                </div>
                            })}
                            <div class="composer" class:with-reply=move || reply_to.get().is_some()>
                                <input placeholder=format!("Nhắn tin tới #{}", ch_name) prop:value=draft on:input=move |e| set_draft.set(event_target_value(&e)) />
                                <button type="button" class="icon-btn" on:click=move |_| set_draft.update(|d| d.push_str(" 🦀"))>"🦀"</button>
                            </div>
                        </form>
                    }.into_view()
                }
            }}
        </main>
    }
}

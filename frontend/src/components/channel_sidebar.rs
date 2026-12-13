use crate::components::profile_card::{avatar_frame_class, name_effect_class};
use crate::state::{ChannelDto, FriendDto, ServerDto, UserDto, ViewMode};
use gloo_net::http::Request;
use leptos::*;

#[component]
pub fn ChannelSidebar(
    token: ReadSignal<Option<String>>,
    user: ReadSignal<Option<UserDto>>,
    on_logout: Callback<()>,
    on_refresh: Callback<()>,
    servers: ReadSignal<Vec<ServerDto>>,
    channels: ReadSignal<Vec<ChannelDto>>,
    friends: ReadSignal<Vec<FriendDto>>,
    view_mode: ReadSignal<ViewMode>,
    set_view_mode: WriteSignal<ViewMode>,
    active_channel: ReadSignal<String>,
    set_active_channel: WriteSignal<String>,
    voice_channel: ReadSignal<Option<String>>,
    set_voice_channel: WriteSignal<Option<String>>,
    muted: ReadSignal<bool>,
    set_muted: WriteSignal<bool>,
    deafened: ReadSignal<bool>,
    set_deafened: WriteSignal<bool>,
    set_show_profile_modal: WriteSignal<bool>,
    set_show_channel_modal: WriteSignal<bool>,
    set_inspect_profile: WriteSignal<Option<UserDto>>,
) -> impl IntoView {
    let delete_server = move |srv_id: String| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let _ = Request::delete(&format!("/api/servers/{}", srv_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await;
            set_view_mode.set(ViewMode::HomeFriends);
            set_active_channel.set(String::new());
            on_refresh.call(());
        });
    };

    let leave_server = move |srv_id: String| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let _ = Request::post(&format!("/api/servers/{}/leave", srv_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await;
            set_view_mode.set(ViewMode::HomeFriends);
            set_active_channel.set(String::new());
            on_refresh.call(());
        });
    };

    let delete_channel = move |ch_id: String| {
        let Some(tok) = token.get() else { return; };
        spawn_local(async move {
            let _ = Request::delete(&format!("/api/channels/{}", ch_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .send()
                .await;
            on_refresh.call(());
        });
    };

    view! {
        <aside class="channel-sidebar glass-panel">
            {move || match view_mode.get() {
                ViewMode::HomeFriends | ViewMode::Dm(_) => {
                    let accepted_friends: Vec<FriendDto> = friends
                        .get()
                        .into_iter()
                        .filter(|f| f.status == "accepted")
                        .collect();

                    view! {
                        <div class="sidebar-header">
                            <span>"Tin Nhắn & Bạn Bè"</span>
                        </div>
                        <div class="channel-list">
                            <div
                                class=move || if matches!(view_mode.get(), ViewMode::HomeFriends) { "channel-item active" } else { "channel-item" }
                                on:click=move |_| set_view_mode.set(ViewMode::HomeFriends)
                            >
                                <span class="ch-icon">"👋"</span>
                                <span>"Bạn bè"</span>
                            </div>

                            <div class="cat-title">"TIN NHẮN TRỰC TIẾP (DM)"</div>
                            {if accepted_friends.is_empty() {
                                view! { <div class="empty-hint">"Chưa có bạn bè. Hãy kết bạn ở tab Bạn bè!"</div> }.into_view()
                            } else {
                                accepted_friends.into_iter().map(|f| {
                                    let fid = f.other_id;
                                    let dname = if f.display_name.is_empty() { f.username.clone() } else { f.display_name.clone() };
                                    let init = dname.chars().next().unwrap_or('?').to_uppercase().to_string();
                                    let fcolor = f.color.clone();
                                    let fstatus = f.user_status.clone();
                                    let f_frame = f.avatar_frame.clone();
                                    let f_name_fx = f.name_effect.clone();

                                    view! {
                                        <div
                                            class=move || if view_mode.get() == ViewMode::Dm(fid) { "channel-item dm-row active" } else { "channel-item dm-row" }
                                            on:click=move |_| set_view_mode.set(ViewMode::Dm(fid))
                                        >
                                            <div class=format!("{} mini", avatar_frame_class(&f_frame))>
                                                <div class="mini-avt" style=format!("background: {}", fcolor)>
                                                    {init}
                                                    <span class=format!("status-dot status-{}", fstatus)></span>
                                                </div>
                                            </div>
                                            <span class=format!("{} mini-name", name_effect_class(&f_name_fx))>{dname}</span>
                                        </div>
                                    }
                                }).collect_view()
                            }}
                        </div>
                    }.into_view()
                }
                ViewMode::Server(srv_id) => {
                    let srv = servers.get().into_iter().find(|s| s.id == srv_id);
                    let me_id = user.get().map(|u| u.id).unwrap_or(-1);
                    let srv_channels: Vec<ChannelDto> = channels
                        .get()
                        .into_iter()
                        .filter(|c| c.server_id == srv_id)
                        .collect();
                    let text_chs: Vec<ChannelDto> = srv_channels.iter().filter(|c| c.kind == "text").cloned().collect();
                    let voice_chs: Vec<ChannelDto> = srv_channels.iter().filter(|c| c.kind == "voice").cloned().collect();

                    let is_owner = srv.as_ref().map(|s| s.owner_id == me_id).unwrap_or(false);
                    let srv_name = srv.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| "Server".into());
                    let invite = srv.as_ref().map(|s| s.invite_code.clone()).unwrap_or_default();
                    let srv_id_del = srv_id.clone();
                    let srv_id_leave = srv_id.clone();

                    view! {
                        <div class="sidebar-header">
                            <span class="srv-title-text" title=format!("Mã mời: {}", invite)>{srv_name}</span>
                            <div class="srv-header-btns">
                                <span class="invite-pill" title="Mã mời tham gia">{invite}</span>
                                {if is_owner {
                                    view! {
                                        <button class="icon-btn danger" title="Xóa máy chủ" on:click=move |_| delete_server(srv_id_del.clone())>"🗑"</button>
                                    }.into_view()
                                } else {
                                    view! {
                                        <button class="icon-btn" title="Rời máy chủ" on:click=move |_| leave_server(srv_id_leave.clone())>"🚪"</button>
                                    }.into_view()
                                }}
                            </div>
                        </div>

                        <div class="channel-list">
                            <div class="cat-row">
                                <span class="cat-title">"KÊNH CHAT"</span>
                                <button class="icon-btn" title="Tạo kênh mới" on:click=move |_| set_show_channel_modal.set(true)>"+"</button>
                            </div>
                            {text_chs.into_iter().map(|ch| {
                                let cid = ch.id.clone();
                                let cid_click = ch.id.clone();
                                let cid_del = ch.id.clone();
                                view! {
                                    <div
                                        class=move || if active_channel.get() == cid { "channel-item active" } else { "channel-item" }
                                        on:click=move |_| set_active_channel.set(cid_click.clone())
                                    >
                                        <span class="ch-icon">"#"</span>
                                        <span class="ch-name">{ch.name}</span>
                                        {if is_owner {
                                            Some(view! {
                                                <button class="ch-del-btn" title="Xóa kênh" on:click=move |e| {
                                                    e.stop_propagation();
                                                    delete_channel(cid_del.clone());
                                                }>"×"</button>
                                            })
                                        } else { None }}
                                    </div>
                                }
                            }).collect_view()}

                            <div class="cat-row">
                                <span class="cat-title">"KÊNH THOẠI"</span>
                            </div>
                            {voice_chs.into_iter().map(|ch| {
                                let vname = ch.name.clone();
                                let vname2 = ch.name.clone();
                                view! {
                                    <div
                                        class=move || if voice_channel.get().as_deref() == Some(&vname) { "channel-item active" } else { "channel-item" }
                                        on:click=move |_| {
                                            let cur = voice_channel.get();
                                            if cur.as_deref() == Some(&vname2) {
                                                set_voice_channel.set(None);
                                            } else {
                                                set_voice_channel.set(Some(vname2.clone()));
                                            }
                                        }
                                    >
                                        <span class="ch-icon">"🔊"</span>
                                        <span class="ch-name">{ch.name}</span>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_view()
                }
            }}

            {move || voice_channel.get().map(|vc| view! {
                <div class="voice-connected-bar">
                    <div>
                        <div class="vc-status">"🟢 Đã kết nối thoại"</div>
                        <div class="vc-room">{format!("🔊 {}", vc)}</div>
                    </div>
                    <button class="icon-btn danger" title="Ngắt kết nối" on:click=move |_| set_voice_channel.set(None)>"📞"</button>
                </div>
            })}

            {move || user.get().map(|u| {
                let dname = if u.display_name.is_empty() { u.username.clone() } else { u.display_name.clone() };
                let init = dname.chars().next().unwrap_or('?').to_uppercase().to_string();
                let u_clone = u.clone();
                view! {
                    <div class="user-panel-glass">
                        <div class="user-info-click" on:click=move |_| set_inspect_profile.set(Some(u_clone.clone())) title="Xem Khung Profile của bạn">
                            <div class=format!("{} mini", avatar_frame_class(&u.avatar_frame))>
                                <div class="mini-avt" style=format!("background: {}", u.color)>
                                    {if u.avatar_url.trim().is_empty() {
                                        view! { <span>{init}</span> }.into_view()
                                    } else {
                                        view! { <img src=u.avatar_url.clone() alt="avt" class="avt-img" /> }.into_view()
                                    }}
                                    <span class=format!("status-dot status-{}", u.status)></span>
                                </div>
                            </div>
                            <div class="user-meta">
                                <div class=format!("{} mini-name", name_effect_class(&u.name_effect))>{dname}</div>
                                <div class="user-sub">{if u.custom_status.is_empty() { format!("@{}", u.username) } else { u.custom_status.clone() }}</div>
                            </div>
                        </div>
                        <div class="user-controls">
                            <button class=move || if muted.get() { "icon-btn danger" } else { "icon-btn" } title="Tắt/Bật Mic" on:click=move |_| set_muted.update(|m| *m = !*m)>"🎙"</button>
                            <button class=move || if deafened.get() { "icon-btn danger" } else { "icon-btn" } title="Tắt/Bật Loa" on:click=move |_| set_deafened.update(|d| *d = !*d)>"🎧"</button>
                            <button class="icon-btn" title="Tùy chỉnh Hồ sơ Nâng cao" on:click=move |_| set_show_profile_modal.set(true)>"⚙"</button>
                            <button class="icon-btn danger" title="Đăng xuất" on:click=move |_| on_logout.call(())>"⏻"</button>
                        </div>
                    </div>
                }
            })}
        </aside>
    }
}

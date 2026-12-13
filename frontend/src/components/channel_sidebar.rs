use gloo_net::http::Request;
use leptos::*;
use crate::state::{ChannelDto, FriendDto, ServerDto, UserDto, ViewMode};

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
) -> impl IntoView {
    let current_server = move || match view_mode.get() {
        ViewMode::Server(sid) => servers.get().into_iter().find(|s| s.id == sid),
        _ => None,
    };

    view! {
        <aside class="channel-sidebar">
            {move || match current_server() {
                None => view! {
                    <div class="server-header">
                        <span>"Tin nhắn trực tiếp"</span>
                        <span class="invite-chip" on:click=move |_| set_view_mode.set(ViewMode::HomeFriends)>"Bạn bè"</span>
                    </div>
                    <div class="channels-scroll">
                        <div class="category-header"><span>"DANH SÁCH DM"</span></div>
                        {move || friends.get().into_iter().filter(|f| f.status == "accepted").map(|f| {
                            let oid = f.other_id;
                            let name = if f.display_name.is_empty() { f.username.clone() } else { f.display_name.clone() };
                            let init = name.chars().next().unwrap_or('U').to_string();
                            view! {
                                <div
                                    class="channel-item"
                                    class:active=move || matches!(view_mode.get(), ViewMode::Dm(id) if id == oid)
                                    on:click=move |_| set_view_mode.set(ViewMode::Dm(oid))
                                >
                                    <div class="avatar-circle" style=format!("width:24px;height:24px;font-size:11px;background:{}", f.color)>{init}</div>
                                    <span>{name}</span>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                }.into_view(),
                Some(srv) => {
                    let srv_id = srv.id.clone();
                    let srv_id_del = srv.id.clone();
                    let is_owner = user.get().map(|u| u.id == srv.owner_id).unwrap_or(false);
                    view! {
                        <div class="server-header">
                            <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">{srv.name}</span>
                            <div style="display:flex;gap:4px;align-items:center;">
                                <span class="invite-chip" title="Mã mời tham gia máy chủ">{srv.invite_code}</span>
                                {if is_owner {
                                    Some(view! {
                                        <button class="icon-btn" title="Xóa máy chủ" on:click=move |_| {
                                            let Some(tok) = token.get() else { return; };
                                            let sid = srv_id_del.clone();
                                            spawn_local(async move {
                                                let _ = Request::delete(&format!("/api/servers/{}", sid))
                                                    .header("Authorization", &format!("Bearer {}", tok))
                                                    .send().await;
                                                set_view_mode.set(ViewMode::HomeFriends);
                                                on_refresh.call(());
                                            });
                                        }>"🗑️"</button>
                                    })
                                } else { None }}
                            </div>
                        </div>
                        <div class="channels-scroll">
                            <div class="category-header">
                                <span>"▾ KÊNH CHAT"</span>
                                <button class="cat-add" title="Tạo kênh mới" on:click=move |_| set_show_channel_modal.set(true)>"+"</button>
                            </div>
                            {move || channels.get().into_iter().filter(|c| c.server_id == srv_id && c.kind == "text").map(|ch| {
                                let cid = ch.id.clone();
                                let cid_click = cid.clone();
                                view! {
                                    <div
                                        class="channel-item"
                                        class:active=move || active_channel.get() == cid
                                        on:click=move |_| set_active_channel.set(cid_click.clone())
                                    >
                                        <span class="channel-icon">"#"</span>
                                        <span>{ch.name}</span>
                                    </div>
                                }
                            }).collect_view()}

                            <div class="category-header">
                                <span>"▾ KÊNH THOẠI"</span>
                            </div>
                            {move || {
                                let sid2 = srv.id.clone();
                                channels.get().into_iter().filter(|c| c.server_id == sid2 && c.kind == "voice").map(|ch| {
                                    let cname = ch.name.clone();
                                    let cname_click = cname.clone();
                                    view! {
                                        <div class="channel-item" on:click=move |_| set_voice_channel.set(Some(cname_click.clone()))>
                                            <span class="channel-icon">"🔊"</span>
                                            <span>{cname}</span>
                                        </div>
                                    }
                                }).collect_view()
                            }}
                        </div>
                    }.into_view()
                }
            }}

            {move || voice_channel.get().map(|vc| view! {
                <div class="voice-connected-bar">
                    <div>
                        <div class="vc-status">"Đã kết nối thoại"</div>
                        <div class="vc-sub">{vc}</div>
                    </div>
                    <button class="icon-btn" title="Ngắt kết nối" on:click=move |_| set_voice_channel.set(None)>"📵"</button>
                </div>
            })}

            <div class="user-panel">
                <div class="user-info" on:click=move |_| set_show_profile_modal.set(true) title="Chỉnh sửa hồ sơ">
                    <div class="avatar-wrap">
                        <div class="avatar-circle" style=move || format!("background:{}", user.get().map(|u| u.color).unwrap_or_else(|| "#5865f2".into()))>
                            {move || match user.get() {
                                Some(u) if !u.avatar_url.is_empty() => view! { <img src=u.avatar_url /> }.into_view(),
                                Some(u) => {
                                    let n = if u.display_name.is_empty() { u.username } else { u.display_name };
                                    view! { <span>{n.chars().next().unwrap_or('U').to_string()}</span> }.into_view()
                                }
                                None => view! { <span>"U"</span> }.into_view()
                            }}
                        </div>
                        <div class=move || format!("status-dot status-{}", user.get().map(|u| u.status).unwrap_or_else(|| "online".into()))></div>
                    </div>
                    <div class="user-names">
                        <div class="user-name">{move || user.get().map(|u| if u.display_name.is_empty() { u.username } else { u.display_name }).unwrap_or_default()}</div>
                        <div class="user-tag">{move || user.get().map(|u| if u.custom_status.is_empty() { u.status } else { u.custom_status }).unwrap_or_default()}</div>
                    </div>
                </div>
                <div class="user-controls">
                    <button class="icon-btn" class:muted=muted on:click=move |_| set_muted.update(|m| *m = !*m) title="Mic">"🎙️"</button>
                    <button class="icon-btn" class:muted=deafened on:click=move |_| set_deafened.update(|d| *d = !*d) title="Loa">"🎧"</button>
                    <button class="icon-btn" on:click=move |_| set_show_profile_modal.set(true) title="Set Profile">"⚙️"</button>
                    <button class="icon-btn" on:click=move |_| on_logout.call(()) title="Đăng xuất">"🚪"</button>
                </div>
            </div>
        </aside>
    }
}

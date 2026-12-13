use leptos::*;
use crate::state::{ChannelKind, Server, UserDto};

#[component]
pub fn ChannelSidebar(
    user: ReadSignal<Option<UserDto>>,
    on_logout: Callback<()>,
    servers: ReadSignal<Vec<Server>>,
    active_server: ReadSignal<String>,
    active_channel: ReadSignal<String>,
    set_active_channel: WriteSignal<String>,
    voice_channel: ReadSignal<Option<String>>,
    set_voice_channel: WriteSignal<Option<String>>,
    muted: ReadSignal<bool>,
    set_muted: WriteSignal<bool>,
    deafened: ReadSignal<bool>,
    set_deafened: WriteSignal<bool>,
) -> impl IntoView {
    let current_server = move || {
        servers.get().into_iter().find(|s| s.id == active_server.get())
    };

    view! {
        <aside class="channel-sidebar">
            <div class="server-header">
                <span>{move || current_server().map(|s| s.name).unwrap_or_else(|| "Đang tải...".into())}</span>
                <span class="rust-badge">"RUST DB"</span>
            </div>
            <div class="channels-scroll">
                <div class="category-header">"▾ KÊNH CHAT"</div>
                {move || current_server().map(|s| {
                    s.channels.into_iter().filter(|c| c.kind == ChannelKind::Text).map(|ch| {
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
                    }).collect_view()
                })}

                <div class="category-header">"▾ KÊNH THOẠI"</div>
                {move || current_server().map(|s| {
                    s.channels.into_iter().filter(|c| c.kind == ChannelKind::Voice).map(|ch| {
                        let cname = ch.name.clone();
                        let cname_click = cname.clone();
                        view! {
                            <div class="channel-item" on:click=move |_| set_voice_channel.set(Some(cname_click.clone()))>
                                <span class="channel-icon">"🔊"</span>
                                <span>{cname}</span>
                            </div>
                        }
                    }).collect_view()
                })}
            </div>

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
                <div class="user-info">
                    <div class="avatar-wrap">
                        <div class="avatar-circle" style=move || format!("background:{}", user.get().map(|u| u.color).unwrap_or_else(|| "#5865f2".into()))>
                            {move || user.get().and_then(|u| u.username.chars().next()).unwrap_or('U').to_string()}
                        </div>
                        <div class="status-dot status-online"></div>
                    </div>
                    <div class="user-names">
                        <div class="user-name">{move || user.get().map(|u| u.username).unwrap_or_else(|| "User".into())}</div>
                        <div class="user-tag">"Đã xác thực"</div>
                    </div>
                </div>
                <div class="user-controls">
                    <button class="icon-btn" class:muted=muted on:click=move |_| set_muted.update(|m| *m = !*m)>"🎙️"</button>
                    <button class="icon-btn" class:muted=deafened on:click=move |_| set_deafened.update(|d| *d = !*d)>"🎧"</button>
                    <button class="icon-btn" title="Đăng xuất" on:click=move |_| on_logout.call(())>"🚪"</button>
                </div>
            </div>
        </aside>
    }
}

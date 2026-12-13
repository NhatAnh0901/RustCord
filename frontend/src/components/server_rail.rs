use leptos::*;
use crate::state::{ChannelDto, ServerDto, ViewMode};

#[component]
pub fn ServerRail(
    servers: ReadSignal<Vec<ServerDto>>,
    channels: ReadSignal<Vec<ChannelDto>>,
    view_mode: ReadSignal<ViewMode>,
    set_view_mode: WriteSignal<ViewMode>,
    set_active_channel: WriteSignal<String>,
    set_show_server_modal: WriteSignal<bool>,
) -> impl IntoView {
    view! {
        <nav class="server-rail">
            <div class="rail-item" class:active=move || matches!(view_mode.get(), ViewMode::HomeFriends | ViewMode::Dm(_))>
                <div class="rail-pill"></div>
                <button
                    class="server-icon"
                    title="Bạn bè & Tin nhắn trực tiếp (DM)"
                    on:click=move |_| set_view_mode.set(ViewMode::HomeFriends)
                >"💬"</button>
            </div>
            <div class="rail-divider"></div>
            {move || servers.get().into_iter().map(|srv| {
                let sid = srv.id.clone();
                let sid_cmp = sid.clone();
                let sid_click = sid.clone();
                let first_ch = channels.get().into_iter()
                    .find(|c| c.server_id == sid && c.kind == "text")
                    .map(|c| c.id)
                    .unwrap_or_default();
                view! {
                    <div class="rail-item" class:active=move || matches!(view_mode.get(), ViewMode::Server(ref s) if s == &sid_cmp)>
                        <div class="rail-pill"></div>
                        <button
                            class="server-icon"
                            title=srv.name
                            on:click=move |_| {
                                set_view_mode.set(ViewMode::Server(sid_click.clone()));
                                set_active_channel.set(first_ch.clone());
                            }
                        >
                            {srv.abbr}
                        </button>
                    </div>
                }
            }).collect_view()}
            <div class="rail-item">
                <button
                    class="server-icon action-btn"
                    title="Tạo hoặc tham gia máy chủ"
                    on:click=move |_| set_show_server_modal.set(true)
                >"+"</button>
            </div>
        </nav>
    }
}

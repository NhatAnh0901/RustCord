use leptos::*;
use crate::state::Server;

#[component]
pub fn ServerRail(
    servers: ReadSignal<Vec<Server>>,
    active_server: ReadSignal<String>,
    set_active_server: WriteSignal<String>,
    set_active_channel: WriteSignal<String>,
) -> impl IntoView {
    view! {
        <nav class="server-rail">
            <div class="rail-item">
                <div class="rail-pill"></div>
                <button class="server-icon" title="Tin nhắn trực tiếp">"💬"</button>
            </div>
            <div class="rail-divider"></div>
            {move || servers.get().into_iter().map(|srv| {
                let id = srv.id.clone();
                let first_ch = srv.channels.first().map(|c| c.id.clone()).unwrap_or_default();
                let is_active = move || active_server.get() == id;
                let id_click = srv.id.clone();
                view! {
                    <div class="rail-item" class:active=is_active>
                        <div class="rail-pill"></div>
                        <button
                            class="server-icon"
                            title=srv.name
                            on:click=move |_| {
                                set_active_server.set(id_click.clone());
                                set_active_channel.set(first_ch.clone());
                            }
                        >
                            {srv.abbr}
                        </button>
                    </div>
                }
            }).collect_view()}
        </nav>
    }
}

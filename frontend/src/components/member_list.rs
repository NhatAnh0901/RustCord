use leptos::*;
use crate::state::Member;

#[component]
pub fn MemberList(members: ReadSignal<Vec<Member>>) -> impl IntoView {
    view! {
        <aside class="member-list">
            <div class="member-role-title">"TRỰC TUYẾN"</div>
            {move || members.get().into_iter().filter(|m| m.online).map(|m| {
                let initial = m.name.chars().next().unwrap_or('U').to_string();
                view! {
                    <div class="member-item">
                        <div class="avatar-wrap">
                            <div class="avatar-circle" style=format!("background:{}", m.color)>{initial}</div>
                            <div class="status-dot status-online"></div>
                        </div>
                        <div class="user-names">
                            <div class="user-name" style=format!("color:{}", m.color)>{m.name}</div>
                            <div class="member-sub">{m.activity}</div>
                        </div>
                    </div>
                }
            }).collect_view()}

            <div class="member-role-title">"NGOẠI TUYẾN"</div>
            {move || members.get().into_iter().filter(|m| !m.online).map(|m| {
                let initial = m.name.chars().next().unwrap_or('U').to_string();
                view! {
                    <div class="member-item offline">
                        <div class="avatar-wrap">
                            <div class="avatar-circle" style=format!("background:{}", m.color)>{initial}</div>
                            <div class="status-dot status-offline"></div>
                        </div>
                        <div class="user-names">
                            <div class="user-name">{m.name}</div>
                        </div>
                    </div>
                }
            }).collect_view()}
        </aside>
    }
}

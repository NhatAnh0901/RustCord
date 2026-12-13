use leptos::*;
use crate::state::{ServerMemberDto, ViewMode};

#[component]
pub fn MemberList(
    view_mode: ReadSignal<ViewMode>,
    members: ReadSignal<Vec<ServerMemberDto>>,
) -> impl IntoView {
    view! {
        {move || match view_mode.get() {
            ViewMode::Server(sid) => {
                let list = members.get().into_iter().filter(|m| m.server_id == sid).collect::<Vec<_>>();
                Some(view! {
                    <aside class="member-list">
                        <div class="member-role-title">{format!("THÀNH VIÊN — {}", list.len())}</div>
                        {list.into_iter().map(|m| {
                            let name = if m.display_name.is_empty() { m.username.clone() } else { m.display_name.clone() };
                            let init = name.chars().next().unwrap_or('U').to_string();
                            let sub = if m.custom_status.is_empty() { m.bio.clone() } else { m.custom_status.clone() };
                            view! {
                                <div class="member-item" title=m.bio>
                                    <div class="avatar-wrap">
                                        <div class="avatar-circle" style=format!("background:{}", m.color)>
                                            {if m.avatar_url.is_empty() {
                                                view! { <span>{init}</span> }.into_view()
                                            } else {
                                                view! { <img src=m.avatar_url /> }.into_view()
                                            }}
                                        </div>
                                        <div class=format!("status-dot status-{}", m.status)></div>
                                    </div>
                                    <div class="user-names">
                                        <div class="user-name" style=format!("color:{}", m.color)>
                                            {name}
                                            {if m.role == "owner" { " 👑" } else { "" }}
                                        </div>
                                        <div class="member-sub">{sub}</div>
                                    </div>
                                </div>
                            }
                        }).collect_view()}
                    </aside>
                })
            }
            _ => None,
        }}
    }
}

use crate::components::profile_card::{avatar_frame_class, name_effect_class};
use crate::state::{ServerMemberDto, UserDto, ViewMode};
use leptos::*;

#[component]
pub fn MemberList(
    view_mode: ReadSignal<ViewMode>,
    members: ReadSignal<Vec<ServerMemberDto>>,
    set_inspect_profile: WriteSignal<Option<UserDto>>,
) -> impl IntoView {
    view! {
        {move || match view_mode.get() {
            ViewMode::Server(srv_id) => {
                let list: Vec<ServerMemberDto> = members
                    .get()
                    .into_iter()
                    .filter(|m| m.server_id == srv_id)
                    .collect();

                view! {
                    <aside class="member-list glass-panel">
                        <div class="cat-title">{format!("THÀNH VIÊN — {}", list.len())}</div>
                        {list.into_iter().map(|m| {
                            let dname = if m.display_name.is_empty() { m.username.clone() } else { m.display_name.clone() };
                            let init = dname.chars().next().unwrap_or('?').to_uppercase().to_string();
                            let m_user: UserDto = m.clone().into();
                            view! {
                                <div class="member-row" on:click=move |_| set_inspect_profile.set(Some(m_user.clone()))>
                                    <div class=format!("{} mini", avatar_frame_class(&m.avatar_frame))>
                                        <div class="mini-avt" style=format!("background: {}", m.color)>
                                            {if m.avatar_url.trim().is_empty() {
                                                view! { <span>{init}</span> }.into_view()
                                            } else {
                                                view! { <img src=m.avatar_url.clone() alt="avt" class="avt-img" /> }.into_view()
                                            }}
                                            <span class=format!("status-dot status-{}", m.status)></span>
                                        </div>
                                    </div>
                                    <div class="member-meta">
                                        <div class="member-name-line">
                                            <span class=format!("{} mini-name", name_effect_class(&m.name_effect))>{dname}</span>
                                            {if m.role == "owner" {
                                                Some(view! { <span class="owner-crown" title="Chủ máy chủ">"👑"</span> })
                                            } else { None }}
                                        </div>
                                        {if !m.custom_status.is_empty() {
                                            Some(view! { <div class="member-sub">{m.custom_status}</div> })
                                        } else { None }}
                                    </div>
                                </div>
                            }
                        }).collect_view()}
                    </aside>
                }.into_view()
            }
            _ => view! { <div></div> }.into_view()
        }}
    }
}

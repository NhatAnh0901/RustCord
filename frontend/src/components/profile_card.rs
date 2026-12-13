use crate::state::{UserDto, ViewMode};
use gloo_net::http::Request;
use leptos::*;

pub fn badge_meta(id: &str) -> (&'static str, &'static str) {
    match id.trim() {
        "rustacean" => ("🦀", "Rustacean"),
        "nitro" => ("💎", "Nitro Glass"),
        "early" => ("⚡", "Early Supporter"),
        "dev" => ("🛠️", "Active Developer"),
        "bughunter" => ("🐛", "Bug Hunter"),
        "verified" => ("✅", "Verified"),
        _ => ("✨", "Member"),
    }
}

pub fn avatar_frame_class(frame: &str) -> String {
    match frame {
        "nitro-glow" => "avt-frame frame-nitro-glow".to_string(),
        "cyberpunk" => "avt-frame frame-cyberpunk".to_string(),
        "sakura" => "avt-frame frame-sakura".to_string(),
        "galaxy" => "avt-frame frame-galaxy".to_string(),
        "gold-crown" => "avt-frame frame-gold-crown".to_string(),
        "liquid-prism" => "avt-frame frame-liquid-prism".to_string(),
        "emerald-pulse" => "avt-frame frame-emerald-pulse".to_string(),
        _ => "avt-frame frame-none".to_string(),
    }
}

pub fn name_effect_class(effect: &str) -> String {
    match effect {
        "aurora-glow" => "nameplate name-aurora-glow".to_string(),
        "cyber-neon" => "nameplate name-cyber-neon".to_string(),
        "sunset-fire" => "nameplate name-sunset-fire".to_string(),
        "gold-foil" => "nameplate name-gold-foil".to_string(),
        "liquid-glass" => "nameplate name-liquid-glass".to_string(),
        "sakura-bloom" => "nameplate name-sakura-bloom".to_string(),
        _ => "nameplate name-none".to_string(),
    }
}

pub fn profile_effect_class(effect: &str) -> String {
    match effect {
        "aurora-curtain" => "profile-fx fx-aurora-curtain".to_string(),
        "starlight-rain" => "profile-fx fx-starlight-rain".to_string(),
        "cyber-grid" => "profile-fx fx-cyber-grid".to_string(),
        "sakura-petals" => "profile-fx fx-sakura-petals".to_string(),
        "liquid-bubbles" => "profile-fx fx-liquid-bubbles".to_string(),
        _ => "profile-fx fx-none".to_string(),
    }
}

pub fn profile_theme_class(theme: &str) -> String {
    match theme {
        "midnight-violet" => "profile-showcase theme-midnight-violet".to_string(),
        "abyss-cyan" => "profile-showcase theme-abyss-cyan".to_string(),
        "rose-quartz" => "profile-showcase theme-rose-quartz".to_string(),
        "emerald-glass" => "profile-showcase theme-emerald-glass".to_string(),
        _ => "profile-showcase theme-liquid-dark".to_string(),
    }
}

#[component]
pub fn ProfileCardView(
    profile: Signal<UserDto>,
    #[prop(optional)] is_preview: bool,
) -> impl IntoView {
    view! {
        {move || {
            let p = profile.get();
            let dname = if p.display_name.is_empty() { p.username.clone() } else { p.display_name.clone() };
            let init = dname.chars().next().unwrap_or('?').to_uppercase().to_string();
            let banner_style = if !p.banner_url.trim().is_empty() {
                format!("background-image: url('{}'); background-size: cover; background-position: center;", p.banner_url.trim())
            } else {
                format!("background: {};", if p.banner_color.is_empty() { "linear-gradient(135deg, #5865f2, #ec4899)" } else { &p.banner_color })
            };
            let badge_list: Vec<String> = p.badges
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            view! {
                <div class=move || format!("{} {}", profile_theme_class(&p.profile_theme), if is_preview { "is-preview" } else { "profile-popout-enter" })>
                    <div class=profile_effect_class(&p.profile_effect)></div>

                    <div class="profile-banner" style=banner_style>
                        <div class="profile-banner-shine"></div>
                    </div>

                    <div class="profile-avatar-row">
                        <div class=avatar_frame_class(&p.avatar_frame)>
                            <div class="profile-avt-circle" style=format!("background: {}", p.color)>
                                {if p.avatar_url.trim().is_empty() {
                                    view! { <span>{init}</span> }.into_view()
                                } else {
                                    view! { <img src=p.avatar_url.clone() alt="avt" class="avt-img" /> }.into_view()
                                }}
                            </div>
                            <span class=format!("status-dot large status-{}", p.status)></span>
                        </div>

                        {if !badge_list.is_empty() {
                            Some(view! {
                                <div class="profile-badges-pill">
                                    {badge_list.into_iter().map(|b| {
                                        let (icon, label) = badge_meta(&b);
                                        view! { <span class="p-badge" title=label>{icon}</span> }
                                    }).collect_view()}
                                </div>
                            })
                        } else { None }}
                    </div>

                    <div class="profile-body-glass">
                        <div class="profile-name-block">
                            <span class=name_effect_class(&p.name_effect)>{dname}</span>
                            <div class="profile-handle-row">
                                <span class="profile-username">{format!("@{}", p.username)}</span>
                                {if !p.pronouns.trim().is_empty() {
                                    Some(view! { <span class="profile-pronouns">{p.pronouns.clone()}</span> })
                                } else { None }}
                            </div>
                        </div>

                        {if !p.custom_status.trim().is_empty() {
                            Some(view! {
                                <div class="profile-custom-status">
                                    <span class="status-spark">"✨"</span>
                                    <span>{p.custom_status.clone()}</span>
                                </div>
                            })
                        } else { None }}

                        <div class="profile-divider"></div>

                        <div class="profile-section">
                            <div class="profile-sec-label">"GIỚI THIỆU"</div>
                            <div class="profile-bio-text">
                                {if p.bio.trim().is_empty() {
                                    "Chưa có tiểu sử.".to_string()
                                } else {
                                    p.bio.clone()
                                }}
                            </div>
                        </div>
                    </div>
                </div>
            }
        }}
    }
}

#[component]
pub fn ProfileCardModal(
    token: ReadSignal<Option<String>>,
    current_user: ReadSignal<Option<UserDto>>,
    target: ReadSignal<Option<UserDto>>,
    set_target: WriteSignal<Option<UserDto>>,
    set_view_mode: WriteSignal<ViewMode>,
    set_show_profile_editor: WriteSignal<bool>,
    on_refresh: Callback<()>,
) -> impl IntoView {
    let (action_msg, set_action_msg) = create_signal(String::new());

    let profile_sig = Signal::derive(move || {
        target.get().unwrap_or_else(|| UserDto {
            id: 0,
            username: "user".into(),
            display_name: "User".into(),
            bio: "".into(),
            custom_status: "".into(),
            status: "online".into(),
            color: "#5865f2".into(),
            avatar_url: "".into(),
            banner_color: "linear-gradient(135deg, #5865f2, #ec4899)".into(),
            banner_url: "".into(),
            avatar_frame: "none".into(),
            name_effect: "none".into(),
            profile_effect: "none".into(),
            profile_theme: "liquid-dark".into(),
            badges: "".into(),
            pronouns: "".into(),
        })
    });

    view! {
        {move || target.get().map(|t| {
            let is_me = current_user.get().map(|u| u.id == t.id).unwrap_or(false);
            let tid = t.id;
            let tname = t.username.clone();

            view! {
                <div class="modal-backdrop" on:click=move |_| set_target.set(None)>
                    <div class="profile-popout-wrapper" on:click=move |e| e.stop_propagation()>
                        <button class="profile-close-x" on:click=move |_| set_target.set(None)>"✕"</button>
                        <ProfileCardView profile=profile_sig />

                        <div class="profile-popout-actions">
                            {if is_me {
                                view! {
                                    <button class="btn-primary" on:click=move |_| {
                                        set_target.set(None);
                                        set_show_profile_editor.set(true);
                                    }>"✨ Tùy chỉnh Hồ sơ Nâng cao"</button>
                                }.into_view()
                            } else {
                                let tname_clone = tname.clone();
                                view! {
                                    <div class="action-row">
                                        <button class="btn-primary" on:click=move |_| {
                                            set_view_mode.set(ViewMode::Dm(tid));
                                            set_target.set(None);
                                        }>"💬 Nhắn DM"</button>
                                        <button class="btn-ghost" on:click=move |_| {
                                            let Some(tok) = token.get() else { return; };
                                            let uname = tname_clone.clone();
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
                                                        set_action_msg.set("Đã gửi lời mời kết bạn!".into());
                                                        on_refresh.call(());
                                                    } else {
                                                        let err = resp.text().await.unwrap_or_default();
                                                        set_action_msg.set(err);
                                                    }
                                                }
                                            });
                                        }>"👋 Kết bạn"</button>
                                    </div>
                                }.into_view()
                            }}
                            {move || {
                                let m = action_msg.get();
                                if m.is_empty() { None } else { Some(view! { <div class="profile-action-feedback">{m}</div> }) }
                            }}
                        </div>
                    </div>
                </div>
            }
        })}
    }
}

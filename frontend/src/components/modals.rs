use crate::components::profile_card::ProfileCardView;
use crate::state::{UserDto, ViewMode};
use gloo_net::http::Request;
use leptos::*;

#[component]
pub fn ServerModal(
    token: ReadSignal<Option<String>>,
    set_show: WriteSignal<bool>,
    set_view_mode: WriteSignal<ViewMode>,
    on_refresh: Callback<()>,
) -> impl IntoView {
    let (tab, set_tab) = create_signal("create");
    let (name, set_name) = create_signal(String::new());
    let (abbr, set_abbr) = create_signal(String::new());
    let (invite_code, set_invite_code) = create_signal(String::new());
    let (err, set_err) = create_signal(String::new());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let Some(tok) = token.get() else { return; };
        if tab.get() == "create" {
            let n = name.get();
            let a = abbr.get();
            spawn_local(async move {
                let body = serde_json::json!({ "name": n, "abbr": a });
                if let Ok(resp) = Request::post("/api/servers")
                    .header("Authorization", &format!("Bearer {}", tok))
                    .header("Content-Type", "application/json")
                    .body(body.to_string())
                    .unwrap()
                    .send()
                    .await
                {
                    if resp.ok() {
                        if let Ok(srv) = resp.json::<serde_json::Value>().await {
                            if let Some(id) = srv.get("id").and_then(|v| v.as_str()) {
                                set_view_mode.set(ViewMode::Server(id.to_string()));
                            }
                        }
                        on_refresh.call(());
                        set_show.set(false);
                    } else {
                        set_err.set("Không thể tạo máy chủ".into());
                    }
                }
            });
        } else {
            let code = invite_code.get();
            spawn_local(async move {
                let body = serde_json::json!({ "invite_code": code });
                if let Ok(resp) = Request::post("/api/servers/join")
                    .header("Authorization", &format!("Bearer {}", tok))
                    .header("Content-Type", "application/json")
                    .body(body.to_string())
                    .unwrap()
                    .send()
                    .await
                {
                    if resp.ok() {
                        if let Ok(srv) = resp.json::<serde_json::Value>().await {
                            if let Some(id) = srv.get("id").and_then(|v| v.as_str()) {
                                set_view_mode.set(ViewMode::Server(id.to_string()));
                            }
                        }
                        on_refresh.call(());
                        set_show.set(false);
                    } else {
                        set_err.set(resp.text().await.unwrap_or_else(|_| "Mã mời không hợp lệ".into()));
                    }
                }
            });
        }
    };

    view! {
        <div class="modal-backdrop" on:click=move |_| set_show.set(false)>
            <div class="modal-glass" on:click=move |e| e.stop_propagation()>
                <h3>"Máy Chủ Discord (Rust)"</h3>
                <div class="modal-tabs">
                    <button class=move || if tab.get() == "create" { "active" } else { "" } on:click=move |_| set_tab.set("create")>"Tạo mới"</button>
                    <button class=move || if tab.get() == "join" { "active" } else { "" } on:click=move |_| set_tab.set("join")>"Tham gia bằng mã"</button>
                </div>
                <form on:submit=on_submit class="modal-form">
                    {move || if tab.get() == "create" {
                        view! {
                            <label>"Tên máy chủ"</label>
                            <input type="text" placeholder="VD: Rustaceans VN" prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) required=true />
                            <label>"Ký hiệu viết tắt (tối đa 4 ký tự)"</label>
                            <input type="text" placeholder="RVN" prop:value=abbr on:input=move |e| set_abbr.set(event_target_value(&e)) />
                        }.into_view()
                    } else {
                        view! {
                            <label>"Mã mời máy chủ"</label>
                            <input type="text" placeholder="VD: A1B2C3" prop:value=invite_code on:input=move |e| set_invite_code.set(event_target_value(&e)) required=true />
                        }.into_view()
                    }}
                    {move || if !err.get().is_empty() { Some(view! { <div class="auth-error">{err}</div> }) } else { None }}
                    <div class="modal-actions">
                        <button type="button" class="btn-ghost" on:click=move |_| set_show.set(false)>"Hủy"</button>
                        <button type="submit" class="btn-primary">{move || if tab.get() == "create" { "Tạo máy chủ" } else { "Tham gia" }}</button>
                    </div>
                </form>
            </div>
        </div>
    }
}

#[component]
pub fn ChannelModal(
    token: ReadSignal<Option<String>>,
    view_mode: ReadSignal<ViewMode>,
    set_show: WriteSignal<bool>,
    on_refresh: Callback<()>,
) -> impl IntoView {
    let (name, set_name) = create_signal(String::new());
    let (topic, set_topic) = create_signal(String::new());
    let (kind, set_kind) = create_signal("text".to_string());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let Some(tok) = token.get() else { return; };
        let ViewMode::Server(srv_id) = view_mode.get() else { return; };
        let n = name.get();
        let t = topic.get();
        let k = kind.get();

        spawn_local(async move {
            let body = serde_json::json!({ "name": n, "topic": t, "kind": k });
            let _ = Request::post(&format!("/api/servers/{}/channels", srv_id))
                .header("Authorization", &format!("Bearer {}", tok))
                .header("Content-Type", "application/json")
                .body(body.to_string())
                .unwrap()
                .send()
                .await;
            on_refresh.call(());
            set_show.set(false);
        });
    };

    view! {
        <div class="modal-backdrop" on:click=move |_| set_show.set(false)>
            <div class="modal-glass" on:click=move |e| e.stop_propagation()>
                <h3>"Tạo Kênh Mới"</h3>
                <form on:submit=on_submit class="modal-form">
                    <label>"Loại kênh"</label>
                    <select prop:value=kind on:change=move |e| set_kind.set(event_target_value(&e))>
                        <option value="text">"# Kênh Chat (Text)"</option>
                        <option value="voice">"🔊 Kênh Thoại (Voice)"</option>
                    </select>
                    <label>"Tên kênh"</label>
                    <input type="text" placeholder="vd: code-rust" prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) required=true />
                    <label>"Mô tả (Topic)"</label>
                    <input type="text" placeholder="Thảo luận..." prop:value=topic on:input=move |e| set_topic.set(event_target_value(&e)) />
                    <div class="modal-actions">
                        <button type="button" class="btn-ghost" on:click=move |_| set_show.set(false)>"Hủy"</button>
                        <button type="submit" class="btn-primary">"Tạo kênh"</button>
                    </div>
                </form>
            </div>
        </div>
    }
}

#[component]
pub fn ProfileModal(
    token: ReadSignal<Option<String>>,
    user: ReadSignal<Option<UserDto>>,
    set_user: WriteSignal<Option<UserDto>>,
    set_show: WriteSignal<bool>,
    on_refresh: Callback<()>,
) -> impl IntoView {
    let cur = user.get_untracked().unwrap_or(UserDto {
        id: 0,
        username: String::new(),
        display_name: String::new(),
        bio: String::new(),
        custom_status: String::new(),
        status: "online".into(),
        color: "#5865f2".into(),
        avatar_url: String::new(),
        banner_color: "linear-gradient(135deg, #5865f2, #ec4899)".into(),
        banner_url: String::new(),
        avatar_frame: "none".into(),
        name_effect: "none".into(),
        profile_effect: "none".into(),
        profile_theme: "liquid-dark".into(),
        badges: "rustacean".into(),
        pronouns: String::new(),
    });

    let (editor_tab, set_editor_tab) = create_signal("info");
    let (display_name, set_display_name) = create_signal(cur.display_name.clone());
    let (pronouns, set_pronouns) = create_signal(cur.pronouns.clone());
    let (bio, set_bio) = create_signal(cur.bio.clone());
    let (custom_status, set_custom_status) = create_signal(cur.custom_status.clone());
    let (status, set_status) = create_signal(cur.status.clone());
    let (color, set_color) = create_signal(cur.color.clone());
    let (avatar_url, set_avatar_url) = create_signal(cur.avatar_url.clone());
    let (banner_color, set_banner_color) = create_signal(cur.banner_color.clone());
    let (banner_url, set_banner_url) = create_signal(cur.banner_url.clone());
    let (avatar_frame, set_avatar_frame) = create_signal(cur.avatar_frame.clone());
    let (name_effect, set_name_effect) = create_signal(cur.name_effect.clone());
    let (profile_effect, set_profile_effect) = create_signal(cur.profile_effect.clone());
    let (profile_theme, set_profile_theme) = create_signal(cur.profile_theme.clone());
    let (badges, set_badges) = create_signal(cur.badges.clone());

    let uid = cur.id;
    let uname = cur.username.clone();
    let preview_profile = Signal::derive(move || UserDto {
        id: uid,
        username: uname.clone(),
        display_name: display_name.get(),
        bio: bio.get(),
        custom_status: custom_status.get(),
        status: status.get(),
        color: color.get(),
        avatar_url: avatar_url.get(),
        banner_color: banner_color.get(),
        banner_url: banner_url.get(),
        avatar_frame: avatar_frame.get(),
        name_effect: name_effect.get(),
        profile_effect: profile_effect.get(),
        profile_theme: profile_theme.get(),
        badges: badges.get(),
        pronouns: pronouns.get(),
    });

    let toggle_badge = move |b: &'static str| {
        let cur_b = badges.get();
        let mut list: Vec<String> = cur_b
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if let Some(pos) = list.iter().position(|x| x == b) {
            list.remove(pos);
        } else {
            list.push(b.to_string());
        }
        set_badges.set(list.join(","));
    };

    let on_save = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let Some(tok) = token.get() else { return; };
        let body = serde_json::json!({
            "display_name": display_name.get(),
            "bio": bio.get(),
            "custom_status": custom_status.get(),
            "status": status.get(),
            "color": color.get(),
            "avatar_url": avatar_url.get(),
            "banner_color": banner_color.get(),
            "banner_url": banner_url.get(),
            "avatar_frame": avatar_frame.get(),
            "name_effect": name_effect.get(),
            "profile_effect": profile_effect.get(),
            "profile_theme": profile_theme.get(),
            "badges": badges.get(),
            "pronouns": pronouns.get(),
        });

        spawn_local(async move {
            if let Ok(resp) = Request::patch("/api/profile")
                .header("Authorization", &format!("Bearer {}", tok))
                .header("Content-Type", "application/json")
                .body(body.to_string())
                .unwrap()
                .send()
                .await
            {
                if resp.ok() {
                    if let Ok(u) = resp.json::<UserDto>().await {
                        set_user.set(Some(u));
                    }
                    on_refresh.call(());
                    set_show.set(false);
                }
            }
        });
    };

    let banner_presets = [
        ("Indigo Pink", "linear-gradient(135deg, #5865f2, #ec4899)"),
        ("Cyber Cyan", "linear-gradient(135deg, #06b6d4, #3b82f6)"),
        ("Aurora", "linear-gradient(135deg, #10b981, #6366f1)"),
        ("Sunset", "linear-gradient(135deg, #f97316, #db2777)"),
        ("Midnight", "linear-gradient(135deg, #1e1b4b, #4c1d95)"),
    ];

    let avt_frames = [
        ("none", "Mặc định"),
        ("nitro-glow", "💎 Nitro Glow"),
        ("cyberpunk", "⚡ Cyberpunk"),
        ("sakura", "🌸 Sakura"),
        ("galaxy", "🌌 Galaxy"),
        ("gold-crown", "👑 Gold Crown"),
        ("liquid-prism", "🫧 Liquid Prism"),
        ("emerald-pulse", "🟢 Emerald"),
    ];

    let name_effects = [
        ("none", "Mặc định"),
        ("aurora-glow", "🌈 Aurora"),
        ("cyber-neon", "⚡ Cyber Neon"),
        ("sunset-fire", "🔥 Sunset"),
        ("gold-foil", "👑 Gold Foil"),
        ("liquid-glass", "🫧 Liquid Glass"),
        ("sakura-bloom", "🌸 Sakura"),
    ];

    let profile_effects = [
        ("none", "Không có"),
        ("aurora-curtain", "🌌 Cực quang"),
        ("starlight-rain", "✨ Mưa sao băng"),
        ("cyber-grid", "🕸️ Cyber Grid"),
        ("sakura-petals", "🌸 Hoa anh đào"),
        ("liquid-bubbles", "🫧 Bong bóng kính"),
    ];

    let profile_themes = [
        ("liquid-dark", "Liquid Dark"),
        ("midnight-violet", "Tím Huyền Bí"),
        ("abyss-cyan", "Xanh Đại Dương"),
        ("rose-quartz", "Hồng Thạch Anh"),
        ("emerald-glass", "Lục Bảo"),
    ];

    let badge_options = [
        ("rustacean", "🦀 Rustacean"),
        ("nitro", "💎 Nitro Glass"),
        ("early", "⚡ Early"),
        ("dev", "🛠️ Developer"),
        ("bughunter", "🐛 Bug Hunter"),
        ("verified", "✅ Verified"),
    ];

    view! {
        <div class="modal-backdrop" on:click=move |_| set_show.set(false)>
            <div class="modal-glass modal-wide" on:click=move |e| e.stop_propagation()>
                <div class="modal-wide-header">
                    <h3>"✨ Studio Hồ Sơ Nâng Cao (Advanced Profile)"</h3>
                    <button type="button" class="btn-ghost" on:click=move |_| set_show.set(false)>"✕"</button>
                </div>

                <div class="profile-studio-grid">
                    <div class="studio-preview-col">
                        <div class="preview-label">"XEM TRƯỚC KHUNG PROFILE"</div>
                        <ProfileCardView profile=preview_profile is_preview=true />
                    </div>

                    <form on:submit=on_save class="studio-form-col">
                        <div class="modal-tabs">
                            <button type="button" class=move || if editor_tab.get() == "info" { "active" } else { "" } on:click=move |_| set_editor_tab.set("info")>"Thông tin"</button>
                            <button type="button" class=move || if editor_tab.get() == "frames" { "active" } else { "" } on:click=move |_| set_editor_tab.set("frames")>"Viền AVT & Tên"</button>
                            <button type="button" class=move || if editor_tab.get() == "effects" { "active" } else { "" } on:click=move |_| set_editor_tab.set("effects")>"Màn & Khung Profile"</button>
                        </div>

                        <div class="studio-scroll">
                            {move || match editor_tab.get() {
                                "info" => view! {
                                    <div class="modal-form">
                                        <label>"Tên hiển thị"</label>
                                        <input type="text" prop:value=display_name on:input=move |e| set_display_name.set(event_target_value(&e)) />
                                        <label>"Đại từ / Danh hiệu nhỏ (Pronouns)"</label>
                                        <input type="text" placeholder="vd: Rust Dev • he/him" prop:value=pronouns on:input=move |e| set_pronouns.set(event_target_value(&e)) />
                                        <label>"Trạng thái tùy chỉnh (Custom Status)"</label>
                                        <input type="text" placeholder="Đang code Rust..." prop:value=custom_status on:input=move |e| set_custom_status.set(event_target_value(&e)) />
                                        <label>"Trạng thái hoạt động"</label>
                                        <select prop:value=status on:change=move |e| set_status.set(event_target_value(&e))>
                                            <option value="online">"🟢 Trực tuyến (Online)"</option>
                                            <option value="idle">"🌙 Chờ (Idle)"</option>
                                            <option value="dnd">"⛔ Đừng làm phiền (DND)"</option>
                                        </select>
                                        <label>"Giới thiệu (Bio)"</label>
                                        <textarea rows="3" prop:value=bio on:input=move |e| set_bio.set(event_target_value(&e)) />
                                        <label>"Màu nền Avatar"</label>
                                        <input type="color" prop:value=color on:input=move |e| set_color.set(event_target_value(&e)) />
                                        <label>"Link ảnh Avatar (URL)"</label>
                                        <input type="text" placeholder="https://..." prop:value=avatar_url on:input=move |e| set_avatar_url.set(event_target_value(&e)) />
                                    </div>
                                }.into_view(),
                                "frames" => view! {
                                    <div class="modal-form">
                                        <label>"Viền Avatar (Avatar Decoration)"</label>
                                        <div class="preset-grid">
                                            {avt_frames.into_iter().map(|(val, lbl)| {
                                                let v = val.to_string();
                                                view! {
                                                    <button type="button"
                                                        class=move || if avatar_frame.get() == v { "preset-chip active" } else { "preset-chip" }
                                                        on:click=move |_| set_avatar_frame.set(val.to_string())>
                                                        {lbl}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>

                                        <label>"Viền & Hiệu ứng Tên Hồ Sơ (Nameplate)"</label>
                                        <div class="preset-grid">
                                            {name_effects.into_iter().map(|(val, lbl)| {
                                                let v = val.to_string();
                                                view! {
                                                    <button type="button"
                                                        class=move || if name_effect.get() == v { "preset-chip active" } else { "preset-chip" }
                                                        on:click=move |_| set_name_effect.set(val.to_string())>
                                                        {lbl}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>

                                        <label>"Huy hiệu hồ sơ (Badges)"</label>
                                        <div class="preset-grid">
                                            {badge_options.into_iter().map(|(val, lbl)| {
                                                view! {
                                                    <button type="button"
                                                        class=move || if badges.get().split(',').any(|x| x.trim() == val) { "preset-chip active" } else { "preset-chip" }
                                                        on:click=move |_| toggle_badge(val)>
                                                        {lbl}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }.into_view(),
                                _ => view! {
                                    <div class="modal-form">
                                        <label>"Màn xuất hiện Khung Profile (Profile Effect)"</label>
                                        <div class="preset-grid">
                                            {profile_effects.into_iter().map(|(val, lbl)| {
                                                let v = val.to_string();
                                                view! {
                                                    <button type="button"
                                                        class=move || if profile_effect.get() == v { "preset-chip active" } else { "preset-chip" }
                                                        on:click=move |_| set_profile_effect.set(val.to_string())>
                                                        {lbl}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>

                                        <label>"Chủ đề Khung Profile (Theme)"</label>
                                        <div class="preset-grid">
                                            {profile_themes.into_iter().map(|(val, lbl)| {
                                                let v = val.to_string();
                                                view! {
                                                    <button type="button"
                                                        class=move || if profile_theme.get() == v { "preset-chip active" } else { "preset-chip" }
                                                        on:click=move |_| set_profile_theme.set(val.to_string())>
                                                        {lbl}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>

                                        <label>"Màu Banner Hồ Sơ"</label>
                                        <div class="preset-grid">
                                            {banner_presets.into_iter().map(|(lbl, grad)| {
                                                let g = grad.to_string();
                                                view! {
                                                    <button type="button"
                                                        class=move || if banner_color.get() == g { "preset-chip active" } else { "preset-chip" }
                                                        on:click=move |_| set_banner_color.set(grad.to_string())>
                                                        <span class="swatch-dot" style=format!("background: {}", grad)></span>
                                                        {lbl}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>

                                        <label>"Link ảnh Banner (URL - tùy chọn)"</label>
                                        <input type="text" placeholder="https://..." prop:value=banner_url on:input=move |e| set_banner_url.set(event_target_value(&e)) />
                                    </div>
                                }.into_view(),
                            }}
                        </div>

                        <div class="modal-actions">
                            <button type="button" class="btn-ghost" on:click=move |_| set_show.set(false)>"Hủy"</button>
                            <button type="submit" class="btn-primary">"💾 Lưu Hồ Sơ"</button>
                        </div>
                    </form>
                </div>
            </div>
        </div>
    }
}

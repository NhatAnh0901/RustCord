use gloo_net::http::Request;
use leptos::*;
use crate::state::{UserDto, ViewMode};

#[component]
pub fn ServerModal(
    token: ReadSignal<Option<String>>,
    set_show: WriteSignal<bool>,
    set_view_mode: WriteSignal<ViewMode>,
    on_refresh: Callback<()>,
) -> impl IntoView {
    let (tab, set_tab) = create_signal("create");
    let (name, set_name) = create_signal(String::new());
    let (abbr, set_abbr) = create_signal("🚀".to_string());
    let (invite, set_invite) = create_signal(String::new());
    let (err, set_err) = create_signal(None::<String>);

    view! {
        <div class="modal-backdrop">
            <div class="modal-card">
                <h2>{move || if tab.get() == "create" { "Tạo máy chủ mới" } else { "Tham gia máy chủ" }}</h2>
                <div style="display:flex;gap:8px;margin-bottom:14px;">
                    <button class="tab-pill" class:active=move || tab.get() == "create" on:click=move |_| set_tab.set("create")>"Tạo mới"</button>
                    <button class="tab-pill" class:active=move || tab.get() == "join" on:click=move |_| set_tab.set("join")>"Nhập mã mời"</button>
                </div>
                {move || err.get().map(|e| view! { <div class="auth-error">{e}</div> })}

                {move || if tab.get() == "create" {
                    view! {
                        <form on:submit=move |ev: ev::SubmitEvent| {
                            ev.prevent_default();
                            let Some(tok) = token.get() else { return; };
                            let n = name.get();
                            let a = abbr.get();
                            spawn_local(async move {
                                match Request::post("/api/servers")
                                    .header("Authorization", &format!("Bearer {}", tok))
                                    .json(&serde_json::json!({ "name": n, "abbr": a })).unwrap().send().await
                                {
                                    Ok(r) if r.ok() => {
                                        set_show.set(false);
                                        on_refresh.call(());
                                    }
                                    _ => set_err.set(Some("Không thể tạo máy chủ".into())),
                                }
                            });
                        }>
                            <div class="auth-field">
                                <label>"Tên máy chủ"</label>
                                <input prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) placeholder="Ví dụ: Cộng đồng Rust" required />
                            </div>
                            <div class="auth-field">
                                <label>"Biểu tượng (1-2 ký tự hoặc Emoji)"</label>
                                <input prop:value=abbr on:input=move |e| set_abbr.set(event_target_value(&e)) />
                            </div>
                            <div style="display:flex;justify-content:flex-end;gap:8px;">
                                <button type="button" class="btn-secondary" on:click=move |_| set_show.set(false)>"Đóng"</button>
                                <button type="submit" class="btn-primary">"Tạo máy chủ"</button>
                            </div>
                        </form>
                    }.into_view()
                } else {
                    view! {
                        <form on:submit=move |ev: ev::SubmitEvent| {
                            ev.prevent_default();
                            let Some(tok) = token.get() else { return; };
                            let code = invite.get();
                            spawn_local(async move {
                                match Request::post("/api/servers/join")
                                    .header("Authorization", &format!("Bearer {}", tok))
                                    .json(&serde_json::json!({ "invite_code": code })).unwrap().send().await
                                {
                                    Ok(r) if r.ok() => {
                                        set_show.set(false);
                                        on_refresh.call(());
                                    }
                                    _ => set_err.set(Some("Mã mời không hợp lệ".into())),
                                }
                            });
                        }>
                            <div class="auth-field">
                                <label>"Mã mời (VD: RC-A1B2C3)"</label>
                                <input prop:value=invite on:input=move |e| set_invite.set(event_target_value(&e)) required />
                            </div>
                            <div style="display:flex;justify-content:flex-end;gap:8px;">
                                <button type="button" class="btn-secondary" on:click=move |_| set_show.set(false)>"Đóng"</button>
                                <button type="submit" class="btn-primary">"Tham gia"</button>
                            </div>
                        </form>
                    }.into_view()
                }}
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

    view! {
        <div class="modal-backdrop">
            <form class="modal-card" on:submit=move |ev: ev::SubmitEvent| {
                ev.prevent_default();
                let Some(tok) = token.get() else { return; };
                let ViewMode::Server(sid) = view_mode.get() else { return; };
                let n = name.get();
                let t = topic.get();
                let k = kind.get();
                spawn_local(async move {
                    let _ = Request::post(&format!("/api/servers/{}/channels", sid))
                        .header("Authorization", &format!("Bearer {}", tok))
                        .json(&serde_json::json!({ "name": n, "topic": t, "kind": k })).unwrap().send().await;
                    set_show.set(false);
                    on_refresh.call(());
                });
            }>
                <h2>"Tạo kênh mới"</h2>
                <div class="auth-field">
                    <label>"Loại kênh"</label>
                    <select prop:value=kind on:change=move |e| set_kind.set(event_target_value(&e))>
                        <option value="text">"# Kênh chat"</option>
                        <option value="voice">"🔊 Kênh thoại"</option>
                    </select>
                </div>
                <div class="auth-field">
                    <label>"Tên kênh"</label>
                    <input prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) required />
                </div>
                <div class="auth-field">
                    <label>"Chủ đề"</label>
                    <input prop:value=topic on:input=move |e| set_topic.set(event_target_value(&e)) />
                </div>
                <div style="display:flex;justify-content:flex-end;gap:8px;">
                    <button type="button" class="btn-secondary" on:click=move |_| set_show.set(false)>"Hủy"</button>
                    <button type="submit" class="btn-primary">"Tạo kênh"</button>
                </div>
            </form>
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
    let init = user.get().unwrap_or(UserDto {
        id: 0, username: "".into(), display_name: "".into(), bio: "".into(),
        custom_status: "".into(), status: "online".into(), color: "#5865f2".into(), avatar_url: "".into(),
    });
    let (display_name, set_display_name) = create_signal(init.display_name);
    let (bio, set_bio) = create_signal(init.bio);
    let (custom_status, set_custom_status) = create_signal(init.custom_status);
    let (status, set_status) = create_signal(init.status);
    let (color, set_color) = create_signal(init.color);
    let (avatar_url, set_avatar_url) = create_signal(init.avatar_url);

    view! {
        <div class="modal-backdrop">
            <form class="modal-card" on:submit=move |ev: ev::SubmitEvent| {
                ev.prevent_default();
                let Some(tok) = token.get() else { return; };
                let body = serde_json::json!({
                    "display_name": display_name.get(),
                    "bio": bio.get(),
                    "custom_status": custom_status.get(),
                    "status": status.get(),
                    "color": color.get(),
                    "avatar_url": avatar_url.get(),
                });
                spawn_local(async move {
                    if let Ok(r) = Request::post("/api/profile")
                        .header("Authorization", &format!("Bearer {}", tok))
                        .json(&body).unwrap().send().await
                    {
                        if let Ok(u) = r.json::<UserDto>().await {
                            set_user.set(Some(u));
                        }
                    }
                    set_show.set(false);
                    on_refresh.call(());
                });
            }>
                <h2>"Hồ sơ cá nhân (Set Profile)"</h2>
                <div class="auth-field">
                    <label>"Tên hiển thị"</label>
                    <input prop:value=display_name on:input=move |e| set_display_name.set(event_target_value(&e)) />
                </div>
                <div class="auth-field">
                    <label>"Trạng thái tùy chỉnh"</label>
                    <input prop:value=custom_status on:input=move |e| set_custom_status.set(event_target_value(&e)) placeholder="VD: Đang code Rust" />
                </div>
                <div class="auth-field">
                    <label>"Trạng thái"</label>
                    <select prop:value=status on:change=move |e| set_status.set(event_target_value(&e))>
                        <option value="online">"🟢 Trực tuyến (Online)"</option>
                        <option value="idle">"🟡 Chờ (Idle)"</option>
                        <option value="dnd">"🔴 Không làm phiền (DND)"</option>
                    </select>
                </div>
                <div class="auth-field">
                    <label>"Màu đại diện (Hex)"</label>
                    <input prop:value=color on:input=move |e| set_color.set(event_target_value(&e)) />
                </div>
                <div class="auth-field">
                    <label>"Link ảnh Avatar (tùy chọn)"</label>
                    <input prop:value=avatar_url on:input=move |e| set_avatar_url.set(event_target_value(&e)) placeholder="https://..." />
                </div>
                <div class="auth-field">
                    <label>"Giới thiệu bản thân (Bio)"</label>
                    <textarea rows="2" prop:value=bio on:input=move |e| set_bio.set(event_target_value(&e))></textarea>
                </div>
                <div style="display:flex;justify-content:flex-end;gap:8px;">
                    <button type="button" class="btn-secondary" on:click=move |_| set_show.set(false)>"Hủy"</button>
                    <button type="submit" class="btn-primary">"Lưu hồ sơ"</button>
                </div>
            </form>
        </div>
    }
}

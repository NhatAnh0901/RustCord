use gloo_net::http::Request;
use leptos::*;
use crate::state::{AuthReq, AuthResp, UserDto};

#[component]
pub fn AuthScreen(on_success: Callback<(String, UserDto)>) -> impl IntoView {
    let (is_register, set_is_register) = create_signal(false);
    let (username, set_username) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (error, set_error) = create_signal(None::<String>);

    let submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let u = username.get().trim().to_string();
        let p = password.get();
        let endpoint = if is_register.get() { "/api/register" } else { "/api/login" };
        set_error.set(None);

        spawn_local(async move {
            let body = AuthReq { username: u, password: p };
            match Request::post(endpoint).json(&body).unwrap().send().await {
                Ok(resp) if resp.ok() => {
                    if let Ok(auth) = resp.json::<AuthResp>().await {
                        on_success.call((auth.token, auth.user));
                    }
                }
                Ok(resp) => {
                    let txt = resp.text().await.unwrap_or_else(|_| "Xác thực thất bại".into());
                    set_error.set(Some(txt));
                }
                Err(_) => set_error.set(Some("Không kết nối được tới máy chủ".into())),
            }
        });
    };

    view! {
        <div class="auth-screen">
            <form class="auth-card" on:submit=submit>
                <div class="auth-header">
                    <h1>{move || if is_register.get() { "Tạo tài khoản RustCord" } else { "Chào mừng trở lại!" }}</h1>
                    <p>{move || if is_register.get() { "Bắt đầu kết bạn, tạo máy chủ & chat realtime" } else { "Đăng nhập vào RustCord Liquid Glass" }}</p>
                </div>
                {move || error.get().map(|err| view! { <div class="auth-error">{err}</div> })}
                <div class="auth-field">
                    <label>"Tên đăng nhập"</label>
                    <input prop:value=username on:input=move |e| set_username.set(event_target_value(&e)) required />
                </div>
                <div class="auth-field">
                    <label>"Mật khẩu"</label>
                    <input type="password" prop:value=password on:input=move |e| set_password.set(event_target_value(&e)) required />
                </div>
                <button class="auth-submit" type="submit">
                    {move || if is_register.get() { "Đăng ký" } else { "Đăng nhập" }}
                </button>
                <div class="auth-switch">
                    <span>{move || if is_register.get() { "Đã có tài khoản? " } else { "Chưa có tài khoản? " }}</span>
                    <button type="button" on:click=move |_| {
                        set_is_register.update(|v| *v = !*v);
                        set_error.set(None);
                    }>
                        {move || if is_register.get() { "Đăng nhập" } else { "Đăng ký ngay" }}
                    </button>
                </div>
            </form>
        </div>
    }
}

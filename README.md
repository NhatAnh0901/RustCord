# RustCord Fullstack — Discord Web bằng Rust (Không Electron)

Ứng dụng web phong cách Discord viết hoàn toàn bằng **Rust** (từ Frontend WebAssembly đến Backend và Database), giúp tiết kiệm RAM tối đa và không phụ thuộc Electron hay Node.js.

## Kiến trúc hệ thống
- **Frontend (`frontend/`)**: Rust + **Leptos 0.6 (CSR / WebAssembly)**, giao tiếp REST API & WebSocket qua `gloo-net`.
- **Backend (`backend/`)**: Rust + **Axum 0.7 + Tokio + WebSocket** (`tokio::sync::broadcast`) và phục vụ static files `dist/`.
- **Database (`backend/migrations/001_init.sql`)**: **SQLite** qua `sqlx` (tự động tạo `rustcord.db` và seed dữ liệu khi khởi động).
- **Xác thực (`Auth`)**: Đăng ký / Đăng nhập / Đăng xuất với mật khẩu băm **Argon2** và phiên đăng nhập (`sessions` Bearer token).

## Tài khoản Demo có sẵn
- **Tên đăng nhập:** `Ferris`
- **Mật khẩu:** `123456`
- Hoặc bấm **Đăng ký ngay** để tạo tài khoản mới lưu trực tiếp vào SQLite.

## Cấu trúc thư mục
```text
rust-discord-fullstack/
├── Dockerfile          # Build gộp Frontend WASM + Backend Rust vào 1 container
├── render.yaml         # Cấu hình deploy tự động trên Render
├── README.md
├── backend/
│   ├── Cargo.toml
│   ├── migrations/001_init.sql
│   └── src/main.rs
└── frontend/
    ├── Cargo.toml
    ├── Trunk.toml
    ├── index.html
    └── src/
```

## 1. Cách chạy trên máy cá nhân (Local)

**Bước 1 — Chạy Backend + SQLite (Terminal 1):**
```bash
cd backend
cargo run --release
```
Backend sẽ tạo `rustcord.db` và chạy tại `http://127.0.0.1:3000`.

**Bước 2 — Chạy Frontend WASM (Terminal 2):**
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
cd frontend
trunk serve --open
```
Truy cập `http://127.0.0.1:8080` (Trunk tự động proxy `/api` và `/ws` sang cổng `3000`).

## 2. Cách deploy lên Render (Docker)

1. Đẩy toàn bộ thư mục `rust-discord-fullstack` lên một repository **GitHub**.
2. Vào [render.com](https://render.com) → chọn **New +** → **Blueprint** → chọn repo GitHub của bạn.
3. Render tự đọc `render.yaml` và build theo `Dockerfile` (lần đầu mất ~5–8 phút để biên dịch Rust).
4. **Lưu ý gói Free trên Render:** Ổ đĩa của gói Free là tạm thời nên `rustcord.db` sẽ reset khi service ngủ đông (15 phút không truy cập) hoặc redeploy. Nếu dùng lâu dài, hãy gắn **Persistent Disk** trên Render hoặc chuyển kết nối `sqlx` sang PostgreSQL / Turso.

## API Endpoints chính
- `POST /api/register` — Đăng ký tài khoản mới
- `POST /api/login` — Đăng nhập lấy Bearer token
- `POST /api/logout` — Đăng xuất, xóa session
- `GET /api/me` — Kiểm tra phiên đăng nhập hiện tại
- `GET /api/bootstrap` — Lấy danh sách server, kênh, tin nhắn, reaction
- `POST /api/messages` — Gửi tin nhắn mới (yêu cầu Bearer token)
- `POST /api/messages/:id/react` — Thả reaction (yêu cầu Bearer token)
- `POST /api/messages/:id/pin` — Ghim / bỏ ghim tin nhắn (yêu cầu Bearer token)
- `GET /ws` — Kết nối WebSocket đồng bộ realtime

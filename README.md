# RustCord Fullstack v0.3 — Discord Web 100% Rust (Liquid Glass)

Ứng dụng chat giống Discord viết hoàn toàn bằng **Rust** (Leptos WASM + Axum WebSocket + SQLite), giao diện **Liquid Glass**, không sử dụng Electron hay Node.js.

## Tính năng đầy đủ
- **Không còn máy chủ mặc định:** Bắt đầu sạch hoàn toàn như Discord thật.
- **Đăng ký / Đăng nhập / Đăng xuất:** Mật khẩu băm Argon2, lưu phiên trong `localStorage` & SQLite `sessions`.
- **Kết bạn & Tin nhắn riêng (Friends & DM):** Gửi lời mời kết bạn theo username, chấp nhận/hủy, nhắn tin 1-1 realtime.
- **Tạo & Tham gia Máy chủ:** Tạo server mới, tạo kênh chat/thoại (`#` / `🔊`), chia sẻ **mã mời (`RC-XXXXXX`)** để bạn bè tham gia, hoặc xóa máy chủ.
- **Set Profile:** Đổi tên hiển thị, trạng thái (Online/Idle/DND), custom status, màu đại diện, link avatar và bio.
- **Chat đầy đủ:** Gửi, trả lời, sửa, xóa tin nhắn, ghim tin nhắn (`📌`), thả reaction (`👍`, `🦀`) đồng bộ realtime qua WebSocket.

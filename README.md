# RustCord Fullstack v0.4 — Discord Web 100% Rust (Liquid Glass + Supabase)

Ứng dụng chat giống Discord viết hoàn toàn bằng **Rust** (`Leptos WASM` + `Axum WebSocket` + `PostgreSQL / Supabase`), giao diện **Liquid Glass**, không sử dụng Electron hay Node.js.

## Cấu hình Database Supabase (Lưu dữ liệu vĩnh viễn)
1. Tạo project miễn phí trên [supabase.com](https://supabase.com).
2. Vào **Connect** (trên thanh top) → chọn tab **Connection String** → mục **Method** chọn **Session pooler** (hoặc **Transaction pooler**, hỗ trợ IPv4 cho Render Free).
3. Copy chuỗi kết nối dạng:
   `postgresql://postgres.<PROJECT_REF>:<PASSWORD>@aws-0-<REGION>.pooler.supabase.com:5432/postgres`
4. Trên **Render Dashboard** → chọn service `rustcord-fullstack` → **Environment** → **Add Environment Variable**:
   - **Key**: `DATABASE_URL`
   - **Value**: dán chuỗi kết nối Supabase ở bước 3 (nhớ thay `[YOUR-PASSWORD]` bằng mật khẩu database của bạn).
5. Bấm **Save, rebuild, and deploy**. Backend sẽ tự động tạo toàn bộ bảng trong Supabase khi khởi động!

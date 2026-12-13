CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    color TEXT NOT NULL DEFAULT '#5865f2',
    created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS servers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    abbr TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS channels (
    id TEXT PRIMARY KEY,
    server_id TEXT NOT NULL,
    name TEXT NOT NULL,
    topic TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT 'text',
    FOREIGN KEY (server_id) REFERENCES servers(id)
);

CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    channel_id TEXT NOT NULL,
    author TEXT NOT NULL,
    color TEXT NOT NULL,
    is_bot INTEGER NOT NULL DEFAULT 0,
    content TEXT NOT NULL,
    reply_to_id INTEGER,
    pinned INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS reactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    message_id INTEGER NOT NULL,
    emoji TEXT NOT NULL,
    count INTEGER NOT NULL DEFAULT 1,
    UNIQUE(message_id, emoji),
    FOREIGN KEY (message_id) REFERENCES messages(id) ON DELETE CASCADE
);

INSERT OR IGNORE INTO servers (id, name, abbr) VALUES
    ('rust', 'Rustacean Vietnam', '🦀'),
    ('gaming', 'Night Owl Gaming', '🎮');

INSERT OR IGNORE INTO channels (id, server_id, name, topic, kind) VALUES
    ('general', 'rust', 'general', 'Thảo luận Rust, Leptos WASM, Axum & SQLite', 'text'),
    ('wasm-perf', 'rust', 'wasm-perf', 'So sánh Rust Fullstack vs Electron RAM', 'text'),
    ('vc-lounge', 'rust', 'Phòng Chờ', '', 'voice'),
    ('lobby', 'gaming', 'lobby', 'Tìm team leo rank tối nay', 'text'),
    ('vc-squad', 'gaming', 'Squad 5', '', 'voice');

INSERT OR IGNORE INTO messages (id, channel_id, author, color, is_bot, content, pinned) VALUES
    (1, 'general', 'Ferris', '#f97316', 0, 'Chào mừng tới RustCord Fullstack! Hệ thống đã có Đăng ký / Đăng nhập với Argon2 + SQLite Sessions.', 1),
    (2, 'general', 'DiscordGuard', '#5865f2', 1, 'Tài khoản demo có sẵn: Ferris / 123456 hoặc bạn có thể tự đăng ký tài khoản mới.', 0);

INSERT OR IGNORE INTO reactions (message_id, emoji, count) VALUES
    (1, '🦀', 8),
    (1, '⚡', 5),
    (2, '👍', 3);

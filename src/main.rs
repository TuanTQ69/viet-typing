//! govi cho macOS: bắt phím toàn hệ thống bằng CGEventTap (cách của
//! OpenKey / EVKey), đưa qua engine, rồi gửi Backspace + chữ Unicode.
//! Có icon trên thanh menu (V / E) để bật/tắt và chọn kiểu gõ.
//!
//! Chạy:   govi [--vni] [--old-style] [--no-restore] [--no-w]
//! Bật/tắt tiếng Việt: nhấn rồi thả Ctrl + Shift, hoặc dùng menu.

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
fn main() {
    macos::run();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("govi hiện chỉ có frontend cho macOS. Engine (lib) dùng được ở mọi nơi.");
}

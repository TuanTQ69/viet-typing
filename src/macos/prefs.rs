//! Lưu tuỳ chọn trong menu vào NSUserDefaults, để mở lại Viet Typing vẫn giữ
//! nguyên: bật/tắt tiếng Việt, Telex/VNI, kiểu đặt dấu, tự khôi phục từ tiếng Anh.
//!
//! Chạy từ Viet Typing.app thì nằm ở `~/Library/Preferences/<bundle id>.plist`
//! (xem bằng `defaults read dev.viettyping.VietTyping`); chạy thẳng file thực
//! thi từ Terminal thì nằm trong miền `viet-typing`.
//!
//! Lưu dạng số nguyên (`integerForKey:` trả NSInteger đủ 64 bit) thay vì BOOL,
//! vì macro `msg!` luôn đọc giá trị trả về như một con trỏ, mà BOOL trên Intel
//! chỉ là một byte.

use viet_typing::{Method, Options};

use super::objc::{class, msg, nsstring, sel, Id};

const KEY_ENABLED: &str = "Enabled";
const KEY_METHOD: &str = "Method";
const KEY_MODERN_TONE: &str = "ModernTone";
const KEY_AUTO_RESTORE: &str = "AutoRestore";

const METHOD_TELEX: i64 = 0;
const METHOD_VNI: i64 = 1;

unsafe fn defaults() -> Id {
    msg!(class!("NSUserDefaults"), "standardUserDefaults")
}

/// Giá trị đã lưu, hoặc `None` nếu chưa từng lưu.
unsafe fn get(key: &str) -> Option<i64> {
    let d = defaults();
    let k = nsstring(key);
    if msg!(d, "objectForKey:", k => Id).is_null() {
        return None;
    }
    Some(msg!(d, "integerForKey:", k => Id) as i64)
}

unsafe fn set(key: &str, value: i64) {
    msg!(defaults(), "setInteger:forKey:", value => i64, nsstring(key) => Id);
}

/// Đọc tuỳ chọn đã lưu đè lên `options` / `enabled`. Khoá nào chưa lưu thì giữ nguyên.
pub fn load(options: &mut Options, enabled: &mut bool) {
    unsafe {
        if let Some(v) = get(KEY_ENABLED) {
            *enabled = v != 0;
        }
        match get(KEY_METHOD) {
            Some(METHOD_TELEX) => options.method = Method::Telex,
            Some(METHOD_VNI) => options.method = Method::Vni,
            _ => {}
        }
        if let Some(v) = get(KEY_MODERN_TONE) {
            options.modern_tone = v != 0;
        }
        if let Some(v) = get(KEY_AUTO_RESTORE) {
            options.auto_restore = v != 0;
        }
    }
}

/// Lưu trạng thái hiện tại (gọi mỗi khi người dùng đổi trong menu hoặc bấm Ctrl+Shift).
pub fn save(options: &Options, enabled: bool) {
    unsafe {
        set(KEY_ENABLED, enabled as i64);
        set(
            KEY_METHOD,
            match options.method {
                Method::Telex => METHOD_TELEX,
                Method::Vni => METHOD_VNI,
            },
        );
        set(KEY_MODERN_TONE, options.modern_tone as i64);
        set(KEY_AUTO_RESTORE, options.auto_restore as i64);
    }
}

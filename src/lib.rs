//! Viet Typing — engine bộ gõ tiếng Việt, viết bằng Rust thuần.
//!
//! Engine không phụ thuộc hệ điều hành: nhận từng phím, trả về
//! "xoá N ký tự rồi gõ chuỗi X". Phần macOS (src/main.rs) chỉ việc
//! bắt phím bằng CGEventTap và thực hiện lệnh đó.
//!
//! Ý tưởng chính: engine giữ **dãy phím thô** của từ đang gõ
//! (ví dụ `vieetj`) và mỗi lần có phím mới thì dựng lại toàn bộ từ
//! (`việt`) từ đầu. So với từ đang hiển thị, ta biết cần xoá bao nhiêu
//! ký tự và gõ thêm gì. Cách này đơn giản, dễ test và không bị lệch
//! trạng thái.

mod chars;
mod compose;
mod engine;
mod syllable;

pub use chars::{Mark, Tone};
pub use compose::{compose, to_raw};
pub use engine::{Engine, Output};

/// Kiểu gõ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Telex,
    Vni,
}

/// Tuỳ chọn của bộ gõ.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub method: Method,
    /// Đặt dấu kiểu mới: `hoà`, `khoẻ`, `thuý` (thay vì `hòa`, `khỏe`, `thúy`).
    pub modern_tone: bool,
    /// Từ gõ ra không phải tiếng Việt hợp lệ thì trả lại đúng các phím đã gõ
    /// (ví dụ `class`, `window` không bị biến thành `cláss`, `ưindow`).
    pub auto_restore: bool,
    /// Telex: phím `w` đứng riêng thành `ư` (`tw` → `tư`).
    pub w_as_u: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            method: Method::Telex,
            modern_tone: true,
            auto_restore: true,
            w_as_u: true,
        }
    }
}

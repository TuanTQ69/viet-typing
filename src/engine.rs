//! Engine giữ trạng thái của từ đang gõ và tính ra lệnh sửa văn bản.

use crate::compose::{compose, to_raw};
use crate::{Method, Options};

/// Số ký tự tối đa engine nhớ phía trước từ đang gõ (để xoá lùi qua dấu cách).
const HISTORY_MAX: usize = 128;

/// Việc frontend cần làm với phím vừa gõ.
#[derive(Debug, PartialEq, Eq)]
pub enum Output {
    /// Để phím đi qua như bình thường.
    Pass,
    /// Nuốt phím, xoá lùi `backspaces` ký tự rồi gõ `text`.
    Replace { backspaces: usize, text: String },
}

pub struct Engine {
    pub options: Options,
    /// `false` = chế độ gõ tiếng Anh (cho mọi phím đi qua).
    pub enabled: bool,
    raw: Vec<char>,
    shown: String,
    /// Chữ đã gõ ngay trước từ đang gõ (kể cả dấu cách, dấu câu), kể từ lần
    /// `reset` gần nhất. Nhờ đó xoá lùi qua dấu cách vẫn sửa tiếp được từ trước:
    /// `việt␣` ⌫ `s` không ra `việts` mà engine biết đang ở trong từ `việt`.
    history: String,
}

impl Engine {
    pub fn new(options: Options) -> Self {
        Engine { options, enabled: true, raw: Vec::new(), shown: String::new(), history: String::new() }
    }

    /// Quên hết (sau click chuột, phím mũi tên, Enter, phím tắt…): con trỏ có
    /// thể đã sang chỗ khác nên những gì engine biết về văn bản không còn đúng.
    pub fn reset(&mut self) {
        self.raw.clear();
        self.shown.clear();
        self.history.clear();
    }

    /// Từ đang hiển thị trên màn hình.
    pub fn current(&self) -> &str {
        &self.shown
    }

    fn is_word_char(&self, c: char) -> bool {
        c.is_ascii_alphabetic()
            || (self.options.method == Method::Vni && c.is_ascii_digit() && !self.raw.is_empty())
    }

    /// Kết thúc từ đang gõ bằng ký tự `c` (dấu cách, dấu câu…): con trỏ vẫn
    /// đứng yên chỗ cũ, chỉ là sang từ mới.
    fn end_word(&mut self, c: char) {
        self.history.push_str(&self.shown);
        self.history.push(c);
        self.raw.clear();
        self.shown.clear();
        self.trim_history();
    }

    /// Giữ `history` không quá dài; cắt ở ranh giới từ để không nhớ nửa từ.
    fn trim_history(&mut self) {
        let n = self.history.chars().count();
        if n <= HISTORY_MAX {
            return;
        }
        let mut rest = self.history.chars().skip(n - HISTORY_MAX).peekable();
        while rest.next_if(|c| c.is_alphabetic()).is_some() {}
        self.history = rest.collect();
    }

    /// Xử lý một phím ký tự.
    pub fn key(&mut self, c: char) -> Output {
        if !self.enabled {
            self.reset();
            return Output::Pass;
        }
        if !self.is_word_char(c) {
            // Ký tự in được (dấu cách, dấu câu, số) chỉ kết thúc từ. Ký tự điều
            // khiển (Enter, Tab, Esc) và phím chức năng (mũi tên, Home, End… —
            // macOS gửi trong vùng U+F700–U+F8FF) có thể đã chuyển con trỏ hay
            // gửi tin nhắn đi → quên hết.
            if c.is_control() || ('\u{F700}'..='\u{F8FF}').contains(&c) {
                self.reset();
            } else {
                self.end_word(c);
            }
            return Output::Pass;
        }
        self.raw.push(c);
        let new = compose(&self.raw, &self.options);
        let (backspaces, text) = diff(&self.shown, &new);
        self.shown = new;

        // Chỉ thêm đúng phím vừa gõ → để hệ thống tự gõ, ít rủi ro nhất.
        if backspaces == 0 && text.chars().eq(std::iter::once(c)) {
            Output::Pass
        } else {
            Output::Replace { backspaces, text }
        }
    }

    /// Phím Backspace: hệ thống tự xoá một ký tự, engine cập nhật theo.
    pub fn backspace(&mut self) -> Output {
        if !self.enabled {
            self.reset();
            return Output::Pass;
        }
        if self.shown.is_empty() {
            // Xoá vào phần chữ phía trước. Nếu vừa xoá hết dấu cách / dấu câu
            // và trước đó là một từ, lấy từ đó làm từ đang gõ.
            if self.history.pop().is_some() {
                self.resume_previous_word();
            }
            return Output::Pass;
        }
        let mut chars: Vec<char> = self.shown.chars().collect();
        chars.pop();
        let target: String = chars.into_iter().collect();
        if !self.try_set_word(&target) {
            // Không dựng lại được (ví dụ chữ đã "huỷ dấu") → coi như từ mới,
            // phần còn lại trên màn hình chuyển vào `history`.
            self.history.push_str(&target);
            self.raw.clear();
            self.shown.clear();
        }
        Output::Pass
    }

    /// Nếu cuối `history` là một từ dựng lại được thì chuyển nó thành từ đang gõ.
    fn resume_previous_word(&mut self) {
        let chars: Vec<char> = self.history.chars().collect();
        let start = chars.iter().rposition(|c| !c.is_alphabetic()).map_or(0, |p| p + 1);
        if start == chars.len() {
            return;
        }
        let word: String = chars[start..].iter().collect();
        if self.try_set_word(&word) {
            self.history = chars[..start].iter().collect();
        }
    }

    /// Đặt `word` làm từ đang gõ nếu suy ra được dãy phím dựng lại đúng nó.
    fn try_set_word(&mut self, word: &str) -> bool {
        let raw = to_raw(word, self.options.method);
        if compose(&raw, &self.options) != word {
            return false;
        }
        self.raw = raw;
        self.shown = word.to_string();
        true
    }
}

/// So sánh chữ cũ và chữ mới: cần xoá bao nhiêu ký tự cuối và gõ thêm gì.
fn diff(old: &str, new: &str) -> (usize, String) {
    let common = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
    let backspaces = old.chars().count() - common;
    (backspaces, new.chars().skip(common).collect())
}

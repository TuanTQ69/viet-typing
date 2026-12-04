//! Engine giữ trạng thái của từ đang gõ và tính ra lệnh sửa văn bản.

use crate::compose::{compose, to_raw};
use crate::{Method, Options};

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
}

impl Engine {
    pub fn new(options: Options) -> Self {
        Engine { options, enabled: true, raw: Vec::new(), shown: String::new() }
    }

    /// Bắt đầu từ mới (sau dấu cách, Enter, phím mũi tên, click chuột…).
    pub fn reset(&mut self) {
        self.raw.clear();
        self.shown.clear();
    }

    /// Từ đang hiển thị trên màn hình.
    pub fn current(&self) -> &str {
        &self.shown
    }

    fn is_word_char(&self, c: char) -> bool {
        c.is_ascii_alphabetic()
            || (self.options.method == Method::Vni && c.is_ascii_digit() && !self.raw.is_empty())
    }

    /// Xử lý một phím ký tự.
    pub fn key(&mut self, c: char) -> Output {
        if !self.enabled || !self.is_word_char(c) {
            self.reset();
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
        if self.shown.is_empty() {
            self.reset();
            return Output::Pass;
        }
        let mut chars: Vec<char> = self.shown.chars().collect();
        chars.pop();
        let target: String = chars.into_iter().collect();
        let raw = to_raw(&target, self.options.method);
        if compose(&raw, &self.options) == target {
            self.raw = raw;
            self.shown = target;
        } else {
            // Không dựng lại được (ví dụ chữ đã "huỷ dấu") → coi như từ mới.
            self.reset();
        }
        Output::Pass
    }
}

/// So sánh chữ cũ và chữ mới: cần xoá bao nhiêu ký tự cuối và gõ thêm gì.
fn diff(old: &str, new: &str) -> (usize, String) {
    let common = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
    let backspaces = old.chars().count() - common;
    (backspaces, new.chars().skip(common).collect())
}

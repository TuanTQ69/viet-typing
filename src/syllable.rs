//! Phân tích âm tiết: phụ âm đầu + nguyên âm + phụ âm cuối.
//!
//! Dùng cho hai việc: biết đặt dấu thanh vào nguyên âm nào, và biết từ
//! đang gõ có thể là tiếng Việt hay không (để tự khôi phục từ tiếng Anh).
//! Kiểm tra chỉ dựa trên chữ gốc (bỏ dấu) nên chấp nhận cả các "tiền tố"
//! đang gõ dở, ví dụ `uo` trước khi gõ `w` để thành `ươ`.

use std::ops::Range;

use crate::chars::{is_vowel, Ch};

pub(crate) struct Syllable {
    pub vowels: Range<usize>,
    pub fin: Range<usize>,
}

const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "g", "gh", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh", "p",
    "ph", "q", "r", "s", "t", "th", "tr", "v", "x",
];

const FINALS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

/// Các tổ hợp nguyên âm (theo chữ gốc, đã bỏ dấu phụ).
const CLUSTERS: &[&str] = &[
    "a", "e", "i", "o", "u", "y", "ai", "ao", "au", "ay", "eo", "eu", "ia", "ie", "iu", "oa", "oe",
    "oi", "oo", "ua", "ue", "ui", "uo", "uu", "uy", "ye", "ieu", "oai", "oay", "oeo", "uay", "uoi",
    "uou", "uya", "uye", "uyu", "yeu",
];

/// Các tổ hợp nguyên âm được phép có phụ âm cuối.
const CLUSTERS_WITH_FINAL: &[&str] = &[
    "a", "e", "i", "o", "u", "ie", "oa", "oe", "oo", "ua", "ue", "uo", "uy", "uye", "ye",
];

pub(crate) fn parse(chars: &[Ch]) -> Option<Syllable> {
    let s: Vec<char> = chars.iter().map(|c| c.base).collect();
    let n = s.len();

    let mut i = 0;
    while i < n && !is_vowel(s[i]) {
        i += 1;
    }
    let initial: String = s[..i].iter().collect();
    if !INITIALS.contains(&initial.as_str()) {
        return None;
    }

    // `qu` và `gi`: chữ u / i thuộc phụ âm đầu (quý, giá), trừ khi phía sau
    // không còn nguyên âm nào (gì, qu…).
    let mut vs = i;
    if initial == "q" {
        if i == n {
            return Some(Syllable { vowels: n..n, fin: n..n });
        }
        if s[i] != 'u' {
            return None;
        }
        if i + 1 < n && is_vowel(s[i + 1]) {
            vs = i + 1;
        }
    } else if initial == "g" && i + 1 < n && s[i] == 'i' && is_vowel(s[i + 1]) {
        vs = i + 1;
    }

    let mut j = vs;
    while j < n && is_vowel(s[j]) {
        j += 1;
    }
    if j == vs {
        // Chưa có nguyên âm: chỉ hợp lệ khi toàn bộ là phụ âm đầu.
        return (j == n).then_some(Syllable { vowels: vs..vs, fin: n..n });
    }

    let cluster: String = s[vs..j].iter().collect();
    let fin: String = s[j..].iter().collect();
    if !CLUSTERS.contains(&cluster.as_str()) || !FINALS.contains(&fin.as_str()) {
        return None;
    }
    if !fin.is_empty() && !CLUSTERS_WITH_FINAL.contains(&cluster.as_str()) {
        return None;
    }
    Some(Syllable { vowels: vs..j, fin: j..n })
}

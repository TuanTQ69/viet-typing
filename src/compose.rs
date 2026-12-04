//! Dựng một từ tiếng Việt từ dãy phím thô (Telex / VNI).

use std::ops::Range;

use crate::chars::{decompose, is_vowel, render_char, Ch, Mark, Tone};
use crate::syllable::{parse, Syllable};
use crate::{Method, Options};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Tone(Tone),
    ClearTone,
    /// Thêm mũ. `Some(c)`: chỉ cho chữ `c` (Telex `aa`, `ee`, `oo`);
    /// `None`: cho a/e/o gần cuối nhất (VNI `6`).
    Circumflex(Option<char>),
    /// Telex `w`: ư ơ ă, `uo` → `ươ`.
    HornBreve,
    /// VNI `7`: ư ơ.
    Horn,
    /// VNI `8`: ă.
    Breve,
    /// Telex `dd`, VNI `d9`: đ.
    Stroke,
}

fn action_for(method: Method, k: char) -> Option<Action> {
    let a = match (method, k) {
        (Method::Telex, 's') | (Method::Vni, '1') => Action::Tone(Tone::Sac),
        (Method::Telex, 'f') | (Method::Vni, '2') => Action::Tone(Tone::Huyen),
        (Method::Telex, 'r') | (Method::Vni, '3') => Action::Tone(Tone::Hoi),
        (Method::Telex, 'x') | (Method::Vni, '4') => Action::Tone(Tone::Nga),
        (Method::Telex, 'j') | (Method::Vni, '5') => Action::Tone(Tone::Nang),
        (Method::Telex, 'z') | (Method::Vni, '0') => Action::ClearTone,
        (Method::Telex, 'a' | 'e' | 'o') => Action::Circumflex(Some(k)),
        (Method::Telex, 'w') => Action::HornBreve,
        (Method::Telex, 'd') | (Method::Vni, '9') => Action::Stroke,
        (Method::Vni, '6') => Action::Circumflex(None),
        (Method::Vni, '7') => Action::Horn,
        (Method::Vni, '8') => Action::Breve,
        _ => return None,
    };
    Some(a)
}

fn tone_key(method: Method, t: Tone) -> char {
    match (method, t) {
        (Method::Telex, Tone::Sac) => 's',
        (Method::Telex, Tone::Huyen) => 'f',
        (Method::Telex, Tone::Hoi) => 'r',
        (Method::Telex, Tone::Nga) => 'x',
        (Method::Telex, Tone::Nang) => 'j',
        (Method::Vni, Tone::Sac) => '1',
        (Method::Vni, Tone::Huyen) => '2',
        (Method::Vni, Tone::Hoi) => '3',
        (Method::Vni, Tone::Nga) => '4',
        (Method::Vni, Tone::Nang) => '5',
    }
}

enum Applied {
    /// Phím đã biến đổi từ.
    Yes,
    /// Phím lặp lại → huỷ biến đổi trước đó, phím được gõ ra như chữ thường
    /// (`aaa` → `aa`, `ass` → `as`).
    Undo,
    /// Phím không áp dụng được → là chữ thường.
    No,
}

#[derive(Default)]
struct Word {
    chars: Vec<Ch>,
    tone: Option<Tone>,
    /// Phím đã bị "huỷ" trong từ này; gõ tiếp thì luôn là chữ thường.
    disabled: Vec<char>,
    transformed: bool,
    undone: bool,
}

impl Word {
    fn apply(&mut self, action: Action, key: char, opts: &Options) -> Applied {
        let Some(syl) = parse(&self.chars) else {
            return Applied::No; // không phải tiếng Việt → không biến đổi
        };
        let v = syl.vowels.clone();
        match action {
            Action::Tone(t) => {
                if v.is_empty() {
                    Applied::No
                } else if self.tone == Some(t) {
                    self.tone = None;
                    Applied::Undo
                } else {
                    self.tone = Some(t);
                    Applied::Yes
                }
            }
            Action::ClearTone => match self.tone.take() {
                Some(_) => Applied::Yes,
                None => Applied::No,
            },
            Action::Stroke => match self.chars.first() {
                Some(c) if c.base == 'd' => self.toggle(0, Mark::Stroke),
                _ => Applied::No,
            },
            Action::Circumflex(target) => {
                let pos = v.rev().find(|&p| {
                    let b = self.chars[p].base;
                    match target {
                        Some(t) => b == t,
                        None => matches!(b, 'a' | 'e' | 'o'),
                    }
                });
                match pos {
                    Some(p) => self.toggle(p, Mark::Circumflex),
                    None => Applied::No,
                }
            }
            Action::Breve => match v.rev().find(|&p| self.chars[p].base == 'a') {
                Some(p) => self.toggle(p, Mark::Breve),
                None => Applied::No,
            },
            Action::Horn => self.horn(v, false, key, opts),
            Action::HornBreve => self.horn(v, true, key, opts),
        }
    }

    /// Bật/tắt dấu phụ ở vị trí `p`.
    fn toggle(&mut self, p: usize, mark: Mark) -> Applied {
        let c = &mut self.chars[p];
        if c.mark == mark {
            c.mark = Mark::None;
            Applied::Undo
        } else {
            c.mark = mark;
            Applied::Yes
        }
    }

    fn horn(&mut self, v: Range<usize>, telex: bool, key: char, opts: &Options) -> Applied {
        if v.is_empty() {
            // Telex: `w` đứng riêng → ư (tw → tư).
            if telex && opts.w_as_u {
                self.chars.push(Ch {
                    base: 'u',
                    mark: Mark::Horn,
                    upper: key.is_uppercase(),
                    from_w: true,
                });
                return Applied::Yes;
            }
            return Applied::No;
        }
        let base = |w: &Word, p: usize| w.chars[p].base;

        // uo → ươ (người, đường, nước)
        for p in v.start..v.end - 1 {
            if base(self, p) == 'u' && base(self, p + 1) == 'o' {
                let both = self.chars[p].mark == Mark::Horn && self.chars[p + 1].mark == Mark::Horn;
                let m = if both { Mark::None } else { Mark::Horn };
                self.chars[p].mark = m;
                self.chars[p + 1].mark = m;
                return if both { Applied::Undo } else { Applied::Yes };
            }
        }
        // oa → oă (hoặc, xoăn)
        if telex {
            for p in v.start..v.end - 1 {
                if base(self, p) == 'o' && base(self, p + 1) == 'a' {
                    return self.toggle(p + 1, Mark::Breve);
                }
            }
        }
        for p in v {
            match base(self, p) {
                'u' if self.chars[p].from_w && self.chars[p].mark == Mark::Horn => {
                    // `ww` → `w`
                    self.chars.remove(p);
                    return Applied::Undo;
                }
                'u' | 'o' => return self.toggle(p, Mark::Horn),
                'a' if telex => return self.toggle(p, Mark::Breve),
                _ => {}
            }
        }
        Applied::No
    }

    fn render(&self, opts: &Options) -> String {
        let mut chars = self.chars.clone();
        let syl = parse(&chars);

        // `ươ` không có gì phía sau viết là `uơ` (thuở, huơ); gõ tiếp
        // phụ âm/nguyên âm thì lại thành `ươ` (thương, người).
        if let Some(s) = &syl {
            let v = &s.vowels;
            if v.len() == 2
                && s.fin.is_empty()
                && chars[v.start].base == 'u'
                && chars[v.start].mark == Mark::Horn
                && chars[v.start + 1].base == 'o'
                && chars[v.start + 1].mark == Mark::Horn
            {
                chars[v.start].mark = Mark::None;
            }
        }

        let tone_at = self.tone.and_then(|_| match &syl {
            Some(s) => tone_position(&chars, s, opts.modern_tone),
            None => chars.iter().rposition(|c| is_vowel(c.base)),
        });

        chars
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let tone = if Some(i) == tone_at { self.tone } else { None };
                let ch = render_char(c.base, c.mark, tone);
                if c.upper {
                    ch.to_uppercase().next().unwrap_or(ch)
                } else {
                    ch
                }
            })
            .collect()
    }
}

/// Chọn nguyên âm mang dấu thanh.
fn tone_position(chars: &[Ch], s: &Syllable, modern: bool) -> Option<usize> {
    let v = s.vowels.clone();
    if v.is_empty() {
        return None;
    }
    // 1. Nguyên âm có dấu phụ (â ă ê ô ơ ư) luôn mang thanh; `ươ` → trên ơ.
    if let Some(p) = v
        .clone()
        .rev()
        .find(|&p| matches!(chars[p].mark, Mark::Circumflex | Mark::Breve | Mark::Horn))
    {
        return Some(p);
    }
    match v.len() {
        1 => Some(v.start),
        2 => {
            if !s.fin.is_empty() {
                // toán, hoàng, huỳnh
                Some(v.start + 1)
            } else {
                let pair = (chars[v.start].base, chars[v.start + 1].base);
                let new_style_pair = matches!(pair, ('o', 'a') | ('o', 'e') | ('u', 'y'));
                if new_style_pair && modern {
                    Some(v.start + 1) // hoà, khoẻ, thuý
                } else {
                    Some(v.start) // mái, mùa, hòa (kiểu cũ)
                }
            }
        }
        // ba nguyên âm: dấu ở giữa (ngoài, khuỷu)
        _ => Some(v.start + 1),
    }
}

/// Dựng từ từ dãy phím thô. Ví dụ Telex `vieetj` → `việt`, VNI `vie65t` → `việt`.
pub fn compose(raw: &[char], opts: &Options) -> String {
    let mut w = Word::default();
    for (i, &k) in raw.iter().enumerate() {
        let lk = k.to_ascii_lowercase();
        let action = action_for(opts.method, lk).filter(|_| !w.disabled.contains(&lk));
        let applied = match action {
            Some(a) => w.apply(a, k, opts),
            None => Applied::No,
        };
        match applied {
            // `dd` (VNI `d9`) ngay đầu từ là ý định rõ ràng (từ tiếng Anh hầu
            // như không mở đầu bằng `dd`), nên không tính vào việc tự khôi
            // phục: giữ được các kiểu viết tắt như `đc`, `đt`, `đk`.
            // Phím `d` ở chỗ khác (`dedicated`, `dodge`) vẫn tính như thường.
            Applied::Yes if action == Some(Action::Stroke) && i == 1 => {}
            Applied::Yes => w.transformed = true,
            Applied::Undo => {
                w.undone = true;
                w.disabled.push(lk);
                w.chars.push(Ch::literal(k));
            }
            Applied::No => w.chars.push(Ch::literal(k)),
        }
    }

    // Không phải tiếng Việt → trả nguyên các phím đã gõ.
    if opts.auto_restore && w.transformed && !w.undone && parse(&w.chars).is_none() {
        return raw.iter().collect();
    }
    w.render(opts)
}

/// Ngược với `compose`: từ chữ đã hiển thị suy ra một dãy phím gõ ra nó.
/// Dùng khi người dùng xoá lùi giữa chừng một từ.
pub fn to_raw(s: &str, method: Method) -> Vec<char> {
    let mut out = Vec::new();
    let mut tone = None;
    for c in s.chars() {
        let Some((base, mark, t)) = decompose(c) else {
            out.push(c);
            continue;
        };
        out.push(if c.is_uppercase() { base.to_ascii_uppercase() } else { base });
        let modifier = match (method, mark) {
            (_, Mark::None) => None,
            (Method::Telex, Mark::Circumflex) => Some(base),
            (Method::Telex, Mark::Breve | Mark::Horn) => Some('w'),
            (Method::Telex, Mark::Stroke) => Some('d'),
            (Method::Vni, Mark::Circumflex) => Some('6'),
            (Method::Vni, Mark::Horn) => Some('7'),
            (Method::Vni, Mark::Breve) => Some('8'),
            (Method::Vni, Mark::Stroke) => Some('9'),
        };
        out.extend(modifier);
        if t.is_some() {
            tone = t;
        }
    }
    if let Some(t) = tone {
        out.push(tone_key(method, t));
    }
    out
}

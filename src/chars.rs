//! Bảng ký tự: ghép (chữ gốc + dấu phụ + thanh) thành ký tự Unicode dựng sẵn (NFC).

/// Dấu phụ của chữ cái: â ê ô (mũ), ă (trăng), ơ ư (móc), đ (gạch).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    Circumflex,
    Breve,
    Horn,
    Stroke,
}

/// Thanh điệu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Sac,
    Huyen,
    Hoi,
    Nga,
    Nang,
}

impl Tone {
    fn index(self) -> usize {
        match self {
            Tone::Sac => 1,
            Tone::Huyen => 2,
            Tone::Hoi => 3,
            Tone::Nga => 4,
            Tone::Nang => 5,
        }
    }

    fn from_index(i: usize) -> Option<Tone> {
        match i {
            1 => Some(Tone::Sac),
            2 => Some(Tone::Huyen),
            3 => Some(Tone::Hoi),
            4 => Some(Tone::Nga),
            5 => Some(Tone::Nang),
            _ => None,
        }
    }
}

/// Một chữ cái trong từ đang gõ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ch {
    /// Chữ gốc, viết thường (a, d, o, u, t, ...).
    pub base: char,
    pub mark: Mark,
    pub upper: bool,
    /// Chữ `ư` sinh ra từ phím `w` đứng riêng (Telex) — gõ `w` lần nữa thì bỏ hẳn.
    pub from_w: bool,
}

impl Ch {
    pub fn literal(c: char) -> Ch {
        Ch {
            base: c.to_ascii_lowercase(),
            mark: Mark::None,
            upper: c.is_uppercase(),
            from_w: false,
        }
    }
}

/// (chữ gốc, dấu phụ, [không thanh, sắc, huyền, hỏi, ngã, nặng])
const VOWELS: [(char, Mark, [char; 6]); 12] = [
    ('a', Mark::None, ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
    ('a', Mark::Breve, ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
    ('a', Mark::Circumflex, ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
    ('e', Mark::None, ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
    ('e', Mark::Circumflex, ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
    ('i', Mark::None, ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
    ('o', Mark::None, ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
    ('o', Mark::Circumflex, ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
    ('o', Mark::Horn, ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
    ('u', Mark::None, ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
    ('u', Mark::Horn, ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
    ('y', Mark::None, ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
];

pub(crate) fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Ghép chữ gốc + dấu phụ + thanh thành một ký tự (viết thường).
pub(crate) fn render_char(base: char, mark: Mark, tone: Option<Tone>) -> char {
    if base == 'd' && mark == Mark::Stroke {
        return 'đ';
    }
    for (b, m, forms) in VOWELS.iter() {
        if *b == base && *m == mark {
            return forms[tone.map_or(0, Tone::index)];
        }
    }
    base
}

/// Tách một ký tự tiếng Việt thành (chữ gốc, dấu phụ, thanh). Ngược với `render_char`.
pub(crate) fn decompose(c: char) -> Option<(char, Mark, Option<Tone>)> {
    let lc = c.to_lowercase().next()?;
    if lc == 'đ' {
        return Some(('d', Mark::Stroke, None));
    }
    for (b, m, forms) in VOWELS.iter() {
        if let Some(i) = forms.iter().position(|&f| f == lc) {
            return Some((*b, *m, Tone::from_index(i)));
        }
    }
    if lc.is_ascii_alphabetic() {
        return Some((lc, Mark::None, None));
    }
    None
}

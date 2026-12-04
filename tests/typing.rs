use viet_typing::{compose, to_raw, Engine, Method, Options, Output};

fn telex() -> Options {
    Options::default()
}

fn vni() -> Options {
    Options { method: Method::Vni, ..Options::default() }
}

/// Mô phỏng một ô nhập văn bản: gõ lần lượt từng phím qua engine
/// và áp dụng đúng lệnh engine trả về. `<` là phím Backspace.
fn type_text(opts: Options, keys: &str) -> String {
    let mut e = Engine::new(opts);
    let mut screen: Vec<char> = Vec::new();
    for c in keys.chars() {
        let out = if c == '<' { e.backspace() } else { e.key(c) };
        match out {
            Output::Pass if c == '<' => {
                screen.pop();
            }
            Output::Pass => screen.push(c),
            Output::Replace { backspaces, text } => {
                for _ in 0..backspaces {
                    screen.pop();
                }
                screen.extend(text.chars());
            }
        }
    }
    screen.into_iter().collect()
}

fn c(opts: Options, keys: &str) -> String {
    compose(&keys.chars().collect::<Vec<_>>(), &opts)
}

#[test]
fn telex_words() {
    let cases = [
        ("vieetj", "việt"),
        ("vieejt", "việt"),
        ("tieengs", "tiếng"),
        ("nguowif", "người"),
        ("dduwowngf", "đường"),
        ("nuwowcs", "nước"),
        ("hoawcj", "hoặc"),
        ("khuyeens", "khuyến"),
        ("cuwus", "cứu"),
        ("muwa", "mưa"),
        ("muaw", "mưa"),
        ("tw", "tư"),
        ("nhw", "như"),
        ("quys", "quý"),
        ("gias", "giá"),
        ("gif", "gì"),
        ("giuwowngf", "giường"),
        ("hoangf", "hoàng"),
        ("toans", "toán"),
        ("ngoaif", "ngoài"),
        ("khuyru", "khuỷu"),
        ("thuowr", "thuở"),
        ("chuyeenj", "chuyện"),
        ("ddaau", "đâu"),
        ("ddi", "đi"),
        ("bawngf", "bằng"),
        ("ar", "ả"),
        ("Vieetj", "Việt"),
        ("VIEETJ", "VIỆT"),
        ("DDUWOWNGF", "ĐƯỜNG"),
    ];
    for (keys, want) in cases {
        assert_eq!(c(telex(), keys), want, "telex `{keys}`");
    }
}

#[test]
fn telex_tone_style() {
    assert_eq!(c(telex(), "hoaf"), "hoà");
    assert_eq!(c(telex(), "khoer"), "khoẻ");
    assert_eq!(c(telex(), "thuys"), "thuý");
    let old = Options { modern_tone: false, ..telex() };
    assert_eq!(c(old, "hoaf"), "hòa");
    assert_eq!(c(old, "khoer"), "khỏe");
    assert_eq!(c(old, "thuys"), "thúy");
    // có phụ âm cuối thì hai kiểu như nhau
    assert_eq!(c(old, "hoangf"), "hoàng");
}

#[test]
fn telex_undo_and_change() {
    assert_eq!(c(telex(), "aa"), "â");
    assert_eq!(c(telex(), "aaa"), "aa");
    assert_eq!(c(telex(), "as"), "á");
    assert_eq!(c(telex(), "ass"), "as");
    assert_eq!(c(telex(), "asf"), "à");
    assert_eq!(c(telex(), "asz"), "a");
    assert_eq!(c(telex(), "ddd"), "dd");
    assert_eq!(c(telex(), "ww"), "w");
    assert_eq!(c(telex(), "booong"), "boong");
}

#[test]
fn telex_restores_english() {
    for w in ["class", "window", "with", "need", "Linux", "where", "free"] {
        assert_eq!(c(telex(), w), w, "`{w}` phải giữ nguyên");
    }
}

#[test]
fn stroke_d_kept_before_consonant() {
    // Viết tắt khi nhắn tin: đ + phụ âm không bị khôi phục thành `dd…`.
    for (keys, want) in [("ddc", "đc"), ("ddk", "đk"), ("ddt", "đt"), ("DDc", "Đc"), ("ddn", "đn")] {
        assert_eq!(c(telex(), keys), want, "telex `{keys}`");
    }
    assert_eq!(c(vni(), "d9c"), "đc");
    assert_eq!(type_text(telex(), "ddc ddk ddt"), "đc đk đt");
    // từ tiếng Anh có `dd` ở giữa vẫn giữ nguyên
    assert_eq!(c(telex(), "add"), "add");
    assert_eq!(c(telex(), "ladder"), "ladder");
}

#[test]
fn vni_words() {
    let cases = [
        ("vie65t", "việt"),
        ("viet65", "việt"),
        ("nguoi72", "người"),
        ("d9uong72", "đường"),
        ("hoac85", "hoặc"),
        ("a1", "á"),
        ("a11", "a1"),
        ("mua7", "mưa"),
        ("tie61ng", "tiếng"),
    ];
    for (keys, want) in cases {
        assert_eq!(c(vni(), keys), want, "vni `{keys}`");
    }
}

#[test]
fn to_raw_roundtrip() {
    let words = [
        "việt", "người", "đường", "thuở", "hoà", "khuyến", "giường", "quý", "tư", "Đặng", "ĐƯỜNG",
    ];
    for m in [Method::Telex, Method::Vni] {
        let opts = Options { method: m, ..Options::default() };
        for w in words {
            assert_eq!(compose(&to_raw(w, m), &opts), w, "{m:?} `{w}`");
        }
    }
}

#[test]
fn engine_sentence() {
    assert_eq!(
        type_text(telex(), "Tieengs Vieetj laf ngoon nguwx cuar nguowif Vieetj."),
        "Tiếng Việt là ngôn ngữ của người Việt."
    );
    assert_eq!(
        type_text(vni(), "Tie61ng Vie65t la2 ngo6n ngu74 cu3a nguoi72 Vie65t."),
        "Tiếng Việt là ngôn ngữ của người Việt."
    );
    assert_eq!(type_text(telex(), "I love Linux and class"), "I love Linux and class");
}

#[test]
fn engine_backspace() {
    // xoá chữ t trong "việt" rồi gõ "n" → "viện"
    assert_eq!(type_text(telex(), "vieetj<n"), "viện");
    // xoá hết rồi gõ lại
    assert_eq!(type_text(telex(), "aa<<as"), "á");
    // "người" xoá chữ i rồi gõ "i" lại
    assert_eq!(type_text(telex(), "nguowif<i"), "người");
}

#[test]
fn engine_disabled_passes_everything() {
    let mut e = Engine::new(telex());
    e.enabled = false;
    for ch in "vieetj".chars() {
        assert_eq!(e.key(ch), Output::Pass);
    }
}

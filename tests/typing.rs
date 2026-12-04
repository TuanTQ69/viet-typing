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
    // từ tiếng Anh mở đầu bằng d và có thêm d phía sau cũng giữ nguyên
    for w in ["dedicated", "deduct", "dodge", "Dedicated"] {
        assert_eq!(c(telex(), w), w, "`{w}` phải giữ nguyên");
    }
    // nhưng d…d tạo ra từ tiếng Việt hợp lệ thì vẫn là đ
    assert_eq!(c(telex(), "did"), "đi");
    assert_eq!(c(telex(), "ddeens"), "đến");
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
fn engine_backspace_into_previous_word() {
    // xoá dấu cách rồi gõ dấu → sửa tiếp được từ trước
    assert_eq!(type_text(telex(), "vieetj <s"), "viết");
    assert_eq!(type_text(telex(), "chao <f"), "chào");
    assert_eq!(type_text(telex(), "chao, <<f"), "chào");
    assert_eq!(type_text(telex(), "Tieeng Vieet <<<<<<s"), "Tiếng");
    assert_eq!(type_text(vni(), "Viet. <<65"), "Việt");
    // xoá lùi nhiều từ liền nhau
    assert_eq!(type_text(telex(), "toi di hoc <<<<<<<<<o"), "tô");
    assert_eq!(type_text(telex(), "tooi ddi hocj <<<<<<<<j"), "tội");
    // từ tiếng Anh đã khôi phục vẫn xoá lùi bình thường
    assert_eq!(type_text(telex(), "window <<w"), "window");
    // lịch sử dài vẫn nhớ đúng từ cuối
    let long = format!("{}chao <f", "xin ".repeat(60));
    assert_eq!(type_text(telex(), &long), format!("{}chào", "xin ".repeat(60)));
}

#[test]
fn engine_forgets_after_enter_or_arrow() {
    // Enter / mũi tên có thể đã gửi tin nhắn hay chuyển con trỏ → không đoán bừa
    assert_eq!(type_text(telex(), "chao\n<f"), "chaof");
    for stop in ['\u{F702}' /* mũi tên trái */, '\t', '\u{1b}'] {
        let mut e = Engine::new(telex());
        for ch in "chao ".chars() {
            e.key(ch);
        }
        e.key(stop);
        e.backspace();
        assert_eq!(e.key('f'), Output::Pass, "sau {stop:?} phải quên từ trước");
    }
    // click chuột / phím tắt: frontend gọi reset
    let mut e = Engine::new(telex());
    for ch in "chao ".chars() {
        e.key(ch);
    }
    e.reset();
    e.backspace();
    assert_eq!(e.key('f'), Output::Pass);
}

#[test]
fn engine_disabled_passes_everything() {
    let mut e = Engine::new(telex());
    e.enabled = false;
    for ch in "vieetj".chars() {
        assert_eq!(e.key(ch), Output::Pass);
    }
}

/// Gõ ngẫu nhiên (cả Backspace, dấu cách, dấu câu): từ engine đang giữ phải
/// luôn khớp với cuối văn bản trên màn hình, nếu không lệnh xoá-gõ sẽ sai chỗ.
#[test]
fn engine_stays_in_sync_with_screen() {
    let keys: Vec<char> = "aeiouydwsfrxjzngthc <<<,.".chars().collect();
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    for opts in [telex(), vni()] {
        let keys: Vec<char> = if opts.method == Method::Vni {
            "aeiouydnghtc0123456789 <<<,.".chars().collect()
        } else {
            keys.clone()
        };
        for _ in 0..300 {
            let mut e = Engine::new(opts);
            let mut screen: Vec<char> = Vec::new();
            let mut typed = String::new();
            for _ in 0..40 {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let c = keys[(seed % keys.len() as u64) as usize];
                typed.push(c);
                let out = if c == '<' { e.backspace() } else { e.key(c) };
                match out {
                    Output::Pass if c == '<' => {
                        screen.pop();
                    }
                    Output::Pass => screen.push(c),
                    Output::Replace { backspaces, text } => {
                        assert!(backspaces <= screen.len(), "xoá quá đầu dòng: `{typed}`");
                        screen.truncate(screen.len() - backspaces);
                        screen.extend(text.chars());
                    }
                }
                let s: String = screen.iter().collect();
                assert!(s.ends_with(e.current()), "lệch: màn hình `{s}`, engine `{}` ← `{typed}`", e.current());
            }
        }
    }
}

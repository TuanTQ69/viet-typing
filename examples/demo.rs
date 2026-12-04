//! Thử engine ngay trong terminal, không cần quyền Accessibility:
//!
//!     cargo run --example demo -- "Tieengs Vieetj"
//!     cargo run --example demo -- --vni "Tie61ng Vie65t"
//!     echo "nguowif Vieetj" | cargo run --example demo

use std::io::Read;

use viet_typing::{Engine, Method, Options, Output};

fn main() {
    let mut opts = Options::default();
    let mut words = Vec::new();
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--vni" => opts.method = Method::Vni,
            "--old-style" => opts.modern_tone = false,
            _ => words.push(a),
        }
    }
    let input = if words.is_empty() {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).expect("đọc stdin");
        s
    } else {
        words.join(" ")
    };

    // Mô phỏng gõ từng phím vào một ô văn bản.
    let mut engine = Engine::new(opts);
    let mut screen: Vec<char> = Vec::new();
    for c in input.chars() {
        match engine.key(c) {
            Output::Pass => screen.push(c),
            Output::Replace { backspaces, text } => {
                screen.truncate(screen.len().saturating_sub(backspaces));
                screen.extend(text.chars());
            }
        }
    }
    println!("{}", screen.into_iter().collect::<String>().trim_end());
}

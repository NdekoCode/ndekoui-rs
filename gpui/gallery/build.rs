//! Writes the table of the real pictures from the style sheets that place them on the web pages.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const SHEETS: [&str; 4] = ["people", "marks", "samples", "albums"];
const PARTS: [&str; 2] = ["mesh-tile", "cover-art"];

fn quoted_after<'a>(text: &'a str, opening: &str) -> Vec<&'a str> {
    let pieces = text.split(opening).skip(1);
    pieces
        .filter_map(|piece| piece.split_once('"'))
        .map(|(inside, _)| inside)
        .collect()
}

fn main() {
    let home = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    let mut code = String::from("&[\n");
    for sheet in SHEETS {
        let path = Path::new(&home).join(format!("../../gallery/shared/{sheet}.css"));
        println!("cargo::rerun-if-changed={}", path.display());
        let text = fs::read_to_string(&path).expect("the style sheet of the pictures is there");
        for rule in text.split('}') {
            let Some((selector, body)) = rule.split_once('{') else {
                continue;
            };
            let addresses = quoted_after(body, "url(\"");
            let Some(address) = addresses.first() else {
                continue;
            };
            let part = PARTS.into_iter().find(|part| selector.contains(part));
            let part = part.expect("a picture belongs to a part that GPUI draws");
            for name in quoted_after(selector, "data-seed=\"") {
                writeln!(code, "    ({part:?}, {name:?}, {address:?}),")
                    .expect("a String takes it");
            }
        }
    }
    code.push_str("]\n");
    fs::write(Path::new(&out).join("photos.rs"), code).expect("the table is written");
}

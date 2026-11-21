//! The highlighted HTML against Shiki's for the same code: each fixture
//! sits next to the HTML ndekoui's Shiki writes for it.

use ndekoui_core::highlight::{Tone, highlighted_html, tokens_of};

/// The fixture's code, without the line break that ends the file.
fn code_of(fixture: &str) -> &str {
    fixture.strip_suffix('\n').unwrap_or(fixture)
}

fn assert_like_shiki(fixture: &str, language: &str, expected: &str) {
    let code = code_of(fixture);
    let html = highlighted_html(code, language);
    let lines = html.split('\n');
    let expected_lines = expected.split('\n');
    for (line, expected_line) in lines.zip(expected_lines) {
        assert_eq!(line, expected_line);
    }
    assert_eq!(html, expected);
}

#[test]
fn draws_the_code_block_demo_as_shiki() {
    let fixture = include_str!("fixtures/highlight/demo.ts");
    let expected = include_str!("fixtures/highlight/demo.ts.html");
    assert_like_shiki(fixture, "typescript", expected);
}

#[test]
fn draws_typescript_as_shiki() {
    let fixture = include_str!("fixtures/highlight/script.ts");
    let expected = include_str!("fixtures/highlight/script.ts.html");
    assert_like_shiki(fixture, "ts", expected);
}

#[test]
fn draws_tsx_as_shiki() {
    let fixture = include_str!("fixtures/highlight/script.tsx");
    let expected = include_str!("fixtures/highlight/script.tsx.html");
    assert_like_shiki(fixture, "tsx", expected);
}

#[test]
fn draws_json_as_shiki() {
    let fixture = include_str!("fixtures/highlight/data.json");
    let expected = include_str!("fixtures/highlight/data.json.html");
    assert_like_shiki(fixture, "json", expected);
}

#[test]
fn draws_shell_as_shiki() {
    let fixture = include_str!("fixtures/highlight/install.sh");
    let expected = include_str!("fixtures/highlight/install.sh.html");
    assert_like_shiki(fixture, "bash", expected);
}

#[test]
fn draws_plain_text_as_shiki() {
    let fixture = include_str!("fixtures/highlight/notes.txt");
    let expected = include_str!("fixtures/highlight/notes.txt.html");
    assert_like_shiki(fixture, "text", expected);
}

#[test]
fn reads_an_unknown_language_as_plain_text() {
    let lines = tokens_of("fn main() {}", "klingon");
    let tones: Vec<_> = lines[0].iter().map(|token| token.tone).collect();
    assert_eq!(tones, vec![None]);
}

#[test]
fn gives_each_tone_both_colours() {
    assert_eq!(Tone::Keyword.light(), "#D73A49");
    assert_eq!(Tone::Keyword.dark(), "#F97583");
    assert_eq!(Tone::Regexp.dark(), "#DBEDFF");
}

#[test]
fn keeps_an_empty_line_empty() {
    let html = highlighted_html("a\n\nb", "ts");
    let has_empty_line = html.contains("<span class=\"line\"></span>");
    assert!(has_empty_line);
}

//! Markdown's inline runs read into the same tree `react-markdown` builds
//! with GitHub's extensions and `remark-breaks`.

use ndekoui_core::markdown::{Inline, inlines_of, is_external_href, safe_url_of};

fn text(value: &str) -> Inline {
    Inline::Text(value.to_string())
}

fn link(href: &str, label: &str) -> Inline {
    Inline::Link {
        href: href.to_string(),
        title: None,
        children: vec![text(label)],
    }
}

#[test]
fn breaks_each_line_of_a_paragraph() {
    let expected = vec![
        text("first"),
        Inline::Break,
        text("second"),
        Inline::Break,
        text("third"),
    ];

    assert_eq!(inlines_of("first  \n  second\\\nthird"), expected);
}

#[test]
fn nests_emphasis_and_strong_text() {
    let expected = vec![
        Inline::Emphasis(vec![Inline::Strong(vec![text("both")]), text(" one")]),
        text(" and "),
        Inline::Delete(vec![text("gone")]),
        text(" 2"),
        Inline::Emphasis(vec![text("3")]),
        text("4 "),
        Inline::Emphasis(vec![text("foo"), Inline::Strong(vec![text("bar")])]),
    ];

    assert_eq!(
        inlines_of("***both** one* and ~~gone~~ 2*3*4 *foo**bar***"),
        expected
    );
}

#[test]
fn keeps_only_safe_link_addresses() {
    let expected = vec![
        Inline::Link {
            href: "https://example.com/a%20b".to_string(),
            title: Some("Home".to_string()),
            children: vec![text("site")],
        },
        text(" "),
        link("", "bad"),
        text(" "),
        link("/docs#intro", "local"),
    ];
    let markdown = "[site](<https://example.com/a b> \"Home\") [bad](javascript:alert(1)) [local](/docs#intro)";

    assert_eq!(inlines_of(markdown), expected);
    assert_eq!(safe_url_of("JavaScript:alert(1)"), "");
    assert_eq!(
        safe_url_of("mailto:me@example.com"),
        "mailto:me@example.com"
    );
    assert!(is_external_href("https://example.com"));
    assert!(is_external_href("//example.com"));
    assert!(!is_external_href("/docs"));
}

#[test]
fn links_bare_addresses_as_github_does() {
    let expected = vec![
        text("See "),
        link(
            "http://www.example.com/path_(a)",
            "www.example.com/path_(a)",
        ),
        text(", "),
        link("https://example.com", "https://example.com"),
        text("). Mail "),
        link(
            "mailto:team.ops+1@example.co.uk",
            "team.ops+1@example.co.uk",
        ),
        text("."),
    ];
    let markdown =
        "See www.example.com/path_(a), https://example.com). Mail team.ops+1@example.co.uk.";

    assert_eq!(inlines_of(markdown), expected);
}

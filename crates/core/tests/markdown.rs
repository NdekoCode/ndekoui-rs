//! Markdown read into the same tree `react-markdown` builds with GitHub's
//! extensions and `remark-breaks`.

use ndekoui_core::markdown::{
    Align, Block, Inline, ListItem, blocks_of, inlines_of, is_external_href, safe_url_of,
};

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

fn tight_item(inlines: Vec<Inline>) -> ListItem {
    ListItem {
        checked: None,
        blocks: vec![Block::Paragraph(inlines)],
    }
}

#[test]
fn reads_the_release_notes_of_the_demo() {
    let markdown = "### Release 2.4\n\nThree changes reach the public API:\n\n- **Pagination** on `/documents` uses a `cursor`\n- Workspace tokens get 120 requests a minute\n- `DELETE /comments/{id}` is new\n\n```ts\nconst page = await atlas.documents.list({ cursor: next });\n```";
    let expected = vec![
        Block::Heading {
            level: 3,
            inlines: vec![text("Release 2.4")],
        },
        Block::Paragraph(vec![text("Three changes reach the public API:")]),
        Block::List {
            is_ordered: false,
            start: 1,
            is_loose: false,
            items: vec![
                tight_item(vec![
                    Inline::Strong(vec![text("Pagination")]),
                    text(" on "),
                    Inline::Code("/documents".to_string()),
                    text(" uses a "),
                    Inline::Code("cursor".to_string()),
                ]),
                tight_item(vec![text("Workspace tokens get 120 requests a minute")]),
                tight_item(vec![
                    Inline::Code("DELETE /comments/{id}".to_string()),
                    text(" is new"),
                ]),
            ],
        },
        Block::Code {
            language: Some("ts".to_string()),
            code: "const page = await atlas.documents.list({ cursor: next });".to_string(),
        },
    ];

    assert_eq!(blocks_of(markdown), expected);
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

#[test]
fn reads_task_lists_and_numbered_lists() {
    let expected = vec![
        Block::List {
            is_ordered: false,
            start: 1,
            is_loose: false,
            items: vec![
                ListItem {
                    checked: Some(true),
                    blocks: vec![Block::Paragraph(vec![text("done")])],
                },
                ListItem {
                    checked: Some(false),
                    blocks: vec![Block::Paragraph(vec![text("to do")])],
                },
            ],
        },
        Block::List {
            is_ordered: true,
            start: 3,
            is_loose: true,
            items: vec![
                tight_item(vec![text("third")]),
                ListItem {
                    checked: None,
                    blocks: vec![
                        Block::Paragraph(vec![text("fourth")]),
                        Block::List {
                            is_ordered: false,
                            start: 1,
                            is_loose: false,
                            items: vec![tight_item(vec![text("nested")])],
                        },
                    ],
                },
            ],
        },
    ];
    let markdown = "- [x] done\n- [ ] to do\n\n3. third\n\n4. fourth\n   * nested";

    assert_eq!(blocks_of(markdown), expected);
}

#[test]
fn reads_tables_with_their_alignment() {
    let expected = vec![Block::Table {
        aligns: vec![Align::Left, Align::Center, Align::None],
        head: vec![vec![text("Plan")], vec![text("Seats")], vec![text("Note")]],
        rows: vec![
            vec![
                vec![text("Team")],
                vec![text("10")],
                vec![Inline::Code("a|b".to_string())],
            ],
            vec![vec![text("Solo")], vec![text("1")], vec![]],
        ],
    }];
    let markdown =
        "| Plan | Seats | Note |\n| :--- | :---: | --- |\n| Team | 10 | `a\\|b` |\n| Solo | 1 |";

    assert_eq!(blocks_of(markdown), expected);
}

#[test]
fn reads_quotes_rules_and_headings() {
    let expected = vec![
        Block::Quote(vec![
            Block::Paragraph(vec![text("quoted"), Inline::Break, text("lazy")]),
            Block::Paragraph(vec![text("again")]),
        ]),
        Block::Rule,
        Block::Heading {
            level: 1,
            inlines: vec![text("Title")],
        },
        Block::Heading {
            level: 2,
            inlines: vec![Inline::Emphasis(vec![text("Sub")])],
        },
        Block::Code {
            language: None,
            code: "indented\n\n  more".to_string(),
        },
    ];
    let markdown = "> quoted\nlazy\n>\n> again\n\n***\n\nTitle\n=====\n\n## *Sub* ##\n\n    indented\n\n      more\n";

    assert_eq!(blocks_of(markdown), expected);
}

#[test]
fn reads_an_unclosed_fence_to_the_end() {
    let expected = vec![Block::Code {
        language: Some("tsx".to_string()),
        code: "const a = 1;".to_string(),
    }];

    assert_eq!(blocks_of("```tsx title=\"a\"\nconst a = 1;\n"), expected);
}

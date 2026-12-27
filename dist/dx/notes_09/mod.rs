use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowLeftIcon, FileTextIcon, LinkIcon, QuoteIcon};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::library::{CARD, ENTER};

const LINK: &str = "text-primary-ink decoration-primary/30 hover:decoration-primary focus-visible:ring-ring/30 cursor-pointer rounded-[3px] underline underline-offset-4 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const BACKLINK: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full cursor-pointer flex-col gap-1 rounded-md px-2.5 py-2 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const HEADING: &str = "text-muted-foreground flex items-center gap-1.5 px-2.5 text-xs tabular-nums";

#[derive(Clone, Debug, PartialEq)]
struct Page {
    title: &'static str,
    body: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Part {
    text: String,
    is_link: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Reference {
    title: &'static str,
    excerpt: String,
}

fn page_of(title: &'static str, body: &str) -> Page {
    Page {
        title,
        body: body.to_string(),
    }
}

fn first_pages() -> Vec<Page> {
    vec![
        page_of(
            "Seed library",
            "Members borrow a packet in spring and return twice as much in autumn. Every packet follows the [[Label format]].\n\nDrying happens in the [[Tool shed]], away from the window.",
        ),
        page_of(
            "Label format",
            "Name, year, plot, and the initials of whoever saved it. Pencil only: ink fades.",
        ),
        page_of(
            "Tool shed",
            "Shelves on the north wall. The key hangs in the greenhouse.\n\nThe top shelf is kept for the [[Seed library]].",
        ),
        page_of(
            "Autumn swap",
            "Tables outside if it is dry. We bring the leftovers of the [[Seed library]] and print one Label format card per table.",
        ),
    ]
}

fn parts_of(body: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    for chunk in body.split("[[") {
        let Some((title, rest)) = chunk.split_once("]]") else {
            parts.push(Part {
                text: chunk.to_string(),
                is_link: false,
            });
            continue;
        };
        parts.push(Part {
            text: title.to_string(),
            is_link: true,
        });
        parts.push(Part {
            text: rest.to_string(),
            is_link: false,
        });
    }
    parts.retain(|part| !part.text.is_empty());
    parts
}

fn link_mark_of(title: &str) -> String {
    ["[[", title, "]]"].concat()
}

fn without_marks(text: &str) -> String {
    text.replace("[[", "").replace("]]", "")
}

fn sentence_with(body: &str, needle: &str) -> Option<String> {
    let mut sentences = body.split_inclusive(['.', '\n']);
    let found = sentences.find(|sentence| sentence.contains(needle))?;
    Some(without_marks(found.trim()))
}

fn backlinks_of(pages: &[Page], title: &str) -> Vec<Reference> {
    let mark = link_mark_of(title);
    let mut references = Vec::new();
    for page in pages {
        let Some(excerpt) = sentence_with(&page.body, &mark) else {
            continue;
        };
        references.push(Reference {
            title: page.title,
            excerpt,
        });
    }
    references
}

fn mentions_of(pages: &[Page], title: &str) -> Vec<Reference> {
    let mark = link_mark_of(title);
    let mut references = Vec::new();
    for page in pages {
        let is_itself = page.title == title;
        let unlinked = page.body.replace(&mark, "");
        let found = sentence_with(&unlinked, title);
        let Some(excerpt) = found.filter(|_| !is_itself) else {
            continue;
        };
        references.push(Reference {
            title: page.title,
            excerpt,
        });
    }
    references
}

fn link_mention(pages: &mut [Page], from: &str, title: &str) {
    let mark = link_mark_of(title);
    let found = pages.iter_mut().find(|page| page.title == from);
    if let Some(page) = found {
        page.body = page.body.replacen(title, &mark, 1);
    }
}

fn body_of(pages: &[Page], title: &str) -> String {
    let found = pages.iter().find(|page| page.title == title);
    found.map(|page| page.body.clone()).unwrap_or_default()
}

fn title_named(text: &str) -> Option<&'static str> {
    let titles = first_pages();
    let found = titles.iter().find(|page| page.title == text);
    found.map(|page| page.title)
}

#[component]
fn PageBody(body: String, on_open: EventHandler<&'static str>) -> Element {
    rsx! {
        p { class: "text-sm leading-7 whitespace-pre-line",
            for (index, part) in parts_of(&body).into_iter().enumerate() {
                if part.is_link {
                    button {
                        key: "{index}",
                        r#type: "button",
                        class: LINK,
                        onclick: {
                            let text = part.text.clone();
                            move |_| {
                                if let Some(title) = title_named(&text) {
                                    on_open.call(title);
                                }
                            }
                        },
                        "{part.text}"
                    }
                } else {
                    span { key: "{index}", "{part.text}" }
                }
            }
        }
    }
}

#[component]
pub fn Notes09() -> Element {
    let mut pages = use_signal(first_pages);
    let mut trail = use_signal(|| vec!["Seed library"]);
    let current = trail.read().last().copied().unwrap_or("Seed library");
    let previous = trail.read().iter().rev().nth(1).copied();
    let backlinks = backlinks_of(&pages.read(), current);
    let mentions = mentions_of(&pages.read(), current);
    let mut open = move |title: &'static str| trail.write().push(title);
    rsx! {
        section { aria_label: "Linked notes", class: cn(&[CARD, "w-full max-w-lg p-1.5"]),
            div { class: "flex min-h-72 flex-col gap-3 p-4",
                div { class: "-ml-2 flex h-8 items-center",
                    if let Some(previous) = previous {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "text-muted-foreground",
                            onclick: move |_| {
                                trail.write().pop();
                            },
                            ArrowLeftIcon {}
                            "{previous}"
                        }
                    }
                }
                article { key: "{current}", class: cn(&[ENTER, "flex flex-col gap-3"]),
                    h3 { class: "text-xl font-semibold", "{current}" }
                    PageBody {
                        body: body_of(&pages.read(), current),
                        on_open: open,
                    }
                }
            }
            div { class: "bg-foreground/[0.03] flex flex-col gap-4 rounded-lg py-3 px-1.5",
                div { class: "flex flex-col gap-1",
                    h4 { class: HEADING,
                        LinkIcon { class: "size-3.5" }
                        {count_of(backlinks.len(), "backlink", None)}
                    }
                    if backlinks.is_empty() {
                        p { class: "text-muted-foreground px-2.5 py-1 text-[13px]", "No note links here yet." }
                    }
                    for reference in backlinks {
                        button {
                            key: "{reference.title}",
                            r#type: "button",
                            class: BACKLINK,
                            onclick: move |_| open(reference.title),
                            span { class: "flex items-center gap-1.5 text-[13px] font-medium",
                                FileTextIcon { class: "text-muted-foreground size-3.5" }
                                "{reference.title}"
                            }
                            span { class: "text-muted-foreground line-clamp-2 text-xs", "{reference.excerpt}" }
                        }
                    }
                }
                if !mentions.is_empty() {
                    div { class: "flex flex-col gap-1",
                        h4 { class: HEADING,
                            QuoteIcon { class: "size-3.5" }
                            "Mentioned without a link"
                        }
                        for reference in mentions {
                            div { key: "{reference.title}", class: "flex items-center gap-3 px-2.5 py-1.5",
                                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                                    span { class: "truncate text-[13px] font-medium", "{reference.title}" }
                                    span { class: "text-muted-foreground line-clamp-2 text-xs", "{reference.excerpt}" }
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| link_mention(&mut pages.write(), reference.title, current),
                                    "Link it"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

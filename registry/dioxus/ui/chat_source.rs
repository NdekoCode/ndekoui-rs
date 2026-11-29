// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::preview_card::PreviewCardTrigger;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent};

const OPEN_DELAY_MS: u32 = 150;
const TRIGGER: &str = "bg-foreground/[0.06] text-muted-foreground hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring/25 inline-flex h-5 max-w-36 items-center gap-1 overflow-hidden rounded-full px-1.5 align-middle text-xs no-underline transition-colors duration-150 outline-none focus-visible:ring-[3px]";
const TRIGGER_WITH_MARK: &str = "ps-0.5 pe-2";
const CARD_LINK: &str = "focus-visible:ring-ring/25 flex flex-col gap-1.5 rounded-xl p-3 outline-none focus-visible:ring-[3px]";

/// The cited page, shared by the parts of a [`Source`].
#[derive(Clone, PartialEq)]
struct SourceLink {
    href: String,
    domain: String,
}

impl SourceLink {
    fn of(href: &str) -> Self {
        Self {
            href: href.to_owned(),
            domain: domain_of(href),
        }
    }
}

fn use_source_link() -> Memo<SourceLink> {
    try_consume_context::<Memo<SourceLink>>().expect("Source parts must be used within a Source")
}

/// The host of `href`, or its last path segment when it is not a full
/// address.
fn host_of(href: &str) -> String {
    let parsed = parsed_host(href);
    if let Some(host) = parsed {
        return host;
    }
    let mut segments = href.rsplit('/');
    let last_segment = segments.next().unwrap_or_default();
    if last_segment.is_empty() {
        return href.to_owned();
    }
    last_segment.to_owned()
}

/// The host of an absolute address, lowercased, without its user or port.
fn parsed_host(href: &str) -> Option<String> {
    let (scheme, rest) = href.split_once(':')?;
    let mut scheme_chars = scheme.chars();
    let first = scheme_chars.next()?;
    let starts_with_letter = first.is_ascii_alphabetic();
    let is_scheme_char = |c: char| c.is_ascii_alphanumeric() || "+-.".contains(c);
    let rest_is_scheme = scheme_chars.all(is_scheme_char);
    let is_scheme = starts_with_letter && rest_is_scheme;
    if !is_scheme {
        return None;
    }
    let Some(after_slashes) = rest.strip_prefix("//") else {
        return Some(String::new());
    };
    let authority_stop = after_slashes.find(['/', '?', '#']);
    let authority_end = authority_stop.unwrap_or(after_slashes.len());
    let authority = &after_slashes[..authority_end];
    let mut authority_parts = authority.rsplit('@');
    let host_and_port = authority_parts.next().unwrap_or_default();
    let host = host_without_port(host_and_port);
    if host.is_empty() {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

fn host_without_port(host_and_port: &str) -> &str {
    let is_bracketed = host_and_port.starts_with('[');
    if is_bracketed {
        let closing = host_and_port.find(']');
        let end = closing.map_or(host_and_port.len(), |at| at + 1);
        return &host_and_port[..end];
    }
    let port_start = host_and_port.find(':');
    match port_start {
        Some(at) => &host_and_port[..at],
        None => host_and_port,
    }
}

/// The site's name, the host without its `www.`.
fn domain_of(href: &str) -> String {
    let host = host_of(href);
    let without_www = host.strip_prefix("www.").unwrap_or(&host);
    without_www.to_owned()
}

/// A cited page: a pill that previews the page's title and summary after
/// a short pause.
#[component]
pub fn Source(#[props(into)] href: String, children: Element) -> Element {
    let link = use_memo(use_reactive!(|href| SourceLink::of(&href)));
    use_context_provider(|| link);

    rsx! {
        HoverCard { {children} }
    }
}

/// A mark drawn from the name of the site, so citing a page never loads
/// anything from it.
#[component]
pub fn SourceMark(#[props(into)] class: Option<String>) -> Element {
    let link = use_source_link();
    let domain = link.read().domain.clone();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["size-3.5 rounded-[4px]", &caller_classes]);

    rsx! {
        CompanyMark { seed: domain, class: classes }
    }
}

/// The pill's extra padding when it draws the site's mark.
fn mark_classes_of(show_mark: bool) -> &'static str {
    if show_mark {
        return TRIGGER_WITH_MARK;
    }
    ""
}

/// The pill in the text: the citation's number, or the site's name.
#[component]
pub fn SourceTrigger(
    /// What the pill says, the site's name by default.
    #[props(into)]
    label: Option<String>,
    /// Draws the site's mark before the label.
    #[props(default)]
    show_mark: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let link = use_source_link();
    let source = link.read().clone();
    let caller_classes = class.unwrap_or_default();
    let mark_classes = mark_classes_of(show_mark);
    let classes = cn(&[TRIGGER, mark_classes, &caller_classes]);
    let visible_label = label.unwrap_or(source.domain);

    rsx! {
        PreviewCardTrigger {
            class: classes,
            delay: OPEN_DELAY_MS,
            close_delay: 0,
            href: source.href,
            target: "_blank",
            rel: "noreferrer",
            "data-slot": "source-trigger",
            if show_mark {
                SourceMark { class: "rounded-full" }
            }
            span { class: "truncate text-center tabular-nums", "{visible_label}" }
        }
    }
}

/// The card: the site, the page's title and its summary, as one link.
#[component]
pub fn SourceContent(
    #[props(into)] title: String,
    #[props(into)] description: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let link = use_source_link();
    let source = link.read().clone();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["w-80 p-0", &caller_classes]);

    rsx! {
        HoverCardContent { class: classes,
            a {
                href: source.href,
                target: "_blank",
                rel: "noreferrer",
                class: CARD_LINK,
                span { class: "flex items-center gap-1.5",
                    SourceMark {}
                    span { class: "text-primary-ink truncate text-xs", "{source.domain}" }
                }
                span { class: "line-clamp-2 text-[13px] font-medium", "{title}" }
                span { class: "text-muted-foreground line-clamp-2 text-[13px]", "{description}" }
            }
        }
    }
}

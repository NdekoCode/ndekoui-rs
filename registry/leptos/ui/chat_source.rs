// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::preview_card::PreviewCardTrigger;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent};

const OPEN_DELAY_MS: u32 = 150;
const TRIGGER: &str = "bg-foreground/[0.06] text-muted-foreground hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring/25 inline-flex h-5 max-w-36 items-center gap-1 overflow-hidden rounded-full px-1.5 align-middle text-xs no-underline transition-colors duration-150 outline-none focus-visible:ring-[3px]";
const TRIGGER_WITH_MARK: &str = "ps-0.5 pe-2";
const CARD_LINK: &str = "focus-visible:ring-ring/25 flex flex-col gap-1.5 rounded-xl p-3 outline-none focus-visible:ring-[3px]";

/// The cited page, shared by the parts of a [`Source`].
#[derive(Clone, Copy)]
struct SourceContext {
    href: Signal<String>,
    domain: Memo<String>,
}

fn use_source_context() -> SourceContext {
    use_context::<SourceContext>().expect("Source parts must be used within a Source")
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
pub fn Source(#[prop(into)] href: Signal<String>, children: Children) -> impl IntoView {
    let domain = Memo::new(move |_| href.with(|href| domain_of(href)));
    let source = SourceContext { href, domain };

    // The provider gives each source its own owner, so two sources side by
    // side keep their own page and their own card.
    view! {
        <Provider value=source>
            <HoverCard>{children()}</HoverCard>
        </Provider>
    }
}

/// A mark drawn from the name of the site, so citing a page never loads
/// anything from it.
#[component]
pub fn SourceMark(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let source = use_source_context();
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["size-3.5 rounded-[4px]", &caller_classes])
    });

    view! { <CompanyMark seed=source.domain class=classes /> }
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
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Draws the site's mark before the label.
    #[prop(optional)]
    show_mark: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let source = use_source_context();
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        let mark_classes = mark_classes_of(show_mark);
        cn(&[TRIGGER, mark_classes, &caller_classes])
    });
    let visible_label = move || {
        let given = label.get();
        given.unwrap_or_else(|| source.domain.get())
    };

    view! {
        <PreviewCardTrigger
            class=classes
            delay=OPEN_DELAY_MS
            close_delay=0_u32
            attr:href=source.href
            attr:target="_blank"
            attr:rel="noreferrer"
            attr:data-slot="source-trigger"
        >
            {show_mark.then(|| view! { <SourceMark class="rounded-full" /> })}
            <span class="truncate text-center tabular-nums">{visible_label}</span>
        </PreviewCardTrigger>
    }
}

/// The card: the site, the page's title and its summary, as one link.
#[component]
pub fn SourceContent(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] description: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let source = use_source_context();
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["w-80 p-0", &caller_classes])
    });

    view! {
        <HoverCardContent class=classes>
            <a href=source.href target="_blank" rel="noreferrer" class=CARD_LINK>
                <span class="flex items-center gap-1.5">
                    <SourceMark />
                    <span class="text-primary-ink truncate text-xs">{source.domain}</span>
                </span>
                <span class="line-clamp-2 text-[13px] font-medium">{title}</span>
                <span class="text-muted-foreground line-clamp-2 text-[13px]">{description}</span>
            </a>
        </HoverCardContent>
    }
}

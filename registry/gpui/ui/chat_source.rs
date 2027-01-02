#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const OPEN_DELAY_MS: u32 = 150;

fn halo(look: Look) -> Look {
    look.ring(px(3.0), theme().ring.opacity(0.25))
}

fn trigger_look(show_mark: bool) -> Look {
    let wash = theme().foreground.opacity(0.1);
    let ink = theme().foreground;
    let look = Look::new()
        .flex()
        .w_fit()
        .h_5()
        .max_w(px(144.0))
        .items_center()
        .gap_1()
        .overflow_hidden()
        .rounded_full()
        .bg(theme().foreground.opacity(0.06))
        .px(px(6.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(wash).text_color(ink))
        .focus_visible(halo);
    if show_mark {
        return look.pl(px(2.0)).pr_2();
    }
    look
}

fn card_link_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .flex_col()
        .gap(px(6.0))
        .rounded(theme().radius_xl)
        .p_3()
        .focus_visible(halo)
}

#[derive(Clone, PartialEq)]
struct SourceLink {
    href: SharedString,
    domain: SharedString,
}

fn use_source_link(window: &mut Window, cx: &mut App) -> SourceLink {
    try_use_context::<SourceLink>(window, cx).expect("Source parts must be used within a Source")
}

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

fn domain_of(href: &str) -> String {
    let host = host_of(href);
    let without_www = host.strip_prefix("www.").unwrap_or(&host);
    without_www.to_owned()
}

pub struct Source {
    key: Key,
    href: SharedString,
    children: Vec<AnyElement>,
}

component!(Source);
ndekoui_gpui::default_new!(Source);

impl Source {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            href: SharedString::default(),
            children: Vec::new(),
        }
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = href.into();
        self
    }
}

impl ParentElement for Source {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Source {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let domain = domain_of(&self.href);
        let link = SourceLink {
            href: self.href,
            domain: SharedString::from(domain),
        };
        provide(link, HoverCard::new().children(self.children))
    }
}

pub struct SourceMark {
    key: Key,
    look: Look,
}

component!(SourceMark);
ndekoui_gpui::default_new!(SourceMark);

impl SourceMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SourceMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let link = use_source_link(window, cx);
        let look = Look::new().size(px(14.0)).rounded(px(4.0));
        CompanyMark::new()
            .seed(link.domain)
            .look(cn([look, self.look]))
    }
}

pub struct SourceTrigger {
    key: Key,
    label: Option<SharedString>,
    show_mark: bool,
    look: Look,
}

component!(SourceTrigger);
ndekoui_gpui::default_new!(SourceTrigger);

impl SourceTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: None,
            show_mark: false,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show_mark(mut self, show_mark: bool) -> Self {
        self.show_mark = show_mark;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SourceTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let link = use_source_link(window, cx);
        let show_mark = self.show_mark;
        let label = self.label.unwrap_or(link.domain);
        let mark = show_mark.then(|| SourceMark::new().look(Look::new().rounded_full()));
        let text = div()
            .look(Look::new().min_w_0().truncate().text_center().tabular())
            .child(label);
        HoverCardTrigger::new()
            .delay(OPEN_DELAY_MS)
            .close_delay(0)
            .href(link.href)
            .look(cn([trigger_look(show_mark), self.look]))
            .children(mark)
            .child(text)
    }
}

pub struct SourceContent {
    key: Key,
    title: SharedString,
    description: SharedString,
    look: Look,
}

component!(SourceContent);
ndekoui_gpui::default_new!(SourceContent);

impl SourceContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: SharedString::default(),
            description: SharedString::default(),
            look: Look::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SourceContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let link = use_source_link(window, cx);
        let domain = div()
            .min_w_0()
            .truncate()
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(theme().primary_ink)
            .child(link.domain);
        let site = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(SourceMark::new())
            .child(domain);
        let title = div()
            .line_clamp(2)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .child(self.title.clone());
        let description = div()
            .line_clamp(2)
            .text_size(px(13.0))
            .text_color(theme().muted_foreground)
            .child(self.description);
        let href = link.href;
        let card = div()
            .id("card")
            .role(Role::Link)
            .aria_label(self.title)
            .tab_index(0)
            .on_click(move |_, _, cx| cx.open_url(&href))
            .look(card_link_look())
            .child(site)
            .child(title)
            .child(description);
        let look = Look::new().w_80().p_0();
        HoverCardContent::new()
            .look(cn([look, self.look]))
            .child(card)
    }
}

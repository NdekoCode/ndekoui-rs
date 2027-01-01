#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::theme;

use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::chat_motion::Fold;

fn trigger() -> Look {
    let ink = theme().foreground;
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.text_color(ink))
        .focus_visible(move |look| look.ring(px(3.0), halo))
}

fn chevron(is_open: bool) -> Look {
    let look = Look::new()
        .size(px(14.0))
        .transition(Moves::MOVE, 200, Curve::OutStrong);
    if is_open {
        return look.rotate(180.0);
    }
    look.rotate(0.0)
}

fn content() -> Look {
    Look::new()
        .mt_2()
        .border_l_2()
        .border_color(theme().foreground.opacity(0.1))
        .pl_3()
        .text_size(px(13.0))
        .line_height(relative(1.625))
        .text_color(theme().muted_foreground)
}

fn markdown() -> Look {
    Look::new()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
}

#[derive(Clone)]
pub struct ReasoningContext {
    pub is_open: bool,
    pub on_open_change: Callback<bool>,
}

#[track_caller]
pub fn use_reasoning_context(window: &mut Window, cx: &mut App) -> ReasoningContext {
    try_use_context::<ReasoningContext>(window, cx)
        .expect("use_reasoning_context must be used within a Reasoning")
}

pub struct Reasoning {
    key: Key,
    look: Look,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<Callback<bool>>,
    is_streaming: bool,
    children: Vec<AnyElement>,
}

component!(Reasoning);
ndekoui_gpui::default_new!(Reasoning);

impl Reasoning {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            open: None,
            default_open: false,
            on_open_change: None,
            is_streaming: false,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn open(mut self, open: impl Into<Option<bool>>) -> Self {
        self.open = open.into();
        self
    }

    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Callback::new(on_open_change));
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }
}

impl ParentElement for Reasoning {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Reasoning {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_streaming = self.is_streaming;
        let starts_open = self.default_open || is_streaming;
        let internal_open = use_signal(window, cx, || starts_open);
        let was_streaming = use_hook(window, cx, || CopyValue::new(is_streaming));
        let is_controlled = self.open.is_some();
        let has_turned = was_streaming.get() != is_streaming;
        if has_turned {
            was_streaming.set(is_streaming);
        }
        if has_turned && !is_controlled {
            internal_open.set(is_streaming);
        }
        let is_open = self.open.unwrap_or(internal_open.get());
        let on_open_change = self.on_open_change;
        let change_open = move |next_open: bool| {
            if !is_controlled {
                internal_open.set(next_open);
            }
            if let Some(on_open_change) = &on_open_change {
                on_open_change.call(next_open);
            }
        };
        let context = ReasoningContext {
            is_open,
            on_open_change: Callback::new(change_open),
        };
        let content = div().look(self.look).children(self.children);
        provide(context, content)
    }
}

pub struct ReasoningTrigger {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ReasoningTrigger);
ndekoui_gpui::default_new!(ReasoningTrigger);

impl ReasoningTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ReasoningTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ReasoningTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reasoning = use_reasoning_context(window, cx);
        let is_open = reasoning.is_open;
        let on_open_change = reasoning.on_open_change;
        let button = div()
            .id("trigger")
            .role(Role::Button)
            .tab_index(0)
            .aria_expanded(is_open)
            .on_click(move |_: &ClickEvent, _, _| on_open_change.call(!is_open))
            .look(cn([trigger(), self.look]))
            .children(self.children)
            .child(ChevronDownIcon::new().look(chevron(is_open)));
        div().flex().child(button)
    }
}

pub struct ReasoningContent {
    key: Key,
    markdown: Option<SharedString>,
    look: Look,
    content_look: Look,
    children: Vec<AnyElement>,
}

component!(ReasoningContent);
ndekoui_gpui::default_new!(ReasoningContent);

impl ReasoningContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            markdown: None,
            look: Look::new(),
            content_look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn markdown(mut self, markdown: impl Into<SharedString>) -> Self {
        self.markdown = Some(markdown.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn content_look(mut self, content_look: Look) -> Self {
        self.content_look = content_look;
        self
    }
}

impl ParentElement for ReasoningContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ReasoningContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reasoning = use_reasoning_context(window, cx);
        let content = div().look(cn([content(), self.content_look]));
        let content = match self.markdown {
            Some(text) => content.child(Markdown::new().look(markdown()).text(text)),
            None => content.children(self.children),
        };
        Fold::new()
            .open(reasoning.is_open)
            .look(self.look)
            .child(content)
    }
}

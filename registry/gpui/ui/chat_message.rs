#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, relative};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::theme;

use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipStore, TooltipTrigger, use_tooltip_handle,
};

fn row() -> Look {
    Look::new().flex().gap_3()
}

fn avatar() -> Look {
    Look::new().size_8().flex_shrink_0()
}

fn glyph(color: Hsla) -> Look {
    Look::new()
        .gem_plate(color)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .svg_look(|look| look.size_4())
}

fn content() -> Look {
    Look::new()
        .min_w_0()
        .text_size(px(14.0))
        .line_height(relative(1.625))
        .text_color(theme().foreground)
}

fn bubble() -> Look {
    let night = theme().foreground.opacity(0.07);
    Look::new()
        .rounded(theme().radius_xl)
        .bg(theme().foreground.opacity(0.05))
        .px(px(14.0))
        .py_2()
        .dark(move |look| look.bg(night))
}

fn actions() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap(px(2.0))
        .text_color(theme().muted_foreground)
}

pub struct Message {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Message);
ndekoui_gpui::default_new!(Message);

impl Message {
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

impl ParentElement for Message {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Message {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().look(cn([row(), self.look])).children(self.children)
    }
}

pub struct MessageAvatar {
    key: Key,
    alt: SharedString,
    fallback: Option<SharedString>,
    src: Option<SharedString>,
    look: Look,
}

component!(MessageAvatar);
ndekoui_gpui::default_new!(MessageAvatar);

impl MessageAvatar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            alt: SharedString::default(),
            fallback: None,
            src: None,
            look: Look::new(),
        }
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn fallback(mut self, fallback: impl Into<SharedString>) -> Self {
        self.fallback = Some(fallback.into());
        self
    }

    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(src.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MessageAvatar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let alt = self.alt;
        let image = self
            .src
            .map(|src| AvatarImage::new().src(src).alt(alt.clone()));
        let fallback = self
            .fallback
            .map(|fallback| AvatarFallback::new().child(fallback));
        Avatar::new()
            .seed(alt)
            .look(cn([avatar(), self.look]))
            .children(image)
            .children(fallback)
    }
}

pub struct MessageGlyph {
    key: Key,
    color: Option<Hsla>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(MessageGlyph);
ndekoui_gpui::default_new!(MessageGlyph);

impl MessageGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            color: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn color(mut self, color: impl Into<Option<Hsla>>) -> Self {
        self.color = color.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for MessageGlyph {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MessageGlyph {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(theme().primary);
        div()
            .look(cn([glyph(color), self.look]))
            .children(self.children)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageVariant {
    #[default]
    Bubble,
    Plain,
}

impl MessageVariant {
    fn look(self) -> Look {
        match self {
            Self::Bubble => bubble(),
            Self::Plain => Look::new(),
        }
    }
}

pub struct MessageContent {
    key: Key,
    text: Option<SharedString>,
    markdown: bool,
    variant: MessageVariant,
    look: Look,
    children: Vec<AnyElement>,
}

component!(MessageContent);
ndekoui_gpui::default_new!(MessageContent);

impl MessageContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: None,
            markdown: false,
            variant: MessageVariant::default(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn markdown(mut self, markdown: bool) -> Self {
        self.markdown = markdown;
        self
    }

    pub fn variant(mut self, variant: MessageVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for MessageContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MessageContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([content(), self.variant.look(), self.look]);
        let has_text = self.text.is_some();
        let is_markdown_text = self.markdown && has_text;
        if is_markdown_text {
            let text = self.text.unwrap_or_default();
            return div().look(look).child(Markdown::new().text(text));
        }
        div().look(look).children(self.text).children(self.children)
    }
}

#[derive(Clone)]
struct MessageActionHint {
    tooltip: SharedString,
    side: Side,
    look: Look,
}

type ActionHint = TooltipHandle<MessageActionHint>;

/// The one hint of a row, which slides from an action to the next.
struct MessageActionTooltip {
    key: Key,
    action_hint: Option<ActionHint>,
}

component!(MessageActionTooltip);

impl MessageActionTooltip {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            action_hint: None,
        }
    }

    fn action_hint(mut self, action_hint: ActionHint) -> Self {
        self.action_hint = Some(action_hint);
        self
    }
}

impl RenderOnce for MessageActionTooltip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let hint = self
            .action_hint
            .and_then(|action_hint| action_hint.payload());
        let content = TooltipContent::new().glide(true);
        let Some(hint) = hint else {
            return content;
        };
        content.side(hint.side).look(hint.look).child(hint.tooltip)
    }
}

pub struct MessageActions {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(MessageActions);
ndekoui_gpui::default_new!(MessageActions);

impl MessageActions {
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

impl ParentElement for MessageActions {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MessageActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let action_hint = use_tooltip_handle::<MessageActionHint>(window, cx);
        let row = div()
            .look(cn([actions(), self.look]))
            .children(self.children);
        let tooltip = Tooltip::new()
            .handle(TooltipStore::from(action_hint))
            .child(MessageActionTooltip::new().action_hint(action_hint));
        let provider = TooltipProvider::new().child(row).child(tooltip);
        provide(action_hint, provider)
    }
}

pub struct MessageAction {
    key: Key,
    tooltip: SharedString,
    side: Side,
    look: Look,
    trigger_look: Look,
    aria_label: Option<SharedString>,
    disabled: bool,
    on_click: Option<Callback<ClickEvent>>,
    children: Vec<AnyElement>,
}

component!(MessageAction);
ndekoui_gpui::default_new!(MessageAction);

impl MessageAction {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tooltip: SharedString::default(),
            side: Side::Top,
            look: Look::new(),
            trigger_look: Look::new(),
            aria_label: None,
            disabled: false,
            on_click: None,
            children: Vec::new(),
        }
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn trigger_look(mut self, trigger_look: Look) -> Self {
        self.trigger_look = trigger_look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl ParentElement for MessageAction {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MessageAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut trigger = TooltipTrigger::new()
            .button_disabled(self.disabled)
            .look(self.trigger_look)
            .children(self.children);
        if let Some(label) = self.aria_label {
            trigger = trigger.aria_label(label);
        }
        if let Some(on_click) = self.on_click {
            trigger = trigger.on_click(move |event| on_click.call(event));
        }
        if let Some(action_hint) = try_use_context::<ActionHint>(window, cx) {
            let hint = MessageActionHint {
                tooltip: self.tooltip,
                side: self.side,
                look: self.look,
            };
            return trigger
                .handle(TooltipStore::from(action_hint))
                .payload(TooltipPayload::new(hint))
                .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                .into_any_element();
        }
        let content = TooltipContent::new()
            .side(self.side)
            .look(self.look)
            .child(self.tooltip);
        Tooltip::new()
            .child(trigger)
            .child(content)
            .into_any_element()
    }
}

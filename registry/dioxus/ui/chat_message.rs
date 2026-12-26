#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipStore, TooltipTrigger, use_tooltip_handle,
};

const ROW: &str = "flex gap-3";

const AVATAR: &str = "size-8 shrink-0";

const GLYPH: &str =
    "gem-plate inline-flex size-8 shrink-0 items-center justify-center rounded-full [&_svg]:size-4";

const DEFAULT_GLYPH_COLOR: &str = "var(--primary)";

const CONTENT: &str = "text-foreground min-w-0 text-sm leading-relaxed break-words";

const BUBBLE: &str = "rounded-xl bg-foreground/[0.05] px-3.5 py-2 dark:bg-foreground/[0.07]";

const PLAIN_TEXT: &str = "whitespace-pre-wrap";

const ACTIONS: &str = "text-muted-foreground flex items-center gap-0.5";

fn classes_of(base: &str, caller_class: Option<String>) -> String {
    let caller_classes = caller_class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

#[component]
pub fn Message(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(ROW, class);

    rsx! {
        div { "data-slot": "message", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn MessageAvatar(
    #[props(into)] alt: String,
    #[props(into)] fallback: Option<String>,
    #[props(into)] src: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let classes = classes_of(AVATAR, class);
    let image_alt = alt.clone();

    rsx! {
        Avatar { seed: alt, class: classes,
            if let Some(src) = src {
                AvatarImage { src, alt: image_alt }
            }
            if let Some(fallback) = fallback {
                AvatarFallback { {fallback} }
            }
        }
    }
}

#[component]
pub fn MessageGlyph(
    #[props(into, default = DEFAULT_GLYPH_COLOR.to_string())] color: String,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(GLYPH, class);
    let plate_style = format!("--gem:{color}");

    rsx! {
        span {
            "data-slot": "message-glyph",
            "aria-hidden": "true",
            style: plate_style,
            class: classes,
            ..attributes,
            {children}
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageVariant {
    #[default]
    Bubble,
    Plain,
}

impl MessageVariant {
    fn classes(self) -> &'static str {
        match self {
            Self::Bubble => BUBBLE,
            Self::Plain => "",
        }
    }
}

#[component]
pub fn MessageContent(
    #[props(into)] text: Option<String>,
    #[props(default)] markdown: bool,
    #[props(default)] variant: MessageVariant,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let class_names = cn(&[CONTENT, variant.classes(), &caller_classes]);
    let has_text = text.is_some();
    let is_markdown_text = markdown && has_text;
    if is_markdown_text {
        let markdown_text = text.unwrap_or_default();
        return rsx! {
            div {
                "data-slot": "message-content",
                class: class_names,
                ..attributes,
                Markdown { text: markdown_text }
            }
        };
    }
    let plain_classes = cn(&[PLAIN_TEXT, &class_names]);

    rsx! {
        div { "data-slot": "message-content", class: plain_classes, ..attributes,
            if let Some(text) = text {
                {text}
            }
            {children}
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct MessageActionHint {
    tooltip: String,
    side: Side,
    class: Option<String>,
}

fn hint_side_of(hint: Option<&MessageActionHint>) -> Side {
    let Some(hint) = hint else {
        return Side::Top;
    };
    hint.side
}

fn hint_class_of(hint: Option<MessageActionHint>) -> Option<String> {
    let hint = hint?;
    hint.class
}

fn hint_tooltip_of(hint: Option<MessageActionHint>) -> Option<String> {
    let hint = hint?;
    Some(hint.tooltip)
}

#[component]
fn MessageActionTooltip(action_hint: TooltipHandle<MessageActionHint>) -> Element {
    let hint = action_hint.payload();
    let side = hint_side_of(hint.as_ref());
    let class = hint_class_of(hint.clone());
    let tooltip = hint_tooltip_of(hint);

    rsx! {
        TooltipContent { glide: true, side, class, {tooltip} }
    }
}

#[component]
pub fn MessageActions(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let action_hint = use_tooltip_handle::<MessageActionHint>();
    use_context_provider(|| action_hint);
    let classes = classes_of(ACTIONS, class);

    rsx! {
        TooltipProvider {
            div { "data-slot": "message-actions", class: classes, ..attributes, {children} }
            Tooltip { handle: TooltipStore::from(action_hint),
                MessageActionTooltip { action_hint }
            }
        }
    }
}

#[component]
pub fn MessageAction(
    #[props(into)] tooltip: String,
    #[props(default = Side::Top)] side: Side,
    #[props(into)] class: Option<String>,
    #[props(into)] trigger_class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let row_hint = try_use_context::<TooltipHandle<MessageActionHint>>();
    if let Some(action_hint) = row_hint {
        let hint = MessageActionHint {
            tooltip,
            side,
            class,
        };
        let payload = TooltipPayload::new(hint);
        return rsx! {
            TooltipTrigger {
                handle: TooltipStore::from(action_hint),
                payload,
                close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
                class: trigger_class,
                attributes,
                {children}
            }
        };
    }

    rsx! {
        Tooltip {
            TooltipTrigger { class: trigger_class, attributes, {children} }
            TooltipContent { side, class, {tooltip} }
        }
    }
}

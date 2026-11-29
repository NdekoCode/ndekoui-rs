// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A chat message: the row, the sender's avatar or glyph, the bubble or
//! plain text, and a row of actions whose tooltips glide from one action to
//! the next.
#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipTrigger, use_tooltip_handle,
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

/// One message: its avatar or glyph beside its content.
#[component]
pub fn Message(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || classes_of(ROW, class.get());

    view! {
        <div data-slot="message" class=classes>
            {children()}
        </div>
    }
}

/// The sender's avatar. Without a picture it is a gradient drawn from `alt`.
#[component]
pub fn MessageAvatar(
    /// The name of the sender.
    #[prop(into)]
    alt: String,
    /// Initials to show in place of the gradient.
    #[prop(into, optional)]
    fallback: Option<String>,
    #[prop(into, optional)] src: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = Signal::derive(move || classes_of(AVATAR, class.get()));
    let image_alt = alt.clone();
    let image = src.map(|src| view! { <AvatarImage src=src attr:alt=image_alt /> });
    let initials = fallback.map(|fallback| {
        view! { <AvatarFallback>{fallback.clone()}</AvatarFallback> }
    });

    view! {
        <Avatar seed=alt class=classes>
            {image}
            {initials}
        </Avatar>
    }
}

/// A round plate of colour behind an icon, standing for the assistant.
#[component]
pub fn MessageGlyph(
    /// The hue of the plate; any CSS colour or token.
    #[prop(into, default = DEFAULT_GLYPH_COLOR.to_string())]
    color: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || classes_of(GLYPH, class.get());
    let plate_style = format!("--gem:{color}");

    view! {
        <span data-slot="message-glyph" aria-hidden="true" style=plate_style class=classes>
            {children()}
        </span>
    }
}

/// How a message's content is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageVariant {
    /// On a soft rounded surface.
    #[default]
    Bubble,
    /// As plain text.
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

/// The message's text or other content. `text` is React's string child:
/// with `markdown`, it is read as markdown; otherwise its line breaks are
/// kept. Without `text`, `children` are drawn as they are.
#[component]
pub fn MessageContent(
    #[prop(into, optional)] text: Option<String>,
    /// Reads `text` as markdown.
    #[prop(optional)]
    markdown: bool,
    #[prop(optional)] variant: MessageVariant,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class_names = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTENT, variant.classes(), &caller_classes])
    };
    let has_text = text.is_some();
    let is_markdown_text = markdown && has_text;
    if is_markdown_text {
        let markdown_text = text.unwrap_or_default();
        return view! {
            <div data-slot="message-content" class=class_names>
                <Markdown text=markdown_text />
            </div>
        }
        .into_any();
    }
    let plain_classes = move || {
        let class_names = class_names();
        cn(&[PLAIN_TEXT, &class_names])
    };
    let body = children.map(|children| children());

    view! {
        <div data-slot="message-content" class=plain_classes>
            {text}
            {body}
        </div>
    }
    .into_any()
}

/// What an action's tooltip shows, shared by the actions of a row.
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

/// The tooltip of a row of actions, showing the hint of the action under
/// the pointer.
#[component]
fn MessageActionTooltip(action_hint: TooltipHandle<MessageActionHint>) -> impl IntoView {
    let side = Signal::derive(move || {
        let hint = action_hint.payload();
        hint_side_of(hint.as_ref())
    });
    let class = Signal::derive(move || {
        let hint = action_hint.payload();
        hint_class_of(hint)
    });
    let tooltip = move || {
        let hint = action_hint.payload();
        hint_tooltip_of(hint)
    };

    view! {
        <TooltipContent glide=true side=side class=class>
            {tooltip}
        </TooltipContent>
    }
}

/// A row of actions under a message. One tooltip serves them all and
/// glides from one action to the next.
#[component]
pub fn MessageActions(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let action_hint = use_tooltip_handle::<MessageActionHint>();
    let classes = move || classes_of(ACTIONS, class.get());

    view! {
        <TooltipProvider>
            <div data-slot="message-actions" class=classes>
                <Provider value=action_hint>{children()}</Provider>
            </div>
            <Tooltip handle=action_hint>
                <MessageActionTooltip action_hint=action_hint />
            </Tooltip>
        </TooltipProvider>
    }
}

/// An action with a tooltip that says what it does. The action is a
/// button, as React's `render={children}` draws its `Button`:
/// `trigger_class` gives it a button's look and `label` its accessible
/// name. In `MessageActions` it shares the row's gliding tooltip; alone it
/// keeps its own.
#[component]
pub fn MessageAction(
    /// What the tooltip says.
    #[prop(into)]
    tooltip: String,
    #[prop(optional, default = Side::Top)] side: Side,
    /// The tooltip's classes.
    #[prop(into, optional)]
    class: Option<String>,
    /// The classes of the action's button, such as a button's look.
    #[prop(into, optional)]
    trigger_class: MaybeProp<String>,
    /// The button's accessible name, its `aria-label`.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let row_hint = use_context::<TooltipHandle<MessageActionHint>>();
    if let Some(action_hint) = row_hint {
        let hint = MessageActionHint {
            tooltip,
            side,
            class,
        };
        let payload = TooltipPayload::new(hint);
        return view! {
            <TooltipTrigger
                handle=action_hint
                payload=payload
                close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                class=trigger_class
                attr:aria-label=move || label.get()
            >
                {children()}
            </TooltipTrigger>
        }
        .into_any();
    }

    // Outside `MessageActions` there is no row to glide along, so the action keeps its own tooltip.
    view! {
        <Tooltip>
            <TooltipTrigger class=trigger_class attr:aria-label=move || label.get()>
                {children()}
            </TooltipTrigger>
            <TooltipContent side=side class=class>
                {tooltip.clone()}
            </TooltipContent>
        </Tooltip>
    }
    .into_any()
}

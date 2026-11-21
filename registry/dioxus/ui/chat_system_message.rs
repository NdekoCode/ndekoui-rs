// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleAlertIcon, InfoIcon, TriangleAlertIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ROOT: &str = "flex items-center gap-3 rounded-xl py-2 ps-3 pe-2 text-[13px] leading-normal";

const ICON_FRAME: &str = "flex h-[1lh] shrink-0 items-center self-start [&_svg]:size-4";

const BODY: &str = "min-w-0 flex-1";

/// What a system message says: an action to take, an error or a warning.
#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SystemMessageVariant {
    #[default]
    Action,
    Error,
    Warning,
}

impl SystemMessageVariant {
    /// The value of the message's `data-variant`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Action => "action",
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }

    fn filled(self) -> &'static str {
        match self {
            Self::Action => "bg-foreground/[0.04] text-foreground dark:bg-foreground/[0.06]",
            Self::Error => "bg-destructive/10 text-destructive-ink",
            Self::Warning => "bg-warning/10 text-warning-foreground",
        }
    }

    fn outlined(self) -> &'static str {
        match self {
            Self::Action => "text-foreground hairline-ring ring-border",
            Self::Error => "text-destructive-ink hairline-ring ring-destructive/35",
            Self::Warning => "text-warning-foreground hairline-ring ring-warning/40",
        }
    }

    fn icon_color(self) -> &'static str {
        match self {
            Self::Action => "text-muted-foreground",
            Self::Error => "",
            Self::Warning => "",
        }
    }

    fn surface(self, fill: bool) -> &'static str {
        if fill {
            return self.filled();
        }
        self.outlined()
    }
}

/// How the message's button looks: `Solid` draws the primary button.
#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SystemMessageCtaVariant {
    #[default]
    Solid,
    Outline,
    Ghost,
}

impl SystemMessageCtaVariant {
    fn button_variant(self) -> ButtonVariant {
        match self {
            Self::Solid => ButtonVariant::Default,
            Self::Outline => ButtonVariant::Outline,
            Self::Ghost => ButtonVariant::Ghost,
        }
    }
}

/// The button at the end of a message.
#[derive(Clone, PartialEq)]
pub struct SystemMessageCta {
    pub label: String,
    pub on_click: Option<EventHandler<()>>,
    pub variant: SystemMessageCtaVariant,
}

fn default_icon_of(variant: SystemMessageVariant) -> Element {
    match variant {
        SystemMessageVariant::Action => rsx! {
            InfoIcon {}
        },
        SystemMessageVariant::Error => rsx! {
            CircleAlertIcon {}
        },
        SystemMessageVariant::Warning => rsx! {
            TriangleAlertIcon {}
        },
    }
}

fn cta_button_of(cta: SystemMessageCta) -> Element {
    let button_variant = cta.variant.button_variant();
    let on_click = cta.on_click;
    let run_click = move |_| {
        let Some(on_click) = on_click else {
            return;
        };
        on_click.call(());
    };

    rsx! {
        Button {
            r#type: "button",
            size: ButtonSize::Sm,
            variant: button_variant,
            onclick: run_click,
            {cta.label}
        }
    }
}

/// A line from the app in a conversation, such as a lost connection or a
/// reply that failed, with its icon and an optional button. Its other
/// attributes land on the root.
#[component]
pub fn SystemMessage(
    #[props(default)] variant: SystemMessageVariant,
    /// Fills the message instead of outlining it.
    #[props(default)]
    fill: bool,
    /// An icon in place of the variant's own.
    icon: Option<Element>,
    #[props(default)] is_icon_hidden: bool,
    cta: Option<SystemMessageCta>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let surface = variant.surface(fill);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, surface, &caller_classes]);
    let icon_color = variant.icon_color();
    let icon_classes = cn(&[ICON_FRAME, icon_color]);
    let shown_icon = icon.unwrap_or_else(|| default_icon_of(variant));
    let has_icon = !is_icon_hidden;
    let cta_button = cta.map(cta_button_of);

    rsx! {
        div {
            "data-slot": "system-message",
            "data-variant": variant.as_str(),
            class: classes,
            ..attributes,
            if has_icon {
                span { "aria-hidden": "true", class: icon_classes, {shown_icon} }
            }
            div { class: BODY, {children} }
            {cta_button}
        }
    }
}

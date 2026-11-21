// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleAlertIcon, InfoIcon, TriangleAlertIcon};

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
#[derive(Clone)]
pub struct SystemMessageCta {
    pub label: String,
    pub on_click: Option<Callback<()>>,
    pub variant: SystemMessageCtaVariant,
}

fn default_icon_of(variant: SystemMessageVariant) -> AnyView {
    match variant {
        SystemMessageVariant::Action => view! { <InfoIcon /> }.into_any(),
        SystemMessageVariant::Error => view! { <CircleAlertIcon /> }.into_any(),
        SystemMessageVariant::Warning => view! { <TriangleAlertIcon /> }.into_any(),
    }
}

fn cta_button_of(cta: SystemMessageCta) -> impl IntoView {
    let button_variant = cta.variant.button_variant();
    let on_click = cta.on_click;
    let run_click = move |_| {
        let Some(on_click) = on_click else {
            return;
        };
        on_click.run(());
    };

    view! {
        <Button r#type="button" size=ButtonSize::Sm variant=button_variant on_click=run_click>
            {cta.label}
        </Button>
    }
}

/// A line from the app in a conversation, such as a lost connection or a
/// reply that failed, with its icon and an optional button. Attributes
/// added with `attr:` land on the root.
#[component]
pub fn SystemMessage(
    #[prop(into, optional)] variant: Signal<SystemMessageVariant>,
    /// Fills the message instead of outlining it.
    #[prop(into, optional)]
    fill: Signal<bool>,
    /// An icon in place of the variant's own.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    #[prop(into, optional)] is_icon_hidden: Signal<bool>,
    #[prop(into, optional)] cta: MaybeProp<SystemMessageCta>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let shown_variant = variant.get();
        let is_filled = fill.get();
        let surface = shown_variant.surface(is_filled);
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, surface, &caller_classes])
    };
    let variant_name = move || {
        let shown_variant = variant.get();
        shown_variant.as_str()
    };
    let icon_classes = move || {
        let shown_variant = variant.get();
        let color = shown_variant.icon_color();
        cn(&[ICON_FRAME, color])
    };
    let shown_icon = move || {
        let Some(icon) = &icon else {
            let shown_variant = variant.get();
            return default_icon_of(shown_variant);
        };
        icon.run()
    };
    let has_icon = move || !is_icon_hidden.get();
    let cta_button = move || {
        let shown_cta = cta.get();
        shown_cta.map(cta_button_of)
    };

    view! {
        <div data-slot="system-message" data-variant=variant_name class=classes>
            <Show when=has_icon>
                <span aria-hidden="true" class=icon_classes>
                    {shown_icon.clone()}
                </span>
            </Show>
            <div class=BODY>{children()}</div>
            {cta_button}
        </div>
    }
}

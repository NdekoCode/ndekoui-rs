use dioxus::prelude::*;
use ndekoui_dioxus::cn;
pub use ndekoui_dioxus::dialog::DescriptionElement;
pub use ndekoui_dioxus::dialog::InteractionType;
use ndekoui_dioxus::dialog::{
    DialogBackdrop, DialogClose as DialogClosePrimitive,
    DialogDescription as DialogDescriptionPrimitive, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle as DialogTitlePrimitive, DialogTrigger as DialogTriggerPrimitive,
};
pub use ndekoui_dioxus::focus_trap::InitialFocusTarget;
use ndekoui_dioxus::icons::XIcon;

use crate::components::lib::recipes::OVERLAY_BACKDROP;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const DIALOG_POPUP: &str = concat!(
    "fixed left-1/2 top-1/2 z-50 max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-lg -translate-x-1/2 -translate-y-1/2 overflow-x-hidden overflow-y-auto ",
    "rounded-2xl bg-card p-6 text-card-foreground outline-none hairline-ring ring-border shadow-xl shadow-black/8 ",
    "transition-[opacity,scale] duration-200 ease-(--ease-out-strong) data-ending-style:duration-150 ",
    "data-starting-style:scale-95 data-starting-style:opacity-0 data-ending-style:scale-95 data-ending-style:opacity-0 ",
    "data-instant:transition-none",
);
const DIALOG_BODY: &str = "flex flex-col gap-4";
const BACKDROP_INSTANT: &str = "data-instant:transition-none";
const CLOSE_BUTTON: &str = "text-muted-foreground absolute top-3 right-3";
const HEADER: &str = "flex flex-col gap-1.5 pr-8 text-left";
const FOOTER: &str = "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end";
const TITLE: &str = "text-lg leading-tight font-semibold text-balance";
const DESCRIPTION: &str = "text-muted-foreground text-[13px]";

fn instant_attribute(instant: bool) -> Option<&'static str> {
    instant.then_some("true")
}

#[component]
pub fn Dialog(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    rsx! {
        DialogRoot { open, default_open, on_open_change, {children} }
    }
}

#[component]
pub fn DialogTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        DialogTriggerPrimitive {
            class,
            disabled,
            "data-slot": "dialog-trigger",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn DialogClose(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        DialogClosePrimitive {
            class,
            disabled,
            onclick,
            "data-slot": "dialog-close",
            attributes,
            {children}
        }
    }
}

#[component]
fn DialogBody(animate_size: bool, class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DIALOG_BODY, &caller_classes]);
    if animate_size {
        return rsx! {
            AnimatedSize { content_class: classes, {children} }
        };
    }
    rsx! {
        div { class: classes, {children} }
    }
}

#[component]
pub fn DialogContent(
    #[props(into)] class: Option<String>,
    #[props(into)] content_class: Option<String>,
    #[props(default = true)] show_close_button: bool,
    #[props(into, default = "Close".to_string())] close_label: String,
    #[props(default = true)] animate_size: bool,
    #[props(default)] instant: bool,
    initial_focus: Option<Callback<Option<InteractionType>, InitialFocusTarget>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let popup_class = cn(&[DIALOG_POPUP, &caller_classes]);
    let backdrop_class = cn(&[OVERLAY_BACKDROP, BACKDROP_INSTANT]);
    let close_variant = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let close_class = cn(&[&close_variant, CLOSE_BUTTON]);
    let data_instant = instant_attribute(instant);
    rsx! {
        DialogPortal {
            DialogBackdrop {
                class: backdrop_class,
                "data-slot": "dialog-backdrop",
                "data-instant": data_instant,
            }
            DialogPopup {
                class: popup_class,
                initial_focus,
                "data-slot": "dialog-content",
                "data-instant": data_instant,
                attributes,
                DialogBody { animate_size, class: content_class, {children} }
                if show_close_button {
                    DialogClosePrimitive { class: close_class, "data-slot": "button",
                        XIcon {}
                        span { class: "sr-only", {close_label} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DialogHeader(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HEADER, &caller_classes]);
    rsx! {
        div { "data-slot": "dialog-header", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn DialogFooter(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FOOTER, &caller_classes]);
    rsx! {
        div { "data-slot": "dialog-footer", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn DialogTitle(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        DialogTitlePrimitive { class: classes, "data-slot": "dialog-title", attributes, {children} }
    }
}

#[component]
pub fn DialogDescription(
    #[props(into)] class: Option<String>,
    #[props(default)] element: DescriptionElement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_classes]);
    rsx! {
        DialogDescriptionPrimitive {
            class: classes,
            element,
            "data-slot": "dialog-description",
            attributes,
            {children}
        }
    }
}

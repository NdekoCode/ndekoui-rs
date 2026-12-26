use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dialog::{
    AlertDialogRoot, DialogBackdrop, DialogClose, DialogDescription, DialogPopup, DialogPortal,
    DialogTitle, DialogTrigger,
};

use crate::components::lib::recipes::OVERLAY_BACKDROP;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const ALERT_POPUP: &str = concat!(
    "fixed left-1/2 top-1/2 z-50 flex w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 flex-col gap-4 ",
    "rounded-2xl bg-card p-6 text-card-foreground outline-none hairline-ring ring-border shadow-xl shadow-black/8 ",
    "transition-[opacity,scale] duration-200 ease-(--ease-out-strong) data-ending-style:duration-150 data-starting-style:scale-95 data-starting-style:opacity-0 data-ending-style:scale-95 data-ending-style:opacity-0",
);
const HEADER: &str = "flex flex-col gap-1.5";
const FOOTER: &str = "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end";
const TITLE: &str = "text-lg leading-tight font-semibold text-balance";
const DESCRIPTION: &str = "text-muted-foreground text-[13px]";

#[component]
pub fn AlertDialog(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    rsx! {
        AlertDialogRoot { open, default_open, on_open_change, {children} }
    }
}

#[component]
pub fn AlertDialogTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        DialogTrigger {
            class,
            disabled,
            "data-slot": "alert-dialog-trigger",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn AlertDialogContent(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ALERT_POPUP, &caller_classes]);
    rsx! {
        DialogPortal {
            DialogBackdrop { class: OVERLAY_BACKDROP }
            DialogPopup {
                class: classes,
                "data-slot": "alert-dialog-content",
                attributes,
                {children}
            }
        }
    }
}

#[component]
pub fn AlertDialogHeader(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HEADER, &caller_classes]);
    rsx! {
        div { "data-slot": "alert-dialog-header", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn AlertDialogFooter(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FOOTER, &caller_classes]);
    rsx! {
        div { "data-slot": "alert-dialog-footer", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn AlertDialogTitle(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        DialogTitle {
            class: classes,
            "data-slot": "alert-dialog-title",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn AlertDialogDescription(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_classes]);
    rsx! {
        DialogDescription {
            class: classes,
            "data-slot": "alert-dialog-description",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn AlertDialogAction(
    #[props(default)] variant: ButtonVariant,
    #[props(default = ButtonSize::Lg)] size: ButtonSize,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let variant_classes = button_variants(variant, size);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&variant_classes, &caller_classes]);
    rsx! {
        DialogClose {
            class: classes,
            disabled,
            onclick,
            "data-slot": "alert-dialog-action",
            {children}
        }
    }
}

#[component]
pub fn AlertDialogCancel(
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default = ButtonSize::Lg)] size: ButtonSize,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let variant_classes = button_variants(variant, size);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&variant_classes, &caller_classes]);
    rsx! {
        DialogClose {
            class: classes,
            disabled,
            onclick,
            "data-slot": "alert-dialog-cancel",
            {children}
        }
    }
}

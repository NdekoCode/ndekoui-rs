#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dialog::{
    DialogBackdrop, DialogClose as DialogClosePrimitive,
    DialogDescription as DialogDescriptionPrimitive, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle as DialogTitlePrimitive, DialogTrigger as DialogTriggerPrimitive,
};
use ndekoui_dioxus::icons::XIcon;

use crate::components::lib::recipes::OVERLAY_BACKDROP;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const SHEET_POPUP: &str = concat!(
    "bg-card text-card-foreground hairline-ring ring-border fixed z-50 flex flex-col gap-4 overflow-y-auto rounded-2xl p-6 shadow-xl shadow-black/8 outline-none ",
    "transition-[translate,opacity] duration-300 ease-(--ease-drawer) data-ending-style:duration-200",
);
const SIDE_RIGHT: &str = "inset-y-2 right-2 w-[calc(100%-1rem)] max-w-sm data-starting-style:translate-x-[calc(100%+1rem)] data-ending-style:translate-x-[calc(100%+1rem)]";
const SIDE_LEFT: &str = "inset-y-2 left-2 w-[calc(100%-1rem)] max-w-sm data-starting-style:-translate-x-[calc(100%+1rem)] data-ending-style:-translate-x-[calc(100%+1rem)]";
const SIDE_TOP: &str = "inset-x-2 top-2 max-h-[90dvh] data-starting-style:-translate-y-[calc(100%+1rem)] data-ending-style:-translate-y-[calc(100%+1rem)]";
const SIDE_BOTTOM: &str = "inset-x-2 bottom-2 max-h-[90dvh] pb-[max(1.5rem,env(safe-area-inset-bottom))] data-starting-style:translate-y-[calc(100%+1rem)] data-ending-style:translate-y-[calc(100%+1rem)]";
const CLOSE_BUTTON: &str = "text-muted-foreground absolute top-3 right-3";
const HEADER: &str = "flex flex-col gap-1.5 pr-8";
const FOOTER: &str = "mt-auto flex flex-col gap-2";
const TITLE: &str = "text-lg leading-tight font-semibold";
const DESCRIPTION: &str = "text-muted-foreground text-[13px]";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

impl SheetSide {
    pub fn as_str(self) -> &'static str {
        match self {
            SheetSide::Right => "right",
            SheetSide::Left => "left",
            SheetSide::Top => "top",
            SheetSide::Bottom => "bottom",
        }
    }

    fn class(self) -> &'static str {
        match self {
            SheetSide::Right => SIDE_RIGHT,
            SheetSide::Left => SIDE_LEFT,
            SheetSide::Top => SIDE_TOP,
            SheetSide::Bottom => SIDE_BOTTOM,
        }
    }
}

#[component]
pub fn Sheet(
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
pub fn SheetTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        DialogTriggerPrimitive {
            class,
            disabled,
            "data-slot": "sheet-trigger",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn SheetClose(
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
            "data-slot": "sheet-close",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn SheetContent(
    #[props(into)] class: Option<String>,
    #[props(default)] side: SheetSide,
    #[props(default = true)] show_close_button: bool,
    #[props(into, default = "Close".to_string())] close_label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let popup_class = cn(&[SHEET_POPUP, side.class(), &caller_classes]);
    let close_variant = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let close_class = cn(&[&close_variant, CLOSE_BUTTON]);
    rsx! {
        DialogPortal {
            DialogBackdrop { class: OVERLAY_BACKDROP }
            DialogPopup {
                class: popup_class,
                "data-slot": "sheet-content",
                "data-side": side.as_str(),
                attributes,
                {children}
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
pub fn SheetHeader(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HEADER, &caller_classes]);
    rsx! {
        div { "data-slot": "sheet-header", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SheetFooter(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FOOTER, &caller_classes]);
    rsx! {
        div { "data-slot": "sheet-footer", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SheetTitle(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        DialogTitlePrimitive { class: classes, "data-slot": "sheet-title", attributes, {children} }
    }
}

#[component]
pub fn SheetDescription(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_classes]);
    rsx! {
        DialogDescriptionPrimitive {
            class: classes,
            "data-slot": "sheet-description",
            attributes,
            {children}
        }
    }
}

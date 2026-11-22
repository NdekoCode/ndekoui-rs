#![allow(dead_code, reason = "a project uses only some of the parts")]

//! A panel that slides in from an edge of the screen over a dimmed page, as
//! ndekoui's `sheet` draws Base UI's Dialog. A press outside, Escape and its
//! close buttons close it.
//!
//! The trigger and the close buttons take the button's look as classes, as
//! React renders them through a `Button`.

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

/// The edge a sheet slides in from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    /// Along the right edge, the default.
    #[default]
    Right,
    /// Along the left edge.
    Left,
    /// Down from the top edge.
    Top,
    /// Up from the bottom edge.
    Bottom,
}

impl SheetSide {
    /// The value of `data-side`.
    pub fn as_str(self) -> &'static str {
        match self {
            SheetSide::Right => "right",
            SheetSide::Left => "left",
            SheetSide::Top => "top",
            SheetSide::Bottom => "bottom",
        }
    }

    /// The place and the slide of a sheet on this side.
    fn class(self) -> &'static str {
        match self {
            SheetSide::Right => SIDE_RIGHT,
            SheetSide::Left => SIDE_LEFT,
            SheetSide::Top => SIDE_TOP,
            SheetSide::Bottom => SIDE_BOTTOM,
        }
    }
}

/// Groups the parts of a sheet.
#[component]
pub fn Sheet(
    /// Whether the sheet is open, for a sheet the caller controls.
    open: Option<bool>,
    /// Whether the sheet starts open.
    #[props(default)]
    default_open: bool,
    /// Runs when the sheet opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    rsx! {
        DialogRoot { open, default_open, on_open_change, {children} }
    }
}

/// The button that opens the sheet.
#[component]
pub fn SheetTrigger(
    /// The trigger's classes, such as a button's look.
    #[props(into)]
    class: Option<String>,
    /// Whether the trigger is disabled.
    #[props(default)]
    disabled: bool,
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

/// A button that closes the sheet.
#[component]
pub fn SheetClose(
    /// The button's classes, such as a button's look.
    #[props(into)]
    class: Option<String>,
    /// Whether the button is disabled.
    #[props(default)]
    disabled: bool,
    /// Runs on a click, before the sheet closes.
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

/// The sheet, over its backdrop, in a portal, along its side, with a close
/// button in its corner.
#[component]
pub fn SheetContent(
    /// Classes added to the popup's.
    #[props(into)]
    class: Option<String>,
    /// The edge the sheet slides in from.
    #[props(default)]
    side: SheetSide,
    /// Whether the close button shows in the corner.
    #[props(default = true)]
    show_close_button: bool,
    /// The close button's name for screen readers.
    #[props(into, default = "Close".to_string())]
    close_label: String,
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

/// The title and description, stacked, clear of the close button.
#[component]
pub fn SheetHeader(
    /// Classes added to the header's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HEADER, &caller_classes]);
    rsx! {
        div { "data-slot": "sheet-header", class: classes, ..attributes, {children} }
    }
}

/// The buttons, stacked at the bottom of the sheet.
#[component]
pub fn SheetFooter(
    /// Classes added to the footer's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FOOTER, &caller_classes]);
    rsx! {
        div { "data-slot": "sheet-footer", class: classes, ..attributes, {children} }
    }
}

/// The sheet's title, which labels it.
#[component]
pub fn SheetTitle(
    /// Classes added to the title's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        DialogTitlePrimitive { class: classes, "data-slot": "sheet-title", attributes, {children} }
    }
}

/// The sheet's description.
#[component]
pub fn SheetDescription(
    /// Classes added to the description's.
    #[props(into)]
    class: Option<String>,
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

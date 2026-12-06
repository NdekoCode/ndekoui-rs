//! A modal dialog over a dimmed page, as ndekoui's `dialog` draws Base UI's
//! Dialog. A press outside, Escape and its close buttons close it; its
//! height follows its content.
//!
//! The trigger and the close buttons take the button's look as classes, as
//! React renders them through a `Button`.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
/// The element a description is drawn as: `DescriptionElement::Div` is
/// ndekoui's `render={<div />}`.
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

/// The value of `data-instant`, present only on an instant dialog.
fn instant_attribute(instant: bool) -> Option<&'static str> {
    instant.then_some("true")
}

/// Groups the parts of a dialog.
#[component]
pub fn Dialog(
    /// Whether the dialog is open, for a dialog the caller controls.
    open: Option<bool>,
    /// Whether the dialog starts open.
    #[props(default)]
    default_open: bool,
    /// Runs when the dialog opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    rsx! {
        DialogRoot { open, default_open, on_open_change, {children} }
    }
}

/// The button that opens the dialog.
#[component]
pub fn DialogTrigger(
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
            "data-slot": "dialog-trigger",
            attributes,
            {children}
        }
    }
}

/// A button that closes the dialog.
#[component]
pub fn DialogClose(
    /// The button's classes, such as a button's look.
    #[props(into)]
    class: Option<String>,
    /// Whether the button is disabled.
    #[props(default)]
    disabled: bool,
    /// Runs on a click, before the dialog closes.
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

/// The body that holds the dialog's children, animating its height unless
/// `animate_size` is off.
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

/// The dialog, over its backdrop, in a portal, with a close button in its
/// corner.
#[component]
pub fn DialogContent(
    /// Classes added to the popup's.
    #[props(into)]
    class: Option<String>,
    /// Classes of the body that holds the children: its layout and gap.
    #[props(into)]
    content_class: Option<String>,
    /// Whether the close button shows in the corner.
    #[props(default = true)]
    show_close_button: bool,
    /// The close button's name for screen readers.
    #[props(into, default = "Close".to_string())]
    close_label: String,
    /// Animates the dialog's height when its content changes.
    #[props(default = true)]
    animate_size: bool,
    /// Opens and closes without motion, for a layer opened many times a day
    /// from the keyboard.
    #[props(default)]
    instant: bool,
    /// Chooses where the focus goes as the dialog opens, from what opened
    /// it; else the dialog's default.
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

/// The title and description, stacked.
#[component]
pub fn DialogHeader(
    /// Classes added to the header's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HEADER, &caller_classes]);
    rsx! {
        div { "data-slot": "dialog-header", class: classes, ..attributes, {children} }
    }
}

/// The buttons, in a row from the small breakpoint on.
#[component]
pub fn DialogFooter(
    /// Classes added to the footer's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FOOTER, &caller_classes]);
    rsx! {
        div { "data-slot": "dialog-footer", class: classes, ..attributes, {children} }
    }
}

/// The dialog's title, which labels it.
#[component]
pub fn DialogTitle(
    /// Classes added to the title's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        DialogTitlePrimitive { class: classes, "data-slot": "dialog-title", attributes, {children} }
    }
}

/// The dialog's description.
#[component]
pub fn DialogDescription(
    /// Classes added to the description's.
    #[props(into)]
    class: Option<String>,
    /// The element the description is drawn as, a `<p>` by default.
    #[props(default)]
    element: DescriptionElement,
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

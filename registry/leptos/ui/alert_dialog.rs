//! A modal dialog that asks the person to confirm or cancel an action, as
//! ndekoui's `alert-dialog` draws Base UI's AlertDialog. A press outside
//! never closes it; its two buttons and Escape do.
//!
//! The trigger and the two buttons take the button's look as classes, as
//! React renders them through a `Button`.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::dialog::{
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

/// Groups the parts of an alert dialog.
#[component]
pub fn AlertDialog(
    /// Whether the dialog is open, for a dialog the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the dialog starts open.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the dialog opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    view! {
        <AlertDialogRoot open=open default_open=default_open nostrip:on_open_change=on_open_change>
            {children()}
        </AlertDialogRoot>
    }
}

/// The button that opens the dialog.
#[component]
pub fn AlertDialogTrigger(
    /// The trigger's classes, such as a button's look.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the trigger is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogTrigger class=class disabled=disabled attr:data-slot="alert-dialog-trigger">
            {children()}
        </DialogTrigger>
    }
}

/// The dialog, over its backdrop, in a portal.
#[component]
pub fn AlertDialogContent(
    /// Classes added to the popup's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let popup_class = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ALERT_POPUP, &caller_classes])
    });
    view! {
        <DialogPortal>
            <DialogBackdrop class=OVERLAY_BACKDROP />
            <DialogPopup
                class=popup_class
                children=children.clone()
                attr:data-slot="alert-dialog-content"
            />
        </DialogPortal>
    }
}

/// The title and description, stacked.
#[component]
pub fn AlertDialogHeader(
    /// Classes added to the header's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[HEADER, &caller_classes])
    };
    view! {
        <div data-slot="alert-dialog-header" class=classes>
            {children()}
        </div>
    }
}

/// The buttons, in a row from the small breakpoint on.
#[component]
pub fn AlertDialogFooter(
    /// Classes added to the footer's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[FOOTER, &caller_classes])
    };
    view! {
        <div data-slot="alert-dialog-footer" class=classes>
            {children()}
        </div>
    }
}

/// The dialog's title, which labels it.
#[component]
pub fn AlertDialogTitle(
    /// Classes added to the title's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TITLE, &caller_classes])
    });
    view! {
        <DialogTitle class=classes attr:data-slot="alert-dialog-title">
            {children()}
        </DialogTitle>
    }
}

/// The dialog's description.
#[component]
pub fn AlertDialogDescription(
    /// Classes added to the description's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    });
    view! {
        <DialogDescription class=classes attr:data-slot="alert-dialog-description">
            {children()}
        </DialogDescription>
    }
}

/// The button that confirms, then closes the dialog.
#[component]
pub fn AlertDialogAction(
    /// The button's look.
    #[prop(into, optional)]
    variant: Signal<ButtonVariant>,
    /// The button's size.
    #[prop(into, optional, default = Signal::stored(ButtonSize::Lg))]
    size: Signal<ButtonSize>,
    /// Classes added to the button's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Runs on a click, before the dialog closes.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let variant_classes = button_variants(variant.get(), size.get());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[&variant_classes, &caller_classes])
    });
    view! {
        <DialogClose
            class=classes
            disabled=disabled
            nostrip:on_click=on_click
            attr:data-slot="alert-dialog-action"
        >
            {children()}
        </DialogClose>
    }
}

/// The button that cancels, then closes the dialog.
#[component]
pub fn AlertDialogCancel(
    /// The button's look.
    #[prop(into, optional, default = Signal::stored(ButtonVariant::Outline))]
    variant: Signal<ButtonVariant>,
    /// The button's size.
    #[prop(into, optional, default = Signal::stored(ButtonSize::Lg))]
    size: Signal<ButtonSize>,
    /// Classes added to the button's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Runs on a click, before the dialog closes.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let variant_classes = button_variants(variant.get(), size.get());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[&variant_classes, &caller_classes])
    });
    view! {
        <DialogClose
            class=classes
            disabled=disabled
            nostrip:on_click=on_click
            attr:data-slot="alert-dialog-cancel"
        >
            {children()}
        </DialogClose>
    }
}

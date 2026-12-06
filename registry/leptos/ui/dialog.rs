//! A modal dialog over a dimmed page, as ndekoui's `dialog` draws Base UI's
//! Dialog. A press outside, Escape and its close buttons close it; its
//! height follows its content.
//!
//! The trigger and the close buttons take the button's look as classes, as
//! React renders them through a `Button`.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
/// The element a description is drawn as: `DescriptionElement::Div` is
/// ndekoui's `render={<div />}`.
pub use ndekoui_leptos::dialog::DescriptionElement;
pub use ndekoui_leptos::dialog::InteractionType;
use ndekoui_leptos::dialog::{
    DialogBackdrop, DialogClose as DialogClosePrimitive,
    DialogDescription as DialogDescriptionPrimitive, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle as DialogTitlePrimitive, DialogTrigger as DialogTriggerPrimitive,
};
pub use ndekoui_leptos::focus_trap::InitialFocusTarget;
use ndekoui_leptos::icons::XIcon;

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
        <DialogRoot open=open default_open=default_open nostrip:on_open_change=on_open_change>
            {children()}
        </DialogRoot>
    }
}

/// The button that opens the dialog.
#[component]
pub fn DialogTrigger(
    /// The trigger's classes, such as a button's look.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the trigger is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogTriggerPrimitive class=class disabled=disabled attr:data-slot="dialog-trigger">
            {children()}
        </DialogTriggerPrimitive>
    }
}

/// A button that closes the dialog.
#[component]
pub fn DialogClose(
    /// The button's classes, such as a button's look.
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
    view! {
        <DialogClosePrimitive
            class=class
            disabled=disabled
            nostrip:on_click=on_click
            attr:data-slot="dialog-close"
        >
            {children()}
        </DialogClosePrimitive>
    }
}

/// The body that holds the dialog's children, animating its height unless
/// `animate_size` is off.
#[component]
fn DialogBody(animate_size: bool, class: MaybeProp<String>, children: Children) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DIALOG_BODY, &caller_classes])
    });
    if animate_size {
        return view! { <AnimatedSize content_class=classes>{children()}</AnimatedSize> }
            .into_any();
    }
    view! { <div class=classes>{children()}</div> }.into_any()
}

/// The dialog, over its backdrop, in a portal, with a close button in its
/// corner.
#[component]
pub fn DialogContent(
    /// Classes added to the popup's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes of the body that holds the children: its layout and gap.
    #[prop(into, optional)]
    content_class: MaybeProp<String>,
    /// Whether the close button shows in the corner.
    #[prop(optional, default = true)]
    show_close_button: bool,
    /// The close button's name for screen readers.
    #[prop(into, optional, default = "Close".into())]
    close_label: String,
    /// Animates the dialog's height when its content changes.
    #[prop(optional, default = true)]
    animate_size: bool,
    /// Opens and closes without motion, for a layer opened many times a day
    /// from the keyboard.
    #[prop(optional)]
    instant: bool,
    /// Chooses where the focus goes as the dialog opens, from what opened
    /// it; else the dialog's default.
    #[prop(into, optional)]
    initial_focus: Option<Callback<Option<InteractionType>, InitialFocusTarget>>,
    children: ChildrenFn,
) -> impl IntoView {
    let popup_class = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DIALOG_POPUP, &caller_classes])
    });
    let backdrop_class = cn(&[OVERLAY_BACKDROP, BACKDROP_INSTANT]);
    let close_variant = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let close_class = cn(&[&close_variant, CLOSE_BUTTON]);
    let data_instant = instant_attribute(instant);
    let popup_children = move || {
        let children = children.clone();
        let close_class = close_class.clone();
        let close_label = close_label.clone();
        let close_button = show_close_button.then(move || {
            view! {
                <DialogClosePrimitive class=close_class attr:data-slot="button">
                    <XIcon />
                    <span class="sr-only">{close_label}</span>
                </DialogClosePrimitive>
            }
        });
        view! {
            <DialogBody animate_size=animate_size class=content_class>
                {children()}
            </DialogBody>
            {close_button}
        }
    };
    view! {
        <DialogPortal>
            <DialogBackdrop
                class=backdrop_class.clone()
                attr:data-slot="dialog-backdrop"
                attr:data-instant=data_instant
            />
            <DialogPopup
                class=popup_class
                nostrip:initial_focus=initial_focus
                children=ToChildren::to_children(popup_children.clone())
                attr:data-slot="dialog-content"
                attr:data-instant=data_instant
            />
        </DialogPortal>
    }
}

/// The title and description, stacked.
#[component]
pub fn DialogHeader(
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
        <div data-slot="dialog-header" class=classes>
            {children()}
        </div>
    }
}

/// The buttons, in a row from the small breakpoint on.
#[component]
pub fn DialogFooter(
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
        <div data-slot="dialog-footer" class=classes>
            {children()}
        </div>
    }
}

/// The dialog's title, which labels it.
#[component]
pub fn DialogTitle(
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
        <DialogTitlePrimitive class=classes attr:data-slot="dialog-title">
            {children()}
        </DialogTitlePrimitive>
    }
}

/// The dialog's description.
#[component]
pub fn DialogDescription(
    /// Classes added to the description's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The element the description is drawn as, a `<p>` by default.
    #[prop(optional)]
    element: DescriptionElement,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    });
    view! {
        <DialogDescriptionPrimitive
            class=classes
            element=element
            attr:data-slot="dialog-description"
        >
            {children()}
        </DialogDescriptionPrimitive>
    }
}

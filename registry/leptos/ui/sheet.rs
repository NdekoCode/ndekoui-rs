#![allow(dead_code, reason = "a project uses only some of the parts")]

//! A panel that slides in from an edge of the screen over a dimmed page, as
//! ndekoui's `sheet` draws Base UI's Dialog. A press outside, Escape and its
//! close buttons close it.
//!
//! The trigger and the close buttons take the button's look as classes, as
//! React renders them through a `Button`.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::dialog::{
    DialogBackdrop, DialogClose as DialogClosePrimitive,
    DialogDescription as DialogDescriptionPrimitive, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle as DialogTitlePrimitive, DialogTrigger as DialogTriggerPrimitive,
};
use ndekoui_leptos::icons::XIcon;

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
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the sheet starts open.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the sheet opens or closes.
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

/// The button that opens the sheet.
#[component]
pub fn SheetTrigger(
    /// The trigger's classes, such as a button's look.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the trigger is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogTriggerPrimitive class=class disabled=disabled attr:data-slot="sheet-trigger">
            {children()}
        </DialogTriggerPrimitive>
    }
}

/// A button that closes the sheet.
#[component]
pub fn SheetClose(
    /// The button's classes, such as a button's look.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Runs on a click, before the sheet closes.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogClosePrimitive
            class=class
            disabled=disabled
            nostrip:on_click=on_click
            attr:data-slot="sheet-close"
        >
            {children()}
        </DialogClosePrimitive>
    }
}

/// The sheet, over its backdrop, in a portal, along its side, with a close
/// button in its corner.
#[component]
pub fn SheetContent(
    /// Classes added to the popup's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The edge the sheet slides in from.
    #[prop(optional)]
    side: SheetSide,
    /// Whether the close button shows in the corner.
    #[prop(optional, default = true)]
    show_close_button: bool,
    /// The close button's name for screen readers.
    #[prop(into, optional, default = "Close".into())]
    close_label: String,
    children: ChildrenFn,
) -> impl IntoView {
    let popup_class = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SHEET_POPUP, side.class(), &caller_classes])
    });
    let close_variant = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let close_class = cn(&[&close_variant, CLOSE_BUTTON]);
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
            {children()}
            {close_button}
        }
    };
    view! {
        <DialogPortal>
            <DialogBackdrop class=OVERLAY_BACKDROP />
            <DialogPopup
                class=popup_class
                children=ToChildren::to_children(popup_children.clone())
                attr:data-slot="sheet-content"
                attr:data-side=side.as_str()
            />
        </DialogPortal>
    }
}

/// The title and description, stacked, clear of the close button.
#[component]
pub fn SheetHeader(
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
        <div data-slot="sheet-header" class=classes>
            {children()}
        </div>
    }
}

/// The buttons, stacked at the bottom of the sheet.
#[component]
pub fn SheetFooter(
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
        <div data-slot="sheet-footer" class=classes>
            {children()}
        </div>
    }
}

/// The sheet's title, which labels it.
#[component]
pub fn SheetTitle(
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
        <DialogTitlePrimitive class=classes attr:data-slot="sheet-title">
            {children()}
        </DialogTitlePrimitive>
    }
}

/// The sheet's description.
#[component]
pub fn SheetDescription(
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
        <DialogDescriptionPrimitive class=classes attr:data-slot="sheet-description">
            {children()}
        </DialogDescriptionPrimitive>
    }
}

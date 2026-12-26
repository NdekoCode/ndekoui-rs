#![allow(dead_code, reason = "a project uses only some of the parts")]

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
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogRoot open=open default_open=default_open nostrip:on_open_change=on_open_change>
            {children()}
        </DialogRoot>
    }
}

#[component]
pub fn SheetTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogTriggerPrimitive class=class disabled=disabled attr:data-slot="sheet-trigger">
            {children()}
        </DialogTriggerPrimitive>
    }
}

#[component]
pub fn SheetClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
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

#[component]
pub fn SheetContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] side: SheetSide,
    #[prop(optional, default = true)] show_close_button: bool,
    #[prop(into, optional, default = "Close".into())] close_label: String,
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

#[component]
pub fn SheetHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn SheetFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn SheetTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn SheetDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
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

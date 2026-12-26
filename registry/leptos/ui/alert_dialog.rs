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

#[component]
pub fn AlertDialog(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    view! {
        <AlertDialogRoot open=open default_open=default_open nostrip:on_open_change=on_open_change>
            {children()}
        </AlertDialogRoot>
    }
}

#[component]
pub fn AlertDialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogTrigger class=class disabled=disabled attr:data-slot="alert-dialog-trigger">
            {children()}
        </DialogTrigger>
    }
}

#[component]
pub fn AlertDialogContent(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn AlertDialogHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn AlertDialogFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn AlertDialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn AlertDialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn AlertDialogAction(
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional, default = Signal::stored(ButtonSize::Lg))] size: Signal<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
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

#[component]
pub fn AlertDialogCancel(
    #[prop(into, optional, default = Signal::stored(ButtonVariant::Outline))] variant: Signal<
        ButtonVariant,
    >,
    #[prop(into, optional, default = Signal::stored(ButtonSize::Lg))] size: Signal<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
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

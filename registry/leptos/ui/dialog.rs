use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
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

fn instant_attribute(instant: bool) -> Option<&'static str> {
    instant.then_some("true")
}

#[component]
pub fn Dialog(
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
pub fn DialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogTriggerPrimitive class=class disabled=disabled attr:data-slot="dialog-trigger">
            {children()}
        </DialogTriggerPrimitive>
    }
}

#[component]
pub fn DialogClose(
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
            attr:data-slot="dialog-close"
        >
            {children()}
        </DialogClosePrimitive>
    }
}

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

#[component]
pub fn DialogContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] content_class: MaybeProp<String>,
    #[prop(optional, default = true)] show_close_button: bool,
    #[prop(into, optional, default = "Close".into())] close_label: String,
    #[prop(optional, default = true)] animate_size: bool,
    #[prop(optional)] instant: bool,
    #[prop(into, optional)] initial_focus: Option<
        Callback<Option<InteractionType>, InitialFocusTarget>,
    >,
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

#[component]
pub fn DialogHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn DialogFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn DialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn DialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] element: DescriptionElement,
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

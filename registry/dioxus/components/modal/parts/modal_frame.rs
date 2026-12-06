use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SquareArrowOutUpRightIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogTitle, DialogTrigger,
};

/// Where a modal's content is drawn: open in the page as a preview, or
/// inside the real dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalHost {
    #[default]
    Preview,
    Dialog,
}

/// Where the content around the caller is drawn.
pub fn use_modal_host() -> ModalHost {
    let given = try_use_context::<ModalHost>();
    given.unwrap_or_default()
}

/// The width of a modal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

fn size_class_of(size: ModalSize) -> &'static str {
    match size {
        ModalSize::Sm => "max-w-sm",
        ModalSize::Md => "max-w-md",
        ModalSize::Lg => "max-w-lg",
        ModalSize::Xl => "max-w-[44rem]",
    }
}

const TITLE: &str = "text-lg leading-tight font-semibold text-balance";

const DESCRIPTION: &str = "text-muted-foreground text-[13px]";

const BODY: &str = "flex flex-col gap-4";

const HEADER: &str = "flex flex-col gap-1.5 pr-8";

const FOOTER: &str = "flex flex-col-reverse gap-2 sm:flex-row sm:items-center sm:justify-end";

const PREVIEW: &str = "surface-raised w-full rounded-2xl p-6 text-left";

/// Draws its children where `host` says, for the parts that read it.
#[component]
fn ModalHostScope(host: ModalHost, children: Element) -> Element {
    use_context_provider(|| host);
    children
}

#[component]
pub fn ModalTitle(#[props(into)] class: Option<String>, children: Element) -> Element {
    let host = use_modal_host();
    let caller_classes = class.unwrap_or_default();
    if host == ModalHost::Dialog {
        return rsx! {
            DialogTitle { class: caller_classes, {children} }
        };
    }
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        h2 { class: classes, {children} }
    }
}

#[component]
pub fn ModalDescription(#[props(into)] class: Option<String>, children: Element) -> Element {
    let host = use_modal_host();
    let caller_classes = class.unwrap_or_default();
    if host == ModalHost::Dialog {
        return rsx! {
            DialogDescription { class: caller_classes, {children} }
        };
    }
    let classes = cn(&[DESCRIPTION, &caller_classes]);
    rsx! {
        p { class: classes, {children} }
    }
}

/// Leaves room for the dialog's close button, so the preview and the
/// dialog lay out the same.
#[component]
pub fn ModalHeader(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HEADER, &caller_classes]);
    rsx! {
        div { class: classes, {children} }
    }
}

#[component]
pub fn ModalFooter(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FOOTER, &caller_classes]);
    rsx! {
        div { class: classes, {children} }
    }
}

/// Closes the dialog. In the preview it stays a plain button that runs its
/// own action, if any.
#[component]
pub fn ModalCloseButton(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(into)] r#type: Option<String>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let host = use_modal_host();
    let caller_classes = class.unwrap_or_default();
    let click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event);
        }
    };
    if host == ModalHost::Dialog {
        let look = button_variants(variant, size);
        let classes = cn(&[&look, &caller_classes]);
        return rsx! {
            DialogClose { class: classes, onclick: click, {children} }
        };
    }
    rsx! {
        Button {
            variant,
            size,
            r#type,
            class: caller_classes,
            onclick: click,
            {children}
        }
    }
}

/// Shows a modal open and whole on the page, with a small trigger that
/// opens the same content in the real dialog.
#[component]
pub fn ModalPreview(
    trigger_label: &'static str,
    #[props(default)] size: ModalSize,
    #[props(into)] class: Option<String>,
    /// Draws the content, twice: open in the page, and inside the dialog
    /// the trigger opens. Each call gives a copy with its own state.
    content: Callback<(), Element>,
) -> Element {
    let size_class = size_class_of(size);
    let caller_classes = class.unwrap_or_default();
    let preview_class = cn(&[PREVIEW, size_class, &caller_classes]);
    let dialog_class = cn(&[size_class, &caller_classes]);
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look]);
    rsx! {
        div { class: "flex w-full flex-col items-center gap-4",
            ModalHostScope { host: ModalHost::Preview,
                div { class: preview_class,
                    AnimatedSize { content_class: BODY, {content.call(())} }
                }
            }
            Dialog {
                DialogTrigger { class: trigger_class,
                    SquareArrowOutUpRightIcon {}
                    "{trigger_label}"
                }
                DialogContent { class: dialog_class,
                    ModalHostScope { host: ModalHost::Dialog, {content.call(())} }
                }
            }
        }
    }
}

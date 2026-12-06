use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SquareArrowOutUpRightIcon;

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
    let given = use_context::<ModalHost>();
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
fn ModalHostScope(host: ModalHost, children: Children) -> impl IntoView {
    provide_context(host);
    children()
}

#[component]
pub fn ModalTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let host = use_modal_host();
    if host == ModalHost::Dialog {
        return view! { <DialogTitle class=class>{children()}</DialogTitle> }.into_any();
    }
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TITLE, &caller_classes])
    };
    view! { <h2 class=classes>{children()}</h2> }.into_any()
}

#[component]
pub fn ModalDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let host = use_modal_host();
    if host == ModalHost::Dialog {
        return view! { <DialogDescription class=class>{children()}</DialogDescription> }
            .into_any();
    }
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    };
    view! { <p class=classes>{children()}</p> }.into_any()
}

/// Leaves room for the dialog's close button, so the preview and the
/// dialog lay out the same.
#[component]
pub fn ModalHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[HEADER, &caller_classes])
    };
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn ModalFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[FOOTER, &caller_classes])
    };
    view! { <div class=classes>{children()}</div> }
}

/// Closes the dialog. In the preview it stays a plain button that runs its
/// own action, if any.
#[component]
pub fn ModalCloseButton(
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(into, optional)] r#type: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let host = use_modal_host();
    let click = move |event: ev::MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.run(event);
        }
    };
    if host == ModalHost::Dialog {
        let look = button_variants(variant, size);
        let classes = Signal::derive(move || {
            let caller_class = class.get();
            let caller_classes = caller_class.unwrap_or_default();
            cn(&[&look, &caller_classes])
        });
        return view! {
            <DialogClose class=classes on_click=click>
                {children()}
            </DialogClose>
        }
        .into_any();
    }
    view! {
        <Button variant=variant size=size r#type=r#type class=class on_click=click>
            {children()}
        </Button>
    }
    .into_any()
}

/// Shows a modal open and whole on the page, with a small trigger that
/// opens the same content in the real dialog.
#[component]
pub fn ModalPreview(
    trigger_label: &'static str,
    #[prop(optional)] size: ModalSize,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The content, drawn twice: open in the page, and inside the dialog
    /// the trigger opens.
    children: ChildrenFn,
) -> impl IntoView {
    let size_class = size_class_of(size);
    let preview_class = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[PREVIEW, size_class, &caller_classes])
    };
    let dialog_class = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[size_class, &caller_classes])
    });
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look]);
    let content = StoredValue::new(children);
    view! {
        <div class="flex w-full flex-col items-center gap-4">
            <ModalHostScope host=ModalHost::Preview>
                <div class=preview_class>
                    <AnimatedSize content_class=BODY>
                        {content.with_value(|draw| draw())}
                    </AnimatedSize>
                </div>
            </ModalHostScope>
            <Dialog>
                <DialogTrigger class=trigger_class>
                    <SquareArrowOutUpRightIcon />
                    {trigger_label}
                </DialogTrigger>
                <DialogContent class=dialog_class>
                    <ModalHostScope host=ModalHost::Dialog>
                        {content.with_value(|draw| draw())}
                    </ModalHostScope>
                </DialogContent>
            </Dialog>
        </div>
    }
}

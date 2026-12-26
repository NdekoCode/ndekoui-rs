use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PanelsTopLeftIcon, XIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::sheet::{
    Sheet, SheetClose, SheetContent, SheetDescription, SheetSide, SheetTitle, SheetTrigger,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AsideHost {
    #[default]
    Preview,
    Sheet,
}

pub fn use_aside_host() -> AsideHost {
    let given = use_context::<AsideHost>();
    given.unwrap_or_default()
}

const TITLE: &str = "text-lg leading-tight font-semibold";

const DESCRIPTION: &str = "text-muted-foreground text-[13px]";

const PREVIEW: &str = "surface-raised flex w-full max-w-sm flex-col overflow-hidden rounded-2xl text-left [--aside-surface:var(--popover)]";

const SHEET: &str = "gap-0 p-0 [--aside-surface:var(--card)]";

pub const ASIDE_SURFACE: &str = "bg-[var(--aside-surface)]";

#[component]
fn AsideHostScope(host: AsideHost, children: Children) -> impl IntoView {
    provide_context(host);
    children()
}

#[component]
pub fn AsideTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let host = use_aside_host();
    if host == AsideHost::Sheet {
        return view! { <SheetTitle class=class>{children()}</SheetTitle> }.into_any();
    }
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TITLE, &caller_classes])
    };
    view! { <h2 class=classes>{children()}</h2> }.into_any()
}

#[component]
pub fn AsideDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let host = use_aside_host();
    if host == AsideHost::Sheet {
        return view! { <SheetDescription class=class>{children()}</SheetDescription> }.into_any();
    }
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    };
    view! { <p class=classes>{children()}</p> }.into_any()
}

#[component]
pub fn AsideCloseButton(
    #[prop(into, optional, default = "Close panel".into())] label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let host = use_aside_host();
    if host == AsideHost::Preview {
        return ().into_any();
    }
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[&look, "text-muted-foreground", &caller_classes])
    });
    view! {
        <SheetClose class=classes attr:aria-label=label>
            <XIcon />
        </SheetClose>
    }
    .into_any()
}

#[component]
pub fn AsidePreview(
    trigger_label: &'static str,
    #[prop(optional)] side: SheetSide,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let preview_class = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[PREVIEW, &caller_classes])
    };
    let sheet_class = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SHEET, &caller_classes])
    });
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look]);
    let content = StoredValue::new(children);
    view! {
        <div class="flex w-full flex-col items-center gap-4">
            <AsideHostScope host=AsideHost::Preview>
                <div class=preview_class>{content.with_value(|draw| draw())}</div>
            </AsideHostScope>
            <Sheet>
                <SheetTrigger class=trigger_class>
                    <PanelsTopLeftIcon />
                    {trigger_label}
                </SheetTrigger>
                <SheetContent side=side show_close_button=false class=sheet_class>
                    <AsideHostScope host=AsideHost::Sheet>
                        {content.with_value(|draw| draw())}
                    </AsideHostScope>
                </SheetContent>
            </Sheet>
        </div>
    }
}

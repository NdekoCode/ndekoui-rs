use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PanelsTopLeftIcon, XIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::sheet::{
    Sheet, SheetClose, SheetContent, SheetDescription, SheetSide, SheetTitle, SheetTrigger,
};

/// Where an aside's content is drawn: open in the page as a preview, or
/// inside the real sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AsideHost {
    #[default]
    Preview,
    Sheet,
}

/// Where the content around the caller is drawn.
pub fn use_aside_host() -> AsideHost {
    let given = try_use_context::<AsideHost>();
    given.unwrap_or_default()
}

const TITLE: &str = "text-lg leading-tight font-semibold";

const DESCRIPTION: &str = "text-muted-foreground text-[13px]";

const PREVIEW: &str = "surface-raised flex w-full max-w-sm flex-col overflow-hidden rounded-2xl text-left [--aside-surface:var(--popover)]";

const SHEET: &str = "gap-0 p-0 [--aside-surface:var(--card)]";

/// The background of the surface the aside sits on, for parts that must
/// cover what scrolls under them.
pub const ASIDE_SURFACE: &str = "bg-[var(--aside-surface)]";

/// Draws its children where `host` says, for the parts that read it.
#[component]
fn AsideHostScope(host: AsideHost, children: Element) -> Element {
    use_context_provider(|| host);
    children
}

/// The aside's title: the sheet's title inside the sheet, a heading in
/// the preview.
#[component]
pub fn AsideTitle(#[props(into)] class: Option<String>, children: Element) -> Element {
    let host = use_aside_host();
    let caller_classes = class.unwrap_or_default();
    if host == AsideHost::Sheet {
        return rsx! {
            SheetTitle { class: caller_classes, {children} }
        };
    }
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        h2 { class: classes, {children} }
    }
}

/// The aside's description: the sheet's description inside the sheet, a
/// paragraph in the preview.
#[component]
pub fn AsideDescription(#[props(into)] class: Option<String>, children: Element) -> Element {
    let host = use_aside_host();
    let caller_classes = class.unwrap_or_default();
    if host == AsideHost::Sheet {
        return rsx! {
            SheetDescription { class: caller_classes, {children} }
        };
    }
    let classes = cn(&[DESCRIPTION, &caller_classes]);
    rsx! {
        p { class: classes, {children} }
    }
}

/// The close button of the sheet's header. The preview has nothing to
/// close, so it draws nothing.
#[component]
pub fn AsideCloseButton(
    #[props(into, default = "Close panel".to_string())] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let host = use_aside_host();
    if host == AsideHost::Preview {
        return rsx! {};
    }
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&look, "text-muted-foreground", &caller_classes]);
    rsx! {
        SheetClose { class: classes, "aria-label": label, XIcon {} }
    }
}

/// Shows an aside open and whole on the page, with a small trigger that
/// slides the same content in as a real sheet.
#[component]
pub fn AsidePreview(
    trigger_label: &'static str,
    #[props(default)] side: SheetSide,
    #[props(into)] class: Option<String>,
    /// Draws the content, twice: open in the page, and inside the sheet the
    /// trigger opens. Each call gives a copy with its own state.
    content: Callback<(), Element>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let preview_class = cn(&[PREVIEW, &caller_classes]);
    let sheet_class = cn(&[SHEET, &caller_classes]);
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look]);
    rsx! {
        div { class: "flex w-full flex-col items-center gap-4",
            AsideHostScope { host: AsideHost::Preview,
                div { class: preview_class, {content.call(())} }
            }
            Sheet {
                SheetTrigger { class: trigger_class,
                    PanelsTopLeftIcon {}
                    "{trigger_label}"
                }
                SheetContent { side, show_close_button: false, class: sheet_class,
                    AsideHostScope { host: AsideHost::Sheet, {content.call(())} }
                }
            }
        }
    }
}

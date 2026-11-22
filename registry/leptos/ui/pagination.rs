#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::button::Button as ButtonPrimitive;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, EllipsisIcon};

use super::button::{ButtonSize, ButtonVariant, button_variants};

const DEFAULT_LABEL: &str = "Pagination";

const PAGINATION: &str = "mx-auto flex w-full justify-center";

const CONTENT: &str = "flex flex-row items-center gap-1";

const LINK: &str = "tabular-nums";

const PREVIOUS: &str = "gap-1 ps-2.5";

const NEXT: &str = "gap-1 pe-2.5";

const ELLIPSIS: &str = "text-muted-foreground flex size-8 items-center justify-center";

/// A link drawn as a button stays a link for screen readers, as ndekoui's
/// `Button` keeps it.
const LINK_ROLE: &str = "link";

const PREVIOUS_LABEL: &str = "Go to previous page";

const NEXT_LABEL: &str = "Go to next page";

/// The classes of a part: its own, then the caller's.
fn classes_of(
    own: &'static str,
    class: MaybeProp<String>,
) -> impl Fn() -> String + Clone + Send + Sync + 'static {
    move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[own, &caller_classes])
    }
}

/// The current page link has an outline; the others are ghosts.
fn variant_of(is_active: Option<bool>) -> ButtonVariant {
    let active = is_active.unwrap_or(false);
    if active {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Ghost
}

/// `aria-current="page"` on the current page link only.
fn aria_current_of(is_active: Option<bool>) -> Option<&'static str> {
    let active = is_active.unwrap_or(false);
    if active {
        return Some("page");
    }
    None
}

/// `true` or `false`, as React writes a boolean data attribute.
fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

/// Page navigation, as a `nav` landmark named "Pagination" unless
/// `aria_label` names it otherwise. Each part takes its other attributes
/// through `attr:`.
#[component]
pub fn Pagination(
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(PAGINATION, class);
    let label = move || {
        let chosen_label = aria_label.get();
        chosen_label.unwrap_or_else(|| DEFAULT_LABEL.to_string())
    };
    view! {
        <nav aria-label=label data-slot="pagination" class=classes>
            {children()}
        </nav>
    }
}

/// The row of items.
#[component]
pub fn PaginationContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(CONTENT, class);
    view! {
        <ul data-slot="pagination-content" class=classes>
            {children()}
        </ul>
    }
}

/// One place in the row: a link or an ellipsis.
#[component]
pub fn PaginationItem(children: Children) -> impl IntoView {
    view! { <li data-slot="pagination-item">{children()}</li> }
}

/// A link to a page, drawn as a button: an outline on the current page
/// (`is_active`), a ghost elsewhere. `is_disabled` keeps it from being
/// followed and says so with `aria-disabled`.
#[component]
pub fn PaginationLink(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] is_active: MaybeProp<bool>,
    #[prop(into, optional)] is_disabled: MaybeProp<bool>,
    #[prop(into, optional)] size: MaybeProp<ButtonSize>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let chosen_size = size.get();
        let link_size = chosen_size.unwrap_or(ButtonSize::Icon);
        let variant = variant_of(is_active.get());
        let variant_classes = button_variants(variant, link_size);
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[&variant_classes, LINK, &caller_classes])
    });
    let disabled = Signal::derive(move || {
        let chosen = is_disabled.get();
        chosen.unwrap_or(false)
    });
    let aria_disabled = Signal::derive(move || is_disabled.get());
    let role = Signal::derive(|| Some(LINK_ROLE.to_string()));
    let aria_current = move || aria_current_of(is_active.get());
    let data_active = move || {
        let active = is_active.get();
        active.map(bool_text)
    };
    let label = move || aria_label.get();

    view! {
        <ButtonPrimitive
            class=classes
            disabled=disabled
            href=href
            role=role
            aria_disabled=aria_disabled
            nostrip:on_click=on_click
            attr:aria-current=aria_current
            attr:aria-label=label
            attr:data-slot="pagination-link"
            attr:data-active=data_active
        >
            {children()}
        </ButtonPrimitive>
    }
}

/// The link to the page before, a chevron then `label`.
#[component]
pub fn PaginationPrevious(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] is_disabled: MaybeProp<bool>,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
) -> impl IntoView {
    let classes = classes_of(PREVIOUS, class);
    let link_label = Signal::derive(move || {
        let chosen = aria_label.get();
        chosen.unwrap_or_else(|| PREVIOUS_LABEL.to_string())
    });
    let text = move || {
        let chosen = label.get();
        chosen.unwrap_or_else(|| "Previous".to_string())
    };
    view! {
        <PaginationLink
            href=href
            is_disabled=is_disabled
            size=ButtonSize::Default
            aria_label=link_label
            class=Signal::derive(classes)
            nostrip:on_click=on_click
        >
            <ChevronLeftIcon />
            <span>{text}</span>
        </PaginationLink>
    }
}

/// The link to the page after, `label` then a chevron.
#[component]
pub fn PaginationNext(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] is_disabled: MaybeProp<bool>,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
) -> impl IntoView {
    let classes = classes_of(NEXT, class);
    let link_label = Signal::derive(move || {
        let chosen = aria_label.get();
        chosen.unwrap_or_else(|| NEXT_LABEL.to_string())
    });
    let text = move || {
        let chosen = label.get();
        chosen.unwrap_or_else(|| "Next".to_string())
    };
    view! {
        <PaginationLink
            href=href
            is_disabled=is_disabled
            size=ButtonSize::Default
            aria_label=link_label
            class=Signal::derive(classes)
            nostrip:on_click=on_click
        >
            <span>{text}</span>
            <ChevronRightIcon />
        </PaginationLink>
    }
}

/// Stands for the pages the row leaves out. Hidden from assistive
/// technology.
#[component]
pub fn PaginationEllipsis(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = classes_of(ELLIPSIS, class);
    view! {
        <span aria-hidden="true" data-slot="pagination-ellipsis" class=classes>
            <EllipsisIcon class="size-4" />
        </span>
    }
}

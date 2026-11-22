#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::button::Button as ButtonPrimitive;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, EllipsisIcon};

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

const PREVIOUS_TEXT: &str = "Previous";

const NEXT_TEXT: &str = "Next";

/// The classes of a part: its own, then the caller's.
fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

/// Whether the caller gave `name` through `attributes`.
fn has_attribute(attributes: &[Attribute], name: &str) -> bool {
    attributes.iter().any(|attribute| attribute.name == name)
}

/// `attributes` with `name` set to `value` first, unless the caller gave
/// its own, which then wins as it does after a spread in React.
fn with_default(
    mut attributes: Vec<Attribute>,
    name: &'static str,
    value: &'static str,
) -> Vec<Attribute> {
    let given = has_attribute(&attributes, name);
    if !given {
        let default_attribute = Attribute::new(name, value, None, false);
        attributes.insert(0, default_attribute);
    }
    attributes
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

/// `true` or `false`, as React writes a boolean attribute.
fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

/// Page navigation, as a `nav` landmark named "Pagination" unless
/// `aria_label` names it otherwise. Each part takes its other attributes
/// through `attributes`.
#[component]
pub fn Pagination(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(PAGINATION, class);
    let nav_attributes = with_default(attributes, "aria-label", DEFAULT_LABEL);
    rsx! {
        nav { "data-slot": "pagination", class: classes, ..nav_attributes, {children} }
    }
}

/// The row of items.
#[component]
pub fn PaginationContent(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CONTENT, class);
    rsx! {
        ul { "data-slot": "pagination-content", class: classes, ..attributes, {children} }
    }
}

/// One place in the row: a link or an ellipsis.
#[component]
pub fn PaginationItem(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        li { "data-slot": "pagination-item", ..attributes, {children} }
    }
}

/// A link to a page, drawn as a button: an outline on the current page
/// (`is_active`), a ghost elsewhere. `is_disabled` keeps it from being
/// followed and says so with `aria-disabled`.
#[component]
pub fn PaginationLink(
    #[props(into)] href: Option<String>,
    is_active: Option<bool>,
    is_disabled: Option<bool>,
    size: Option<ButtonSize>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let link_size = size.unwrap_or(ButtonSize::Icon);
    let variant = variant_of(is_active);
    let variant_classes = button_variants(variant, link_size);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&variant_classes, LINK, &caller_classes]);
    let disabled = is_disabled.unwrap_or(false);
    let aria_disabled = is_disabled.map(bool_text);
    let aria_current = aria_current_of(is_active);
    let data_active = is_active.map(bool_text);

    rsx! {
        ButtonPrimitive {
            class: classes,
            disabled,
            href,
            role: LINK_ROLE,
            onclick,
            aria_disabled,
            aria_current,
            "data-slot": "pagination-link",
            "data-active": data_active,
            attributes,
            {children}
        }
    }
}

/// The link to the page before, a chevron then `label`.
#[component]
pub fn PaginationPrevious(
    #[props(into)] href: Option<String>,
    is_disabled: Option<bool>,
    #[props(into)] label: Option<String>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_of(PREVIOUS, class);
    let text = label.unwrap_or_else(|| PREVIOUS_TEXT.to_string());
    let link_attributes = with_default(attributes, "aria-label", PREVIOUS_LABEL);
    rsx! {
        PaginationLink {
            href,
            is_disabled,
            size: ButtonSize::Default,
            class: classes,
            onclick,
            attributes: link_attributes,
            ChevronLeftIcon {}
            span { "{text}" }
        }
    }
}

/// The link to the page after, `label` then a chevron.
#[component]
pub fn PaginationNext(
    #[props(into)] href: Option<String>,
    is_disabled: Option<bool>,
    #[props(into)] label: Option<String>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_of(NEXT, class);
    let text = label.unwrap_or_else(|| NEXT_TEXT.to_string());
    let link_attributes = with_default(attributes, "aria-label", NEXT_LABEL);
    rsx! {
        PaginationLink {
            href,
            is_disabled,
            size: ButtonSize::Default,
            class: classes,
            onclick,
            attributes: link_attributes,
            span { "{text}" }
            ChevronRightIcon {}
        }
    }
}

/// Stands for the pages the row leaves out. Hidden from assistive
/// technology.
#[component]
pub fn PaginationEllipsis(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_of(ELLIPSIS, class);
    rsx! {
        span {
            aria_hidden: "true",
            "data-slot": "pagination-ellipsis",
            class: classes,
            ..attributes,
            EllipsisIcon { class: "size-4" }
        }
    }
}

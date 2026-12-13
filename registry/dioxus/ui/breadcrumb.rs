#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronRightIcon, EllipsisIcon};

const DEFAULT_LABEL: &str = "Breadcrumb";

const LIST: &str =
    "text-muted-foreground flex flex-wrap items-center gap-1.5 text-[13px] break-words";

const ITEM: &str = "inline-flex items-center gap-1.5";

const LINK: &str = "rounded-sm outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50";

const PAGE: &str = "text-foreground font-medium";

const SEPARATOR: &str = "text-muted-foreground/70 [&>svg]:size-3.5";

const ELLIPSIS: &str = "flex size-5 items-center justify-center";

/// The classes of a part: its own, then the caller's.
fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

/// Whether the caller named the landmark through `aria_label`.
fn has_label(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.name == "aria-label")
}

/// The trail of pages above the current one, as a `nav` landmark named
/// "Breadcrumb" unless `aria_label` names it otherwise. Each part takes its
/// other attributes through `attributes`.
#[component]
pub fn Breadcrumb(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut nav_attributes = attributes;
    let labelled = has_label(&nav_attributes);
    if !labelled {
        let default_label = Attribute::new("aria-label", DEFAULT_LABEL, None, false);
        nav_attributes.insert(0, default_label);
    }
    rsx! {
        nav { "data-slot": "breadcrumb", ..nav_attributes, {children} }
    }
}

/// The ordered list that holds the crumbs and their separators.
#[component]
pub fn BreadcrumbList(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(LIST, class);
    rsx! {
        ol { "data-slot": "breadcrumb-list", class: classes, ..attributes, {children} }
    }
}

/// One crumb: a link, the current page or the ellipsis.
#[component]
pub fn BreadcrumbItem(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(ITEM, class);
    rsx! {
        li { "data-slot": "breadcrumb-item", class: classes, ..attributes, {children} }
    }
}

/// A link to a page above the current one.
#[component]
pub fn BreadcrumbLink(
    #[props(into)] href: Option<String>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(LINK, class);
    rsx! {
        a {
            "data-slot": "breadcrumb-link",
            class: classes,
            href,
            onclick: move |event: MouseEvent| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// The current page, the last crumb, read as `aria-current="page"`.
#[component]
pub fn BreadcrumbPage(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(PAGE, class);
    rsx! {
        span {
            "data-slot": "breadcrumb-page",
            aria_current: "page",
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// The mark between two crumbs, a chevron unless children replace it.
/// Hidden from assistive technology.
#[component]
pub fn BreadcrumbSeparator(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let classes = classes_of(SEPARATOR, class);
    let mark = match children {
        Some(children) => children,
        None => rsx! {
            ChevronRightIcon {}
        },
    };
    rsx! {
        li {
            "data-slot": "breadcrumb-separator",
            role: "presentation",
            aria_hidden: "true",
            class: classes,
            ..attributes,
            {mark}
        }
    }
}

/// Stands for the levels a long trail leaves out. Hidden from assistive
/// technology.
#[component]
pub fn BreadcrumbEllipsis(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_of(ELLIPSIS, class);
    rsx! {
        span {
            "data-slot": "breadcrumb-ellipsis",
            role: "presentation",
            aria_hidden: "true",
            class: classes,
            ..attributes,
            EllipsisIcon { class: "size-4" }
        }
    }
}

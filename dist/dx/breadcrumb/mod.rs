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

fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

fn has_label(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.name == "aria-label")
}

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

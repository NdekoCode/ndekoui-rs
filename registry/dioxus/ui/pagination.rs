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

const LINK_ROLE: &str = "link";

const PREVIOUS_LABEL: &str = "Go to previous page";

const NEXT_LABEL: &str = "Go to next page";

const PREVIOUS_TEXT: &str = "Previous";

const NEXT_TEXT: &str = "Next";

fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

fn has_attribute(attributes: &[Attribute], name: &str) -> bool {
    attributes.iter().any(|attribute| attribute.name == name)
}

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

fn variant_of(is_active: Option<bool>) -> ButtonVariant {
    let active = is_active.unwrap_or(false);
    if active {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Ghost
}

fn aria_current_of(is_active: Option<bool>) -> Option<&'static str> {
    let active = is_active.unwrap_or(false);
    if active {
        return Some("page");
    }
    None
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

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

#[component]
pub fn PaginationItem(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        li { "data-slot": "pagination-item", ..attributes, {children} }
    }
}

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

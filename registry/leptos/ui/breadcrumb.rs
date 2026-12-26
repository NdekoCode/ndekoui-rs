#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronRightIcon, EllipsisIcon};

const DEFAULT_LABEL: &str = "Breadcrumb";

const LIST: &str =
    "text-muted-foreground flex flex-wrap items-center gap-1.5 text-[13px] break-words";

const ITEM: &str = "inline-flex items-center gap-1.5";

const LINK: &str = "rounded-sm outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50";

const PAGE: &str = "text-foreground font-medium";

const SEPARATOR: &str = "text-muted-foreground/70 [&>svg]:size-3.5";

const ELLIPSIS: &str = "flex size-5 items-center justify-center";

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

#[component]
pub fn Breadcrumb(
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let label = move || {
        let chosen_label = aria_label.get();
        chosen_label.unwrap_or_else(|| DEFAULT_LABEL.to_string())
    };
    view! {
        <nav aria-label=label data-slot="breadcrumb">
            {children()}
        </nav>
    }
}

#[component]
pub fn BreadcrumbList(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(LIST, class);
    view! {
        <ol data-slot="breadcrumb-list" class=classes>
            {children()}
        </ol>
    }
}

#[component]
pub fn BreadcrumbItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(ITEM, class);
    view! {
        <li data-slot="breadcrumb-item" class=classes>
            {children()}
        </li>
    }
}

#[component]
pub fn BreadcrumbLink(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(LINK, class);
    view! {
        <a data-slot="breadcrumb-link" class=classes href=move || href.get()>
            {children()}
        </a>
    }
}

#[component]
pub fn BreadcrumbPage(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(PAGE, class);
    view! {
        <span data-slot="breadcrumb-page" aria-current="page" class=classes>
            {children()}
        </span>
    }
}

#[component]
pub fn BreadcrumbSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = classes_of(SEPARATOR, class);
    let mark = match children {
        Some(children) => children(),
        None => view! { <ChevronRightIcon /> }.into_any(),
    };
    view! {
        <li data-slot="breadcrumb-separator" role="presentation" aria-hidden="true" class=classes>
            {mark}
        </li>
    }
}

#[component]
pub fn BreadcrumbEllipsis(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = classes_of(ELLIPSIS, class);
    view! {
        <span data-slot="breadcrumb-ellipsis" role="presentation" aria-hidden="true" class=classes>
            <EllipsisIcon class="size-4" />
        </span>
    }
}

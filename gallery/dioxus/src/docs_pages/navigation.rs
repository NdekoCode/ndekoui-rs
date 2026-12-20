//! The list of the documentation's pages, as `app/docs/layout.tsx` draws
//! it: a column beside the page, or a select above it on a phone.

use dioxus::html::{ScrollLogicalPosition, ScrollToOptions};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::content::{NavGroup, NavItem, docs_path_of, shown_groups, shown_items_of};
use crate::components::ui::scroll_area::ScrollArea;

const LINK: &str = "text-muted-foreground hover:text-foreground relative inline-flex items-center pl-4 text-sm font-normal transition-colors";

const ACTIVE_LINK: &str = "text-foreground";

const INDICATOR: &str = "bg-foreground absolute top-0 -left-px -z-1 h-full w-0.5 rounded-full";

const NEW_MARK: &str = "bg-success/10 text-success-foreground ml-2 rounded-sm px-1.5 text-[11px] font-medium whitespace-nowrap";

const UPDATED_MARK: &str = "bg-warning/10 text-warning-foreground ml-2 rounded-sm px-1.5 text-[11px] font-medium whitespace-nowrap";

/// Opens the page whose address it receives.
const OPEN_PAGE: &str = r"
const href = await dioxus.recv();
window.location.assign(href);
";

fn link_class_of(is_active: bool) -> String {
    if is_active {
        return cn(&[LINK, ACTIVE_LINK]);
    }
    LINK.to_string()
}

/// Scrolls the column just enough to show the page's own link.
async fn show_active_link(link: Event<MountedData>) {
    let options = ScrollToOptions {
        behavior: ScrollBehavior::Instant,
        vertical: ScrollLogicalPosition::Nearest,
        horizontal: ScrollLogicalPosition::Nearest,
    };
    let _ = link.scroll_to_with_options(options).await;
}

fn item_link_view(item: &'static NavItem, is_active: bool) -> Element {
    let href = docs_path_of(item.slug);
    let link_class = link_class_of(is_active);
    rsx! {
        a { class: "{link_class}", href,
            if is_active {
                div { class: INDICATOR }
            }
            span { "{item.name}" }
            if item.is_new {
                span { class: NEW_MARK, "New" }
            }
            if item.is_updated {
                span { class: UPDATED_MARK, "Updated" }
            }
        }
    }
}

fn item_view(item: &'static NavItem, slug: &str) -> Element {
    let is_active = item.slug == slug;
    let link = item_link_view(item, is_active);
    if is_active {
        return rsx! {
            li { onmounted: show_active_link, {link} }
        };
    }
    rsx! {
        li { {link} }
    }
}

fn group_view(group: &'static NavGroup, slug: &str) -> Element {
    let items = shown_items_of(group).into_iter();
    let items = items.map(|item| item_view(item, slug));
    rsx! {
        li {
            div { class: "bg-background text-foreground relative z-10 w-11/12 pb-4 text-sm/6 font-medium",
                "{group.name}"
            }
            ul { role: "list", class: "hairline-l border-border space-y-3.5", {items} }
        }
    }
}

#[component]
pub fn NavigationDesktop(
    /// The page being read.
    slug: &'static str,
) -> Element {
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| group_view(group, slug));
    rsx! {
        aside { class: "sticky top-14 hidden h-[calc(100dvh-(--spacing(16)))] w-[220px] shrink-0 pt-8 md:block lg:pt-12",
            ScrollArea { class: "h-full w-full",
                nav {
                    ul {
                        role: "list",
                        class: "h-full pb-9 [&>li:not(:first-child)>div]:pt-6",
                        {groups}
                    }
                }
            }
        }
    }
}

fn option_view(item: &'static NavItem, slug: &str) -> Element {
    let href = docs_path_of(item.slug);
    let is_active = item.slug == slug;
    rsx! {
        option { value: "{href}", selected: is_active, "{item.name}" }
    }
}

fn option_group_view(group: &'static NavGroup, slug: &str) -> Element {
    let items = shown_items_of(group).into_iter();
    let options = items.map(|item| option_view(item, slug));
    rsx! {
        optgroup { label: group.name, {options} }
    }
}

fn open_page(event: Event<FormData>) {
    let navigation = document::eval(OPEN_PAGE);
    let _ = navigation.send(event.value());
}

#[component]
pub fn NavigationMobile(
    /// The page being read.
    slug: &'static str,
) -> Element {
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| option_group_view(group, slug));
    rsx! {
        div { class: "block w-full pt-8 md:hidden",
            select {
                class: "bg-card text-foreground hairline-ring ring-border block w-full appearance-none rounded-lg px-4 py-2 text-sm font-medium",
                onchange: open_page,
                {groups}
            }
        }
    }
}

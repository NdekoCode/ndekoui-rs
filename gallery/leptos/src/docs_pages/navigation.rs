//! The list of the documentation's pages, as `app/docs/layout.tsx` draws
//! it: a column beside the page, or a select above it on a phone.

use leptos::html::Li;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};

use super::content::{NavGroup, NavItem, docs_path_of, shown_groups, shown_items_of};
use crate::components::ui::scroll_area::ScrollArea;

const LINK: &str = "text-muted-foreground hover:text-foreground relative inline-flex items-center pl-4 text-sm font-normal transition-colors";

const ACTIVE_LINK: &str = "text-foreground";

const INDICATOR: &str = "bg-foreground absolute top-0 -left-px -z-1 h-full w-0.5 rounded-full";

const NEW_MARK: &str = "bg-success/10 text-success-foreground ml-2 rounded-sm px-1.5 text-[11px] font-medium whitespace-nowrap";

const UPDATED_MARK: &str = "bg-warning/10 text-warning-foreground ml-2 rounded-sm px-1.5 text-[11px] font-medium whitespace-nowrap";

fn link_class_of(is_active: bool) -> String {
    if is_active {
        return cn(&[LINK, ACTIVE_LINK]);
    }
    LINK.to_string()
}

/// Scrolls the column just enough to show the page's own link.
fn show_active_link(active_link: NodeRef<Li>) {
    let Some(link) = active_link.get() else {
        return;
    };
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    link.scroll_into_view_with_scroll_into_view_options(&options);
}

fn item_link_view(item: &'static NavItem, is_active: bool) -> impl IntoView {
    let href = docs_path_of(item.slug);
    view! {
        <a class=link_class_of(is_active) href=href>
            {is_active.then(|| view! { <div class=INDICATOR></div> })}
            <span>{item.name}</span>
            {item.is_new.then(|| view! { <span class=NEW_MARK>"New"</span> })}
            {item.is_updated.then(|| view! { <span class=UPDATED_MARK>"Updated"</span> })}
        </a>
    }
}

fn item_view(item: &'static NavItem, slug: &str, active_link: NodeRef<Li>) -> AnyView {
    let is_active = item.slug == slug;
    let link = item_link_view(item, is_active);
    if is_active {
        return view! { <li node_ref=active_link>{link}</li> }.into_any();
    }
    view! { <li>{link}</li> }.into_any()
}

fn group_view(group: &'static NavGroup, slug: &str, active_link: NodeRef<Li>) -> impl IntoView {
    let items = shown_items_of(group).into_iter();
    let items = items.map(|item| item_view(item, slug, active_link));
    view! {
        <li>
            <div class="bg-background text-foreground relative z-10 w-11/12 pb-4 text-sm/6 font-medium">
                {group.name}
            </div>
            <ul role="list" class="hairline-l border-border space-y-3.5">
                {items.collect_view()}
            </ul>
        </li>
    }
}

#[component]
pub fn NavigationDesktop(
    /// The page being read.
    slug: &'static str,
) -> impl IntoView {
    let active_link = NodeRef::<Li>::new();
    Effect::new(move |_| show_active_link(active_link));
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| group_view(group, slug, active_link));
    let groups = groups.collect_view();
    view! {
        <aside class="sticky top-14 hidden h-[calc(100dvh-(--spacing(16)))] w-[220px] shrink-0 pt-8 md:block lg:pt-12">
            <ScrollArea class="h-full w-full">
                <nav>
                    <ul role="list" class="h-full pb-9 [&>li:not(:first-child)>div]:pt-6">
                        {groups}
                    </ul>
                </nav>
            </ScrollArea>
        </aside>
    }
}

fn option_view(item: &'static NavItem, slug: &str) -> impl IntoView {
    let href = docs_path_of(item.slug);
    let is_active = item.slug == slug;
    view! {
        <option value=href selected=is_active>
            {item.name}
        </option>
    }
}

fn option_group_view(group: &'static NavGroup, slug: &str) -> impl IntoView {
    let items = shown_items_of(group).into_iter();
    let options = items.map(|item| option_view(item, slug));
    view! { <optgroup label=group.name>{options.collect_view()}</optgroup> }
}

#[component]
pub fn NavigationMobile(
    /// The page being read.
    slug: &'static str,
) -> impl IntoView {
    let open_page = move |event| {
        let href = event_target_value(&event);
        let _ = window().location().set_href(&href);
    };
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| option_group_view(group, slug));
    view! {
        <div class="block w-full pt-8 md:hidden">
            <select
                class="bg-card text-foreground hairline-ring ring-border block w-full appearance-none rounded-lg px-4 py-2 text-sm font-medium"
                on:change=open_page
            >
                {groups.collect_view()}
            </select>
        </div>
    }
}

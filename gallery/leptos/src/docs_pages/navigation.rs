use leptos::html::Nav;
use leptos::prelude::*;
use web_sys::{Element, ScrollIntoViewOptions, ScrollLogicalPosition, Storage};

use super::content::{NavGroup, NavItem, docs_path_of, shown_groups, shown_items_of};
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::select_native::SelectNative;

const NAVIGATION_ID: &str = "docs-navigation";

const RAIL: &str = "[data-slot='scroll-area-viewport']";

const OPEN_LINK: &str = "[aria-current]";

const LINK: &str = "text-muted-foreground hover:text-foreground aria-[current=page]:bg-foreground/[0.06] aria-[current=page]:text-foreground aria-[current=page]:font-medium focus-visible:ring-ring/25 flex h-8 w-fit items-center rounded-full px-3 text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

const NEW_MARK: &str = "bg-success/10 text-success-foreground ml-2 rounded-full px-1.5 text-[11px] font-medium whitespace-nowrap";

const UPDATED_MARK: &str = "bg-warning/10 text-warning-foreground ml-2 rounded-full px-1.5 text-[11px] font-medium whitespace-nowrap";

fn storage() -> Option<Storage> {
    window().session_storage().ok().flatten()
}

fn last_place() -> Option<i32> {
    let stored = storage()?.get_item(NAVIGATION_ID).ok().flatten()?;
    stored.parse().ok()
}

fn keep_place(rail: &Element) {
    let Some(storage) = storage() else {
        return;
    };
    let place = rail.scroll_top().to_string();
    let _ = storage.set_item(NAVIGATION_ID, &place);
}

fn rail_of(navigation: &Element) -> Option<Element> {
    navigation.closest(RAIL).ok().flatten()
}

fn show_open_link(navigation: &Element) {
    let Ok(Some(link)) = navigation.query_selector(OPEN_LINK) else {
        return;
    };
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    link.scroll_into_view_with_scroll_into_view_options(&options);
}

fn item_view(item: &'static NavItem, slug: &str) -> impl IntoView {
    let href = docs_path_of(item.slug);
    let is_open = item.slug == slug;
    let current_mark = is_open.then_some("page");
    view! {
        <li>
            <a class=LINK href=href aria-current=current_mark>
                <span>{item.name}</span>
                {item.is_new.then(|| view! { <span class=NEW_MARK>"New"</span> })}
                {item.is_updated.then(|| view! { <span class=UPDATED_MARK>"Updated"</span> })}
            </a>
        </li>
    }
}

fn group_view(group: &'static NavGroup, slug: &str) -> impl IntoView {
    let items = shown_items_of(group).into_iter();
    let items = items.map(|item| item_view(item, slug));
    view! {
        <li>
            <div class="text-foreground px-3 pb-2 text-[13px] font-medium">{group.name}</div>
            <ul role="list" class="space-y-0.5">
                {items.collect_view()}
            </ul>
        </li>
    }
}

// NOTE: a link reloads the page, so the place of the rail is kept for the next page.
#[component]
pub fn NavigationDesktop(slug: &'static str) -> impl IntoView {
    let navigation_ref = NodeRef::<Nav>::new();
    Effect::new(move |_| {
        let Some(navigation) = navigation_ref.get() else {
            return;
        };
        let rail = rail_of(&navigation);
        if let (Some(rail), Some(place)) = (rail, last_place()) {
            rail.set_scroll_top(place);
        }
        show_open_link(&navigation);
    });
    let leave_page = move |_| {
        let Some(navigation) = navigation_ref.get_untracked() else {
            return;
        };
        if let Some(rail) = rail_of(&navigation) {
            keep_place(&rail);
        }
    };
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| group_view(group, slug));
    let groups = groups.collect_view();
    view! {
        <aside class="sticky top-16 -ms-3 hidden h-[calc(100dvh-4rem)] w-[232px] shrink-0 pt-8 md:block lg:pt-12">
            <ScrollArea class="h-full w-full">
                <nav
                    node_ref=navigation_ref
                    id=NAVIGATION_ID
                    aria-label="Docs pages"
                    on:click=leave_page
                >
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
    let is_open = item.slug == slug;
    view! {
        <option value=href selected=is_open>
            {item.name}
        </option>
    }
}

fn option_group_view(group: &'static NavGroup, slug: &str) -> impl IntoView {
    let items = shown_items_of(group).into_iter();
    let options = items.map(|item| option_view(item, slug));
    view! { <optgroup label=group.name>{options.collect_view()}</optgroup> }
}

fn options_view(slug: &'static str) -> impl IntoView {
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| option_group_view(group, slug));
    groups.collect_view()
}

#[component]
pub fn NavigationMobile(slug: &'static str) -> impl IntoView {
    let open_page = move |event| {
        let href = event_target_value(&event);
        let _ = window().location().set_href(&href);
    };
    view! {
        <div class="block w-full pt-8 md:hidden">
            <SelectNative
                attr:aria-label="Docs pages"
                on:change=open_page
                class="h-10 w-full rounded-full ps-4 text-sm font-medium"
            >
                {options_view(slug)}
            </SelectNative>
        </div>
    }
}

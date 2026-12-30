use leptos::prelude::*;

use super::content::{NavGroup, NavItem, docs_path_of, motion_groups, shown_items_of};
use crate::site::tray::{Tray, TrayCell};

const LINK: &str = "text-muted-foreground hover:text-foreground bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/25 flex h-7 items-center rounded-full px-3 text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

fn link_view(item: &'static NavItem) -> impl IntoView {
    let href = docs_path_of(item.slug);
    view! {
        <li>
            <a href=href class=LINK>
                {item.name}
            </a>
        </li>
    }
}

fn family_view(family: &'static NavGroup) -> impl IntoView {
    let items = shown_items_of(family);
    let count = items.len();
    let links = items.into_iter().map(link_view).collect_view();
    view! {
        <TrayCell class="flex flex-col gap-3 p-5">
            <p class="flex items-baseline justify-between gap-3 text-base font-medium">
                {family.name}
                <span class="text-muted-foreground text-[13px] font-normal tabular-nums">
                    {count}
                </span>
            </p>
            <ul class="-mx-1 flex flex-wrap gap-1">{links}</ul>
        </TrayCell>
    }
}

#[component]
pub fn MotionIndex() -> impl IntoView {
    let families = motion_groups().into_iter().map(family_view);
    let families = families.collect_view();
    view! { <Tray class="not-prose">{families}</Tray> }
}

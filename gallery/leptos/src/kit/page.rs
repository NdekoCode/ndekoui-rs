//! The catalogue of primitives, as `app/kit/page.tsx` lays it out: the count,
//! the title and a line about them, then each group in its section.
//!
//! ndekoui's page also holds a switch between the light and the dark theme,
//! built on the segmented tabs, and its line goes on to invite people to open
//! the code of each primitive from its tile. The tabs and the code dialog are
//! primitives still to port: until then the site's bar switches the theme,
//! and the line stops before the invitation.

use leptos::prelude::*;

use super::kit_group::KitGroupSection;
use super::{KIT_GROUPS, KitGroup, KitUnit};
use crate::registry::registry_item_of;

const PAGE_TITLE: &str = "Primitives - ndekoui";

/// "1 primitive" or "3 primitives", as ndekoui's `countLabel` words a count.
pub fn count_label_of(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn is_shown(unit: &KitUnit) -> bool {
    let item = registry_item_of(unit.name);
    item.is_some()
}

fn shown_count_of(group: &KitGroup) -> usize {
    let shown = group.units.iter().filter(|unit| is_shown(unit));
    shown.count()
}

/// Whether the registry has one of the group's primitives.
fn has_shown_units(group: &&'static KitGroup) -> bool {
    let count = shown_count_of(group);
    count > 0
}

/// The groups with a primitive the registry has, in catalogue order.
fn shown_groups() -> impl Iterator<Item = &'static KitGroup> {
    let groups = KIT_GROUPS.iter();
    groups.filter(has_shown_units)
}

/// How many primitives the page shows: those the registry has.
fn shown_primitive_count() -> usize {
    let counts = KIT_GROUPS.iter().map(shown_count_of);
    counts.sum()
}

/// Brings the tile or the section that the address names, as in
/// `/kit#button`, into view. The browser makes that jump itself when the
/// page loads, before the gallery draws its tiles, so the page makes it once
/// they exist, as the site gets it from the browser.
pub fn scroll_to_named_target() {
    let location = window().location();
    let hash = location.hash().unwrap_or_default();
    let Some(id) = hash.strip_prefix('#') else {
        return;
    };
    let Some(target) = document().get_element_by_id(id) else {
        return;
    };
    target.scroll_into_view();
}

fn section_of(group: &'static KitGroup) -> impl IntoView {
    view! { <KitGroupSection group /> }
}

#[component]
pub fn KitPage() -> impl IntoView {
    document().set_title(PAGE_TITLE);
    let shown_count = shown_primitive_count();
    let count = count_label_of(shown_count, "primitive", "primitives");
    let sections = shown_groups().map(section_of);
    let sections = sections.collect_view();
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="flex flex-col gap-14">
            <header class="flex flex-wrap items-end justify-between gap-4">
                <div class="flex flex-col gap-1">
                    <p class="text-primary-ink text-xs font-medium">{count}</p>
                    <h1 class="text-2xl font-semibold text-balance sm:text-3xl">"Primitives"</h1>
                    <p class="text-muted-foreground max-w-xl text-[13px] text-balance">
                        "Base UI behaviour, drawn on one design language."
                    </p>
                </div>
            </header>
            {sections}
        </div>
    }
}

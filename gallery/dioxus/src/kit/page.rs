//! The catalogue of primitives, as `app/kit/page.tsx` lays it out: the count,
//! the title and a line about them, then each group in its section.
//!
//! ndekoui's page also holds a switch between the light and the dark theme,
//! built on the segmented tabs, and its line goes on to invite people to open
//! the code of each primitive from its tile. The tabs and the code dialog are
//! primitives still to port: until then the site's bar switches the theme,
//! and the line stops before the invitation.

use dioxus::prelude::*;

use super::kit_group::KitGroupSection;
use super::{KIT_GROUPS, KitGroup, KitUnit};
use crate::registry::registry_item_of;

const PAGE_TITLE: &str = "Primitives - ndekoui";

/// "1 primitive" or "3 primitives", as ndekoui's `countLabel` words a count.
fn count_label_of(count: usize, singular: &str, plural: &str) -> String {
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

/// How many primitives the page shows: those the registry has.
fn shown_primitive_count() -> usize {
    let counts = KIT_GROUPS.iter().map(shown_count_of);
    counts.sum()
}

#[component]
pub fn KitPage() -> Element {
    let shown_count = shown_primitive_count();
    let count = count_label_of(shown_count, "primitive", "primitives");
    rsx! {
        document::Title { "{PAGE_TITLE}" }
        div { class: "flex flex-col gap-14",
            header { class: "flex flex-wrap items-end justify-between gap-4",
                div { class: "flex flex-col gap-1",
                    p { class: "text-primary-ink text-xs font-medium", "{count}" }
                    h1 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "Primitives"
                    }
                    p { class: "text-muted-foreground max-w-xl text-[13px] text-balance",
                        "Base UI behaviour, drawn on one design language."
                    }
                }
            }
            for group in KIT_GROUPS.iter() {
                KitGroupSection { key: "{group.id}", group }
            }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::model::{MOVE_FILTERS, Wallet};
use super::parts::{CARD, MoveItem};

const RECENT: usize = 5;

fn filter_segments() -> Vec<Segment> {
    let filters = MOVE_FILTERS.iter();
    let segments = filters.map(|filter| Segment::new(filter.0, filter.1));
    segments.collect()
}

#[component]
pub fn ActivityPage(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let rows = wallet.read().filtered_rows();
    let is_empty = rows.is_empty();
    let filter = wallet.read().move_filter;
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-3",
            h1 { class: "text-base font-semibold", "Activity" }
            Segments {
                label: "Kind",
                value: filter,
                segments: filter_segments(),
                on_value_change: move |id: String| wallet.write().change_filter(&id),
            }
        }
        section { "aria-label": "Transfers", class: cn(&[CARD, "p-1"]),
            if is_empty {
                p { class: "text-muted-foreground px-4 py-12 text-center text-[13px]", "Nothing of this kind yet." }
            }
            ul {
                for row in rows {
                    MoveItem { key: "{row.id}", row }
                }
            }
        }
    }
}

#[component]
pub fn RecentAside(wallet: Signal<Wallet>) -> Element {
    let rows = wallet.read().move_rows(RECENT);
    rsx! {
        aside {
            "aria-label": "Recent activity",
            class: "hidden w-88 shrink-0 overflow-y-auto py-6 pe-5 @5xl:block",
            h2 { class: "px-3 pb-2 text-sm font-medium", "Recent" }
            ul {
                for row in rows {
                    MoveItem { key: "{row.id}", row }
                }
            }
        }
    }
}

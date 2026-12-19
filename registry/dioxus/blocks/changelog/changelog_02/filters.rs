use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{FILTERS, TypeFilter, filter_key_of};
use super::groups::count_of_kind;
use super::session::is_pressed_on;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ITEM: &str = "h-7 gap-1.5 rounded-md px-2.5 text-xs";

fn filter_of(value: &str) -> Option<TypeFilter> {
    let filter = FILTERS
        .iter()
        .find(|candidate| filter_key_of(candidate.id) == value);
    filter.map(|filter| filter.id)
}

fn item_class_of(filter: TypeFilter, pressed: Option<&str>) -> String {
    let key = filter_key_of(filter);
    let is_pressed = is_pressed_on(pressed, "filter-", key);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&[ITEM, pressed_look])
}

/// The kinds of change, one pressed at a time, each with its count of entries.
#[component]
pub fn TypeFilters(
    filter: TypeFilter,
    pressed: Option<&'static str>,
    on_pick: EventHandler<TypeFilter>,
) -> Element {
    let key = filter_key_of(filter);
    let pressed_values = vec![key.to_string()];
    let change_filter = move |next_values: Vec<String>| {
        let Some(next) = next_values.first() else {
            return;
        };
        let Some(picked) = filter_of(next) else {
            return;
        };
        on_pick.call(picked);
    };
    rsx! {
        div { class: "relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0",
            ToggleGroup {
                aria_label: "Kind of change",
                value: pressed_values,
                on_value_change: change_filter,
                travel: true,
                size: ToggleSize::Sm,
                indicator_class: THUMB,
                class: "bg-foreground/[0.05] rounded-lg p-0.5",
                for item in FILTERS.iter() {
                    ToggleGroupItem {
                        key: "{filter_key_of(item.id)}",
                        value: filter_key_of(item.id),
                        class: item_class_of(item.id, pressed),
                        "{item.label}"
                        span { class: "text-muted-foreground tabular-nums", "{count_of_kind(item.id)}" }
                    }
                }
            }
        }
    }
}

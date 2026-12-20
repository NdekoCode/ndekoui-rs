use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{PERIODS, PeriodId, period_id_of, period_of};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ITEM: &str = "h-7 rounded-md px-2.5 text-xs";

fn item_class_of(pressed: Option<PeriodId>, period: PeriodId) -> String {
    let is_pressed = pressed == Some(period);
    cn(&[ITEM, pressed_quiet_of(is_pressed)])
}

/// The two periods of the figures as one switch with a thumb that travels.
/// Pressing the period already shown would leave nothing pressed: it stays.
#[component]
pub fn PeriodSwitch(
    value: PeriodId,
    pressed: Option<PeriodId>,
    on_value_change: EventHandler<PeriodId>,
) -> Element {
    let shown = period_of(value);
    let pressed_values = vec![shown.value.to_string()];
    let change = move |next_values: Vec<String>| {
        let Some(next_value) = next_values.first() else {
            return;
        };
        let Some(period) = period_id_of(next_value) else {
            return;
        };
        on_value_change.call(period);
    };
    rsx! {
        ToggleGroup {
            aria_label: "Period of the figures",
            value: pressed_values,
            on_value_change: change,
            travel: true,
            size: ToggleSize::Sm,
            indicator_class: THUMB,
            class: "bg-foreground/[0.05] rounded-lg p-0.5",
            for period in PERIODS.iter() {
                ToggleGroupItem {
                    key: "{period.value}",
                    value: period.value,
                    class: item_class_of(pressed, period.id),
                    "{period.label}"
                }
            }
        }
    }
}

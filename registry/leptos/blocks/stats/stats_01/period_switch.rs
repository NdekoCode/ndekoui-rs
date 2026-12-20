use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{PERIODS, Period, PeriodId, period_id_of, period_of};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ITEM: &str = "h-7 rounded-md px-2.5 text-xs";

fn item_of(period: &'static Period, pressed: Signal<Option<PeriodId>>) -> impl IntoView {
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(period.id);
        cn(&[ITEM, pressed_quiet_of(is_pressed)])
    });
    view! {
        <ToggleGroupItem value=period.value class=class>
            {period.label}
        </ToggleGroupItem>
    }
}

/// The two periods of the figures as one switch with a thumb that travels.
/// Pressing the period already shown would leave nothing pressed: it stays.
#[component]
pub fn PeriodSwitch(
    #[prop(into)] value: Signal<PeriodId>,
    pressed: Signal<Option<PeriodId>>,
    on_value_change: Callback<PeriodId>,
) -> impl IntoView {
    let pressed_values = Signal::derive(move || {
        let shown = period_of(value.get());
        vec![shown.value.to_string()]
    });
    let change = Callback::new(move |next_values: Vec<String>| {
        let Some(next_value) = next_values.first() else {
            return;
        };
        let Some(period) = period_id_of(next_value) else {
            return;
        };
        on_value_change.run(period);
    });
    let items = move || {
        let items = PERIODS.iter().map(|period| item_of(period, pressed));
        items.collect_view()
    };
    view! {
        <ToggleGroup
            attr:aria-label="Period of the figures"
            value=pressed_values
            on_value_change=change
            travel=true
            size=ToggleSize::Sm
            indicator_class=THUMB
            class="bg-foreground/[0.05] rounded-lg p-0.5"
        >
            {items}
        </ToggleGroup>
    }
}

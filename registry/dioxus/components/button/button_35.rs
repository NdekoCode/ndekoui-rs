use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

/// One alignment the group offers.
struct AlignOption {
    value: &'static str,
    label: &'static str,
}

const OPTIONS: [AlignOption; 3] = [
    AlignOption {
        value: "left",
        label: "Left",
    },
    AlignOption {
        value: "center",
        label: "Center",
    },
    AlignOption {
        value: "right",
        label: "Right",
    },
];

const INDICATOR_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const INDICATOR: &str = concat!(
    "absolute inset-0 -z-10 rounded-md bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 ",
    "dark:bg-foreground/[0.09] dark:ring-foreground/15",
);

const ITEM: &str = "relative h-7 flex-1 px-3 hover:bg-transparent data-pressed:bg-transparent";

fn indicator_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    INDICATOR_TRANSITION
}

fn is_selected_in(selection: &[String], value: &str) -> bool {
    selection.iter().any(|picked| picked == value)
}

/// A raised indicator that travels to the picked alignment, as a
/// `layoutId` does.
#[component]
fn Indicator(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: INDICATOR,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// Text alignment, the picked option raised on a sliding indicator.
#[component]
pub fn Button35() -> Element {
    let indicator = use_travel_group();
    let mut selection = use_signal(|| vec!["left".to_string()]);
    let should_reduce_motion = use_prefers_reduced_motion();
    let indicator_transition = indicator_transition_of(should_reduce_motion());
    let picked = selection();
    let value = picked.clone();
    let select_option = move |next_selection: Vec<String>| {
        let has_selection = !next_selection.is_empty();
        if has_selection {
            selection.set(next_selection);
        }
    };
    rsx! {
        ToggleGroup {
            value,
            on_value_change: select_option,
            aria_label: "Text alignment",
            class: "bg-foreground/[0.05] isolate flex w-full rounded-lg p-0.5",
            for option in OPTIONS.iter() {
                ToggleGroupItem { key: "{option.value}", value: option.value, class: ITEM,
                    if is_selected_in(&picked, option.value) {
                        Indicator {
                            travel: indicator,
                            transition: indicator_transition,
                        }
                    }
                    "{option.label}"
                }
            }
        }
    }
}

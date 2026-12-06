use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn Indicator(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class=INDICATOR></span> }
}

/// Text alignment, the picked option raised on a sliding indicator.
#[component]
pub fn Button35() -> impl IntoView {
    let indicator = use_travel_group();
    let selection = RwSignal::new(vec!["left".to_string()]);
    let should_reduce_motion = use_prefers_reduced_motion();
    let indicator_transition =
        Signal::derive(move || indicator_transition_of(should_reduce_motion.get()));
    let value = Signal::derive(move || selection.get());
    let select_option = move |next_selection: Vec<String>| {
        let has_selection = !next_selection.is_empty();
        if has_selection {
            selection.set(next_selection);
        }
    };
    // Drawn inside the group, so each item reads the group's value.
    let items = move || {
        let items = OPTIONS.iter().map(|option| {
            let is_selected = move || selection.with(|picked| is_selected_in(picked, option.value));
            let indicator_view = move || {
                is_selected().then(|| {
                    view! { <Indicator travel=indicator transition=indicator_transition /> }
                })
            };
            view! {
                <ToggleGroupItem value=option.value class=ITEM>
                    {indicator_view}
                    {option.label}
                </ToggleGroupItem>
            }
        });
        items.collect_view()
    };
    view! {
        <ToggleGroup
            value=value
            on_value_change=select_option
            attr:aria-label="Text alignment"
            class="bg-foreground/[0.05] isolate flex w-full rounded-lg p-0.5"
        >
            {items}
        </ToggleGroup>
    }
}

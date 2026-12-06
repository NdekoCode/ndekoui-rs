use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentOption {
    pub value: &'static str,
    pub label: &'static str,
}

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const TRACK: &str = "bg-foreground/[0.05] w-full rounded-lg p-0.5";

/// The option the group pressed, if it is one of `options`.
fn option_of(options: &[SegmentOption], next_values: &[String]) -> Option<SegmentOption> {
    let next_value = next_values.first()?;
    let mut candidates = options.iter();
    let found = candidates.find(|candidate| candidate.value == next_value);
    found.copied()
}

/// One choice out of a few on a segmented track: a raised thumb travels to
/// the picked segment.
#[component]
pub fn ChoiceSegments(
    value: &'static str,
    #[props(into)] options: Vec<SegmentOption>,
    on_value_change: EventHandler<&'static str>,
    /// Names the group for screen readers when no visible label points at
    /// it.
    #[props(into)]
    label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let pressed_values = vec![value.to_string()];
    let choices = options.clone();
    let change_value = move |next_values: Vec<String>| {
        let option = option_of(&choices, &next_values);
        if let Some(option) = option {
            on_value_change.call(option.value);
        }
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TRACK, &caller_classes]);
    rsx! {
        ToggleGroup {
            aria_label: label,
            value: pressed_values,
            on_value_change: change_value,
            travel: true,
            size: ToggleSize::Sm,
            indicator_class: THUMB,
            class: classes,
            for option in options {
                ToggleGroupItem {
                    key: "{option.value}",
                    value: option.value,
                    class: "flex-1 rounded-md",
                    "{option.label}"
                }
            }
        }
    }
}

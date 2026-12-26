use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const SEGMENTS: &str = "bg-foreground/[0.05] rounded-lg p-0.5";

const SEGMENT: &str = "h-6 flex-auto rounded-md px-2.5 text-xs";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub value: String,
    pub label: String,
    pub is_disabled: bool,
}

impl Segment {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            is_disabled: false,
        }
    }
}

fn picked_of(segments: &[Segment], next_values: &[String]) -> Option<String> {
    let next_value = next_values.first()?;
    let segment = segments
        .iter()
        .find(|candidate| &candidate.value == next_value)?;
    Some(segment.value.clone())
}

#[component]
pub fn Segments(
    #[props(into)] value: String,
    segments: Vec<Segment>,
    on_value_change: EventHandler<String>,
    #[props(into)] label: String,
    #[props(into)] class: Option<String>,
    #[props(into)] item_class: Option<String>,
) -> Element {
    let pressed_values = vec![value];
    let options = segments.clone();
    let change_value = move |next_values: Vec<String>| {
        let picked = picked_of(&options, &next_values);
        let Some(picked) = picked else {
            return;
        };
        on_value_change.call(picked);
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SEGMENTS, &caller_classes]);
    let item_caller_classes = item_class.unwrap_or_default();
    let item_classes = cn(&[SEGMENT, &item_caller_classes]);

    rsx! {
        ToggleGroup {
            aria_label: label,
            value: pressed_values,
            on_value_change: change_value,
            travel: true,
            size: ToggleSize::Sm,
            indicator_class: THUMB,
            class: classes,
            for segment in segments {
                ToggleGroupItem {
                    key: "{segment.value}",
                    value: segment.value.clone(),
                    disabled: segment.is_disabled,
                    class: item_classes.clone(),
                    "{segment.label}"
                }
            }
        }
    }
}

//! A segmented control: options side by side in a tray, one pressed at a
//! time, with a raised thumb that slides to the pressed one.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const SEGMENTS: &str = "bg-foreground/[0.05] rounded-lg p-0.5";

const SEGMENT: &str = "h-6 flex-auto rounded-md px-2.5 text-xs";

/// An option of `Segments`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub value: String,
    pub label: String,
    /// An option that cannot be picked yet stays in its place, dimmed.
    pub is_disabled: bool,
}

impl Segment {
    /// An option that can be picked.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            is_disabled: false,
        }
    }
}

/// The option a change presses: the first of `next_values`, when it is one
/// of `segments`. Pressing the pressed option again leaves it pressed.
fn picked_of(segments: &[Segment], next_values: &[String]) -> Option<String> {
    let next_value = next_values.first()?;
    let segment = segments
        .iter()
        .find(|candidate| &candidate.value == next_value)?;
    Some(segment.value.clone())
}

/// Options side by side, one pressed at a time: `value` is the pressed one,
/// and `on_value_change` gets the one pressed next. `label` names the group
/// for screen readers.
#[component]
pub fn Segments(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] segments: Signal<Vec<Segment>>,
    #[prop(into)] on_value_change: Callback<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] item_class: MaybeProp<String>,
) -> impl IntoView {
    let pressed_values = Signal::derive(move || {
        let pressed = value.get();
        vec![pressed]
    });
    let change_value = Callback::new(move |next_values: Vec<String>| {
        let options = segments.get_untracked();
        let picked = picked_of(&options, &next_values);
        let Some(picked) = picked else {
            return;
        };
        on_value_change.run(picked);
    });
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SEGMENTS, &caller_classes])
    });
    let item_classes = Signal::derive(move || {
        let caller_class = item_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SEGMENT, &caller_classes])
    });
    let segment_view = move |segment: Segment| {
        view! {
            <ToggleGroupItem value=segment.value disabled=segment.is_disabled class=item_classes>
                {segment.label}
            </ToggleGroupItem>
        }
    };

    view! {
        <ToggleGroup
            attr:aria-label=label
            value=pressed_values
            on_value_change=change_value
            travel=true
            size=ToggleSize::Sm
            indicator_class=THUMB
            class=classes
        >
            <For
                each=move || segments.get()
                key=|segment| segment.value.clone()
                children=segment_view
            />
        </ToggleGroup>
    }
}

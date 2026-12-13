//! One choice on a grey track, the raised thumb travelling to it.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

/// An option of `Segments`: its value and its label.
pub type Segment = (&'static str, &'static str);

/// The option a change presses: the first of `next_values`, when it is one
/// of `segments`.
fn picked_of(segments: &[Segment], next_values: &[String]) -> Option<&'static str> {
    let next_value = next_values.first()?;
    let segment = segments
        .iter()
        .find(|candidate| candidate.0 == next_value.as_str())?;
    Some(segment.0)
}

/// One choice on a grey track: the raised thumb travels to the segment
/// picked.
#[component]
pub fn Segments(
    #[prop(into)] value: Signal<&'static str>,
    segments: &'static [Segment],
    #[prop(into)] on_value_change: Callback<&'static str>,
    label: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let pressed_values = Signal::derive(move || vec![value.get().to_string()]);
    let change_value = Callback::new(move |next_values: Vec<String>| {
        let Some(picked) = picked_of(segments, &next_values) else {
            return;
        };
        on_value_change.run(picked);
    });
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["bg-foreground/[0.05] rounded-lg p-0.5", &caller_classes])
    });
    // Built inside the group, so each item finds it.
    let items = move || {
        segments
            .iter()
            .map(|(segment_value, segment_label)| {
                view! {
                    <ToggleGroupItem
                        value=*segment_value
                        class="h-6 flex-1 rounded-md px-2.5 text-xs"
                    >
                        {*segment_label}
                    </ToggleGroupItem>
                }
            })
            .collect_view()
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
            {items}
        </ToggleGroup>
    }
}

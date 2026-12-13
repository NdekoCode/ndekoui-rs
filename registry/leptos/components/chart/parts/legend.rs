use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_quiet_of;

const TOGGLE: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-7 cursor-pointer items-center gap-2 rounded-md px-1.5 text-xs outline-none";

const TOGGLE_MOTION: &str = "transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-[0.97]";

/// One series in the legend.
#[derive(Clone, Debug, PartialEq)]
pub struct LegendEntry {
    pub id: String,
    pub label: String,
    /// The colour of the mark. The label keeps a text colour.
    pub color: String,
    /// A series taken off the plot keeps its place and its colour, faded.
    pub is_off: bool,
}

fn key_opacity_of(is_off: bool) -> &'static str {
    if is_off {
        return "opacity-30";
    }
    ""
}

fn label_tone_of(is_off: bool) -> &'static str {
    if is_off {
        return "text-muted-foreground";
    }
    "text-foreground"
}

fn is_off_in(entries: &[LegendEntry], id: &str) -> bool {
    entries
        .iter()
        .find(|entry| entry.id == id)
        .is_some_and(|entry| entry.is_off)
}

/// The coloured mark of a series.
#[component]
fn LegendKey(color: String, #[prop(into)] is_off: Signal<bool>) -> impl IntoView {
    let classes = move || {
        cn(&[
            "h-0.5 w-3 shrink-0 rounded-full transition-opacity duration-150",
            key_opacity_of(is_off.get()),
        ])
    };
    view! {
        <span aria-hidden="true" class=classes style=format!("background-color:{color}")></span>
    }
}

/// The series of a chart by name and colour. With `on_toggle` each entry is a button that takes its
/// series off the plot and puts it back.
#[component]
pub fn Legend(
    #[prop(into)] entries: Signal<Vec<LegendEntry>>,
    /// What the list names, for screen readers.
    #[prop(into)]
    label: String,
    #[prop(into, optional)] on_toggle: Option<Callback<String>>,
    /// The entry a demonstration is pressing.
    #[prop(into, optional)]
    pressed_id: Signal<Option<String>>,
    #[prop(into, optional)] class: Option<String>,
) -> impl IntoView {
    let classes = cn(&[
        "-mx-1.5 flex flex-wrap gap-x-1 gap-y-0.5",
        class.as_deref().unwrap_or_default(),
    ]);
    view! {
        <ul aria-label=label class=classes>
            <For
                each=move || entries.get()
                key=|entry| entry.id.clone()
                children=move |entry| {
                    let id = StoredValue::new(entry.id.clone());
                    let is_off = Signal::derive(move || {
                        entries.with(|entries| id.with_value(|id| is_off_in(entries, id)))
                    });
                    let entry_label = entry.label.clone();
                    let color = entry.color.clone();
                    let Some(on_toggle) = on_toggle else {
                        return view! {
                            <li>
                                <span class="flex h-7 items-center gap-2 px-1.5 text-xs">
                                    <LegendKey color=color is_off=is_off />
                                    {entry_label}
                                </span>
                            </li>
                        }
                        .into_any();
                    };
                    let toggle_classes = move || {
                        let is_pressed = id.with_value(|id| pressed_id.get().as_deref() == Some(id.as_str()));
                        cn(&[
                            TOGGLE,
                            TOGGLE_MOTION,
                            label_tone_of(is_off.get()),
                            pressed_quiet_of(is_pressed),
                        ])
                    };
                    let is_pressed_on = move || (!is_off.get()).to_string();
                    view! {
                        <li>
                            <button
                                type="button"
                                aria-pressed=is_pressed_on
                                on:click=move |_| on_toggle.run(id.get_value())
                                class=toggle_classes
                            >
                                <LegendKey color=color is_off=is_off />
                                {entry_label}
                            </button>
                        </li>
                    }
                    .into_any()
                }
            />
        </ul>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PencilIcon;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;
use crate::components::ui::textarea::Textarea;

use super::glyphs::MoodGlyph;
use super::model::{ENERGIES, Energy, Journal, MOODS, Mood};

const MOOD: &str = "has-[:focus-visible]:ring-ring/25 relative flex min-w-0 cursor-pointer flex-col items-center gap-1 rounded-lg px-1 py-2 text-xs font-medium transition-colors duration-150 has-[:focus-visible]:ring-[3px] [&_svg]:size-5";

fn mood_look_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-primary/10 text-primary-ink";
    }
    "bg-foreground/[0.03] text-muted-foreground hover:bg-foreground/[0.06]"
}

fn energy_segments() -> Vec<Segment> {
    let labels = ENERGIES.into_iter().map(Energy::label);
    labels.map(|label| Segment::new(label, label)).collect()
}

#[component]
fn MoodChoice(mood: Mood, is_picked: bool) -> Element {
    rsx! {
        label { class: cn(&[MOOD, mood_look_of(is_picked)]),
            MoodGlyph { mood }
            "{mood.label()}"
            RadioGroupItem { value: mood.label(), aria_label: mood.label(), class: "sr-only" }
        }
    }
}

#[component]
fn EntryForm(journal: Signal<Journal>) -> Element {
    let mut journal = journal;
    let draft = journal.read().draft.clone();
    let error = journal.read().error.clone();
    let has_saved = journal.read().day().mood.is_some();
    let picked = draft.mood.map_or("", Mood::label);
    let save = move |event: FormEvent| {
        event.prevent_default();
        journal.write().save();
    };
    let change_sleep = move |values: Vec<f64>| {
        if let Some(hours) = values.first() {
            journal.write().draft.sleep = *hours;
        }
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: save,
            onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
            class: "mt-3 flex flex-col gap-5",
            div {
                RadioGroup {
                    value: picked,
                    aria_label: "How the day felt",
                    on_value_change: move |label: String| journal.write().pick_mood(&label),
                    class: "grid-cols-5 gap-1.5",
                    for mood in MOODS {
                        MoodChoice { key: "{mood.label()}", mood, is_picked: draft.mood == Some(mood) }
                    }
                }
                ErrorPresence { error }
            }
            div { class: "flex flex-col gap-3",
                div { class: "flex justify-between text-[13px]",
                    span { class: "font-medium", "Sleep" }
                    span { class: "tabular-nums", "{draft.sleep} hours" }
                }
                Slider {
                    value: vec![draft.sleep],
                    max: 12.0,
                    step: 0.5,
                    thumb_labels: vec!["Hours of sleep".to_string()],
                    on_value_change: change_sleep,
                }
            }
            div { class: "flex items-center justify-between gap-3",
                span { class: "text-[13px] font-medium", "Energy" }
                Segments {
                    label: "Energy",
                    value: draft.energy.label(),
                    segments: energy_segments(),
                    on_value_change: move |label: String| journal.write().draft.energy = Energy::named(&label),
                }
            }
            Textarea {
                aria_label: "A line about the day",
                placeholder: "A line about the day",
                rows: "3",
                value: draft.note,
                on_value_change: move |text: String| journal.write().draft.note = text,
            }
            div { class: "flex justify-end gap-2",
                if has_saved {
                    Button {
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| journal.write().cancel(),
                        "Cancel"
                    }
                }
                Button { r#type: "submit", "Save entry" }
            }
        }
    }
}

#[component]
fn SavedEntry(journal: Signal<Journal>) -> Element {
    let day = journal.read().day();
    let has_note = !day.note.is_empty();
    rsx! {
        div { class: "mt-3 flex flex-col gap-4 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none",
            if let Some(mood) = day.mood {
                div { class: "text-primary-ink flex items-center gap-2.5 [&_svg]:size-6",
                    MoodGlyph { mood }
                    p { class: "text-lg font-semibold", "{mood.label()}" }
                }
            }
            dl { class: "flex flex-col gap-2 text-[13px]",
                div { class: "flex justify-between",
                    dt { class: "text-muted-foreground", "Sleep" }
                    dd { class: "tabular-nums", "{day.sleep} hours" }
                }
                div { class: "flex justify-between",
                    dt { class: "text-muted-foreground", "Energy" }
                    dd { "{day.energy.label()}" }
                }
            }
            if has_note {
                p { class: "bg-foreground/[0.03] rounded-lg p-3 text-[13px] wrap-anywhere", "{day.note}" }
            }
        }
    }
}

#[component]
pub fn EntryCard(journal: Signal<Journal>) -> Element {
    let mut journal = journal;
    let is_editing = journal.read().is_editing;
    rsx! {
        section { "aria-label": "Entry", class: "bg-card hairline-ring ring-border min-w-0 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex h-7 items-center justify-between gap-3",
                h2 { class: "text-sm font-medium", "How the day felt" }
                if !is_editing {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| journal.write().is_editing = true,
                        PencilIcon {}
                        "Edit"
                    }
                }
            }
            if is_editing {
                EntryForm { journal }
            } else {
                SavedEntry { journal }
            }
        }
    }
}

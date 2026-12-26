use dioxus::prelude::*;

use ndekoui_dioxus::cn;

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::slider::Slider;

use super::data::{MODELS, Run, Settings, cost_label_of, cost_of, temperature_label_of};
use super::panel::{ENTER, HINT, PICK};

fn run_class_of(is_open: bool) -> String {
    let base = "flex w-full cursor-pointer flex-col gap-0.5 px-2.5 py-2";
    if is_open {
        return cn(&[PICK, ENTER, base, "bg-primary/10"]);
    }
    cn(&[PICK, ENTER, base, "hover:bg-foreground/5"])
}

fn run_line_of(run: &Run) -> String {
    let words = count_of(words_of(&run.text).len(), "word", None);
    let cost = cost_label_of(cost_of(run));
    if run.is_stopped {
        return format!("{words}, {cost}, stopped");
    }
    format!("{words}, {cost}")
}

fn run_title_of(run: &Run) -> String {
    let temperature = temperature_label_of(run.settings.temperature);
    format!(
        "Run {}, {} at {temperature}",
        run.number, run.settings.model
    )
}

#[component]
pub fn Controls(settings: Settings, is_locked: bool, on_change: EventHandler<Settings>) -> Element {
    let with_model = settings.clone();
    let with_temperature = settings.clone();
    let with_length = settings.clone();
    rsx! {
        section { "aria-label": "Settings", class: "flex flex-col gap-4",
            h2 { class: "text-[13px] font-medium", "Settings" }
            Select {
                value: Some(settings.model.clone()),
                disabled: is_locked,
                on_value_change: move |next: Option<String>| {
                    let current = with_model.clone();
                    let model = next.unwrap_or_else(|| current.model.clone());
                    on_change.call(Settings { model, ..current });
                },
                SelectTrigger { aria_label: "Model", class: "w-full", SelectValue {} }
                SelectContent {
                    for (name, price) in MODELS {
                        SelectItem { key: "{name}", value: name, "{name}, ${price} per million" }
                    }
                }
            }
            div { class: "flex flex-col gap-2.5",
                div { class: "flex justify-between text-[13px]",
                    span { "Temperature" }
                    span { class: "tabular-nums", {temperature_label_of(settings.temperature)} }
                }
                Slider {
                    value: vec![settings.temperature],
                    min: 0.0,
                    max: 1.5,
                    step: 0.1,
                    disabled: is_locked,
                    thumb_labels: vec!["Temperature".to_string()],
                    on_value_change: move |next: Vec<f64>| {
                        let temperature = next[0];
                        on_change.call(Settings { temperature, ..with_temperature.clone() });
                    },
                }
                p { class: HINT, "Above 0.9 the wording gets looser." }
            }
            div { class: "flex flex-col gap-2.5",
                div { class: "flex justify-between text-[13px]",
                    span { "Longest reply" }
                    span { class: "tabular-nums", "{settings.longest} words" }
                }
                Slider {
                    value: vec![settings.longest as f64],
                    min: 10.0,
                    max: 60.0,
                    step: 5.0,
                    disabled: is_locked,
                    thumb_labels: vec!["Longest reply in words".to_string()],
                    on_value_change: move |next: Vec<f64>| {
                        let longest = next[0] as usize;
                        on_change.call(Settings { longest, ..with_length.clone() });
                    },
                }
            }
        }
    }
}

#[component]
pub fn History(runs: Vec<Run>, open: Option<usize>, on_open: EventHandler<usize>) -> Element {
    rsx! {
        section { "aria-label": "Runs", class: "flex flex-col gap-1.5",
            h2 { class: "text-[13px] font-medium", "Runs" }
            if runs.is_empty() {
                p { class: HINT, "Each run is kept here with its settings." }
            }
            for run in runs.iter().rev().cloned() {
                button {
                    key: "{run.number}",
                    r#type: "button",
                    aria_pressed: "{open == Some(run.number)}",
                    class: run_class_of(open == Some(run.number)),
                    onclick: move |_| on_open.call(run.number),
                    span { class: "text-[13px]", {run_title_of(&run)} }
                    span { class: cn(&[HINT, "tabular-nums"]), {run_line_of(&run)} }
                }
            }
        }
    }
}

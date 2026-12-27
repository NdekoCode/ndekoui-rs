use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PlayIcon, StopIcon};

use crate::components::words::{count_of, words_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::label::Label;
use crate::components::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::slider::Slider;
use crate::components::textarea::Textarea;

use self::parts::panel::{HINT, PanelCard, WELL, use_steps};

const WORD_MS: u64 = 55;

const WARM_FROM: f64 = 0.7;

const START_PROMPT: &str = "Write a delivery notice for a parcel that is two days late.";

const OUTPUT: &str = "flex min-w-0 flex-col gap-3 p-3 transition-[background-color] duration-200";

struct Model {
    name: &'static str,
    word_factor: usize,
    calm: &'static str,
    warm: &'static str,
}

static MODELS: [Model; 3] = [
    Model {
        name: "Alder Small",
        word_factor: 1,
        calm: "Your parcel is two days late. It now arrives on Thursday before 6 pm. You do not need to do anything.",
        warm: "Small detour, sorry. Your parcel took the scenic road and lands on Thursday before 6 pm. Put the kettle on, we have the rest.",
    },
    Model {
        name: "Alder Large",
        word_factor: 2,
        calm: "We are sorry: your parcel left our depot late and is running two days behind. The new date is Thursday, before 6 pm. If nobody is home, the driver leaves it with a neighbour and sends you a note.",
        warm: "Somewhere between our depot and your door, a parcel lost track of time. We found it. It is two days behind, a little embarrassed, and due on Thursday before 6 pm. A neighbour can sign if you are out.",
    },
    Model {
        name: "Birch Mini",
        word_factor: 1,
        calm: "Delay notice. Expected on Thursday before 6 pm. Reply MOVE to choose another day.",
        warm: "Running late, not lost. See you on Thursday before 6 pm, or reply MOVE and pick a day that suits you better.",
    },
];

fn reply_of(model: usize, temperature: f64) -> &'static str {
    let chosen = &MODELS[model];
    if temperature >= WARM_FROM {
        return chosen.warm;
    }
    chosen.calm
}

fn model_index_of(name: &str) -> usize {
    let found = MODELS.iter().position(|model| model.name == name);
    found.unwrap_or_default()
}

fn shown_words_of(model: usize, temperature: f64, limit: usize, step: usize) -> Vec<String> {
    let words = words_of(reply_of(model, temperature));
    let factor = MODELS[model].word_factor;
    let arrived = step * factor;
    let shown = arrived.min(limit);
    words.into_iter().take(shown).collect()
}

fn length_of(model: usize, temperature: f64, limit: usize) -> usize {
    let words = words_of(reply_of(model, temperature));
    words.len().min(limit)
}

fn is_cut_of(model: usize, temperature: f64, limit: usize) -> bool {
    let words = words_of(reply_of(model, temperature));
    words.len() > limit
}

fn steps_needed(models: [usize; 2], temperature: f64, limit: usize) -> usize {
    let mut most = 0;
    for model in models {
        let length = length_of(model, temperature, limit);
        let factor = MODELS[model].word_factor;
        most = most.max(length.div_ceil(factor));
    }
    most
}

fn output_class_of(is_kept: bool) -> String {
    if is_kept {
        return cn(&[WELL, OUTPUT, "bg-primary/[0.07]"]);
    }
    cn(&[WELL, OUTPUT])
}

fn keep_label_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "Kept";
    }
    "Keep this reply"
}

fn side_label_of(side: usize) -> &'static str {
    if side == 0 {
        return "First model";
    }
    "Second model"
}

fn status_of(is_running: bool, has_output: bool, is_cut: bool, count: usize) -> String {
    let words = count_of(count, "word", None);
    if is_running {
        return format!("Writing, {words}");
    }
    if !has_output {
        return "Not run yet".to_string();
    }
    if is_cut {
        return format!("Cut at the limit, {words}");
    }
    format!("Done, {words}")
}

#[component]
fn Output(
    side: usize,
    model: usize,
    text: String,
    status: String,
    can_keep: bool,
    is_kept: bool,
    on_model: EventHandler<usize>,
    on_keep: EventHandler<()>,
) -> Element {
    let is_empty = text.is_empty();
    rsx! {
        div { class: output_class_of(is_kept),
            Select {
                value: Some(MODELS[model].name.to_string()),
                on_value_change: move |next: Option<String>| {
                    let name = next.unwrap_or_default();
                    on_model.call(model_index_of(&name));
                },
                SelectTrigger { aria_label: side_label_of(side), class: "w-full", SelectValue {} }
                SelectContent {
                    for option in MODELS.iter() {
                        SelectItem { key: "{option.name}", value: option.name, "{option.name}" }
                    }
                }
            }
            p { class: "min-h-32 text-[13px] leading-relaxed text-pretty",
                if is_empty {
                    span { class: "text-muted-foreground", "The reply appears here once you run the prompt." }
                } else {
                    "{text}"
                }
            }
            div { class: "mt-auto flex flex-wrap items-center justify-between gap-2",
                span { class: "text-muted-foreground text-xs tabular-nums", "{status}" }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    disabled: !can_keep,
                    aria_pressed: "{is_kept}",
                    onclick: move |_| on_keep.call(()),
                    {keep_label_of(is_kept)}
                }
            }
        }
    }
}

#[component]
pub fn AiStudio01() -> Element {
    let mut prompt = use_signal(|| START_PROMPT.to_string());
    let mut temperature = use_signal(|| 0.3);
    let mut limit = use_signal(|| 40_usize);
    let mut models = use_signal(|| [0_usize, 1_usize]);
    let mut step = use_signal(|| 0_usize);
    let mut is_running = use_signal(|| false);
    let mut kept = use_signal(|| None::<usize>);

    use_steps(is_running, WORD_MS, move || {
        let next = *step.peek() + 1;
        let needed = steps_needed(*models.peek(), *temperature.peek(), *limit.peek());
        step.set(next);
        if next >= needed {
            is_running.set(false);
        }
    });

    let mut reset = move || {
        step.set(0);
        is_running.set(false);
        kept.set(None);
    };
    let toggle_run = move |_| {
        if *is_running.peek() {
            is_running.set(false);
            return;
        }
        step.set(0);
        kept.set(None);
        is_running.set(true);
    };
    let has_prompt = !prompt.read().trim().is_empty();
    let has_output = step() > 0;
    let running = is_running();
    let can_keep = has_output && !running;
    let heat = temperature();
    let cap = limit();

    rsx! {
        PanelCard {
            class: "max-w-4xl",
            title: "Playground",
            hint: "One prompt, two models, the same settings.",
            note: "Simulated replies. The models are fictional.",
            action: rsx! {
                Button { disabled: !has_prompt, onclick: toggle_run,
                    if running {
                        StopIcon {}
                        "Stop"
                    } else {
                        PlayIcon {}
                        "Run prompt"
                    }
                }
            },
            div { class: "grid gap-4 md:grid-cols-[minmax(0,1fr)_15rem]",
                Label { class: "flex-col items-stretch gap-1.5",
                    "Prompt"
                    Textarea {
                        value: prompt(),
                        placeholder: "Ask both models something",
                        class: "min-h-28 font-normal",
                        on_value_change: move |text: String| {
                            prompt.set(text);
                            reset();
                        },
                    }
                }
                div { class: "flex flex-col gap-5",
                    div { class: "flex flex-col gap-2.5",
                        div { class: "flex justify-between text-[13px]",
                            span { "Temperature" }
                            span { class: "tabular-nums", "{heat:.1}" }
                        }
                        Slider {
                            value: vec![heat],
                            min: 0.0,
                            max: 1.0,
                            step: 0.1,
                            thumb_labels: vec!["Temperature".to_string()],
                            on_value_change: move |next: Vec<f64>| {
                                temperature.set(next[0]);
                                reset();
                            },
                        }
                        p { class: HINT, "Higher values take more freedom with the wording." }
                    }
                    div { class: "flex flex-col gap-2.5",
                        div { class: "flex justify-between text-[13px]",
                            span { "Longest reply" }
                            span { class: "tabular-nums", {count_of(cap, "word", None)} }
                        }
                        Slider {
                            value: vec![cap as f64],
                            min: 10.0,
                            max: 60.0,
                            step: 5.0,
                            thumb_labels: vec!["Longest reply in words".to_string()],
                            on_value_change: move |next: Vec<f64>| {
                                limit.set(next[0] as usize);
                                reset();
                            },
                        }
                    }
                }
            }
            div { class: "grid gap-2 sm:grid-cols-2",
                for side in 0..2 {
                    {
                        let model = models()[side];
                        let words = shown_words_of(model, heat, cap, step());
                        let is_cut = is_cut_of(model, heat, cap);
                        let status = status_of(running, has_output, is_cut, words.len());
                        rsx! {
                            Output {
                                key: "{side}",
                                side,
                                model,
                                text: words.join(" "),
                                status,
                                can_keep,
                                is_kept: kept() == Some(side),
                                on_model: move |next: usize| {
                                    models.write()[side] = next;
                                    reset();
                                },
                                on_keep: move |_| kept.set(Some(side)),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

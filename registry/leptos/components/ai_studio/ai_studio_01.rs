use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PlayIcon, StopIcon};

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::slider::Slider;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{HINT, PanelCard, WELL, use_steps};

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
    model: Signal<usize>,
    text: Signal<String>,
    status: Signal<String>,
    can_keep: Signal<bool>,
    is_kept: Signal<bool>,
    on_model: Callback<usize>,
    on_keep: Callback<()>,
) -> impl IntoView {
    let picked = Signal::derive(move || Some(MODELS[model.get()].name.to_string()));
    let change_model = move |next: Option<String>| {
        let name = next.unwrap_or_default();
        on_model.run(model_index_of(&name));
    };
    let options = move || {
        let options = MODELS.iter().map(|option| {
            view! { <SelectItem value=option.name>{option.name}</SelectItem> }
        });
        options.collect_view()
    };
    let is_empty = move || text.with(String::is_empty);
    let cannot_keep = Signal::derive(move || !can_keep.get());
    let keep = move |_: ev::MouseEvent| on_keep.run(());
    view! {
        <div class=move || output_class_of(is_kept.get())>
            <Select value=picked on_value_change=change_model>
                <SelectTrigger attr:aria-label=side_label_of(side) class="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{options}</SelectContent>
            </Select>
            <p class="min-h-32 text-[13px] leading-relaxed text-pretty">
                <Show when=is_empty fallback=move || text.get()>
                    <span class="text-muted-foreground">
                        "The reply appears here once you run the prompt."
                    </span>
                </Show>
            </p>
            <div class="mt-auto flex flex-wrap items-center justify-between gap-2">
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || status.get()}
                </span>
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    disabled=cannot_keep
                    attr:aria-pressed=move || is_kept.get().to_string()
                    on_click=keep
                >
                    {move || keep_label_of(is_kept.get())}
                </Button>
            </div>
        </div>
    }
}

#[component]
pub fn AiStudio01() -> impl IntoView {
    let prompt = RwSignal::new(START_PROMPT.to_string());
    let temperature = RwSignal::new(0.3);
    let limit = RwSignal::new(40_usize);
    let models = RwSignal::new([0_usize, 1_usize]);
    let step = RwSignal::new(0_usize);
    let is_running = RwSignal::new(false);
    let kept = RwSignal::new(None::<usize>);

    use_steps(is_running, WORD_MS, move || {
        let next = step.get_untracked() + 1;
        let needed = steps_needed(
            models.get_untracked(),
            temperature.get_untracked(),
            limit.get_untracked(),
        );
        step.set(next);
        if next >= needed {
            is_running.set(false);
        }
    });

    let reset = move || {
        step.set(0);
        is_running.set(false);
        kept.set(None);
    };
    let toggle_run = move |_: ev::MouseEvent| {
        if is_running.get_untracked() {
            is_running.set(false);
            return;
        }
        step.set(0);
        kept.set(None);
        is_running.set(true);
    };
    let change_prompt = move |text: String| {
        prompt.set(text);
        reset();
    };
    let change_temperature = move |next: Vec<f64>| {
        temperature.set(next[0]);
        reset();
    };
    let change_limit = move |next: Vec<f64>| {
        limit.set(next[0] as usize);
        reset();
    };
    let has_no_prompt = Signal::derive(move || prompt.with(|text| text.trim().is_empty()));
    let has_output = move || step.get() > 0;
    let can_keep = Signal::derive(move || {
        let is_idle = !is_running.get();
        has_output() && is_idle
    });
    let temperature_value = Signal::derive(move || vec![temperature.get()]);
    let limit_value = Signal::derive(move || vec![limit.get() as f64]);

    let output = move |side: usize| {
        let model = Signal::derive(move || models.get()[side]);
        let words = move || shown_words_of(model.get(), temperature.get(), limit.get(), step.get());
        let text = Signal::derive(move || words().join(" "));
        let status = Signal::derive(move || {
            let is_cut = is_cut_of(model.get(), temperature.get(), limit.get());
            status_of(is_running.get(), has_output(), is_cut, words().len())
        });
        let is_kept = Signal::derive(move || kept.get() == Some(side));
        let on_model = Callback::new(move |next: usize| {
            models.update(|current| current[side] = next);
            reset();
        });
        let on_keep = Callback::new(move |()| kept.set(Some(side)));
        view! {
            <Output
                side=side
                model=model
                text=text
                status=status
                can_keep=can_keep
                is_kept=is_kept
                on_model=on_model
                on_keep=on_keep
            />
        }
    };

    view! {
        <PanelCard
            class="max-w-4xl"
            title="Playground"
            hint="One prompt, two models, the same settings."
            note="Simulated replies. The models are fictional."
            action=move || {
                view! {
                    <Button disabled=has_no_prompt on_click=toggle_run>
                        <Show
                            when=move || is_running.get()
                            fallback=|| {
                                view! {
                                    <PlayIcon />
                                    "Run prompt"
                                }
                            }
                        >
                            <StopIcon />
                            "Stop"
                        </Show>
                    </Button>
                }
            }
        >
            <div class="grid gap-4 md:grid-cols-[minmax(0,1fr)_15rem]">
                <Label class="flex-col items-stretch gap-1.5">
                    "Prompt"
                    <Textarea
                        value=prompt
                        attr:placeholder="Ask both models something"
                        class="min-h-28 font-normal"
                        on_value_change=change_prompt
                    />
                </Label>
                <div class="flex flex-col gap-5">
                    <div class="flex flex-col gap-2.5">
                        <div class="flex justify-between text-[13px]">
                            <span>"Temperature"</span>
                            <span class="tabular-nums">
                                {move || format!("{:.1}", temperature.get())}
                            </span>
                        </div>
                        <Slider
                            value=temperature_value
                            min=0.0
                            max=1.0
                            step=0.1
                            thumb_labels=vec!["Temperature".to_string()]
                            on_value_change=change_temperature
                        />
                        <p class=HINT>"Higher values take more freedom with the wording."</p>
                    </div>
                    <div class="flex flex-col gap-2.5">
                        <div class="flex justify-between text-[13px]">
                            <span>"Longest reply"</span>
                            <span class="tabular-nums">
                                {move || count_of(limit.get(), "word", None)}
                            </span>
                        </div>
                        <Slider
                            value=limit_value
                            min=10.0
                            max=60.0
                            step=5.0
                            thumb_labels=vec!["Longest reply in words".to_string()]
                            on_value_change=change_limit
                        />
                    </div>
                </div>
            </div>
            <div class="grid gap-2 sm:grid-cols-2">{output(0)} {output(1)}</div>
        </PanelCard>
    }
}

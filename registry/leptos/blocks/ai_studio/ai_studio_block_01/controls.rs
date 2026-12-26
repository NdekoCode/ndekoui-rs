use leptos::prelude::*;

use ndekoui_leptos::cn;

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
pub fn Controls(settings: RwSignal<Settings>, is_locked: Signal<bool>) -> impl IntoView {
    let model = Signal::derive(move || Some(settings.get().model));
    let temperature = move || settings.with(|current| current.temperature);
    let longest = move || settings.with(|current| current.longest);
    let temperature_value = Signal::derive(move || vec![temperature()]);
    let longest_value = Signal::derive(move || vec![longest() as f64]);
    let change_model = move |next: Option<String>| {
        if let Some(model) = next {
            settings.update(|current| current.model = model);
        }
    };
    let change_temperature =
        move |next: Vec<f64>| settings.update(|current| current.temperature = next[0]);
    let change_longest =
        move |next: Vec<f64>| settings.update(|current| current.longest = next[0] as usize);
    let options = move || {
        let options = MODELS.into_iter().map(|(name, price)| {
            view! { <SelectItem value=name>{format!("{name}, ${price} per million")}</SelectItem> }
        });
        options.collect_view()
    };
    view! {
        <section aria-label="Settings" class="flex flex-col gap-4">
            <h2 class="text-[13px] font-medium">"Settings"</h2>
            <Select value=model disabled=is_locked on_value_change=change_model>
                <SelectTrigger attr:aria-label="Model" class="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{options}</SelectContent>
            </Select>
            <div class="flex flex-col gap-2.5">
                <div class="flex justify-between text-[13px]">
                    <span>"Temperature"</span>
                    <span class="tabular-nums">{move || temperature_label_of(temperature())}</span>
                </div>
                <Slider
                    value=temperature_value
                    min=0.0
                    max=1.5
                    step=0.1
                    disabled=is_locked
                    thumb_labels=vec!["Temperature".to_string()]
                    on_value_change=change_temperature
                />
                <p class=HINT>"Above 0.9 the wording gets looser."</p>
            </div>
            <div class="flex flex-col gap-2.5">
                <div class="flex justify-between text-[13px]">
                    <span>"Longest reply"</span>
                    <span class="tabular-nums">{move || format!("{} words", longest())}</span>
                </div>
                <Slider
                    value=longest_value
                    min=10.0
                    max=60.0
                    step=5.0
                    disabled=is_locked
                    thumb_labels=vec!["Longest reply in words".to_string()]
                    on_value_change=change_longest
                />
            </div>
        </section>
    }
}

#[component]
pub fn History(
    runs: RwSignal<Vec<Run>>,
    open: Signal<Option<usize>>,
    #[prop(into)] on_open: Callback<usize>,
) -> impl IntoView {
    let newest_first = move || {
        let mut current = runs.get();
        current.reverse();
        current
    };
    let run_view = move |run: Run| {
        let number = run.number;
        let is_open = move || open.get() == Some(number);
        view! {
            <button
                type="button"
                aria-pressed=move || is_open().to_string()
                class=move || run_class_of(is_open())
                on:click=move |_| on_open.run(number)
            >
                <span class="text-[13px]">{run_title_of(&run)}</span>
                <span class=cn(&[HINT, "tabular-nums"])>{run_line_of(&run)}</span>
            </button>
        }
    };
    view! {
        <section aria-label="Runs" class="flex flex-col gap-1.5">
            <h2 class="text-[13px] font-medium">"Runs"</h2>
            <Show when=move || runs.with(Vec::is_empty)>
                <p class=HINT>"Each run is kept here with its settings."</p>
            </Show>
            <For each=newest_first key=|run| run.number children=run_view />
        </section>
    }
}

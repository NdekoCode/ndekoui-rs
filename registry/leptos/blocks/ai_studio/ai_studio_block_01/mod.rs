pub mod controls;
pub mod data;
pub mod panel;

use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PlayIcon, SquareIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::textarea::Textarea;

use self::controls::{Controls, History};

use self::data::{Run, is_cut, reply_of, starting_prompts, starting_settings};

use self::panel::{HINT, PICK, WELL, use_steps};

const WORD_MS: u64 = 55;

const COLUMN: &str = "bg-card hairline-ring ring-border flex min-w-0 flex-col gap-4 rounded-xl p-4";

fn prompt_class_of(is_open: bool) -> String {
    let base = "cursor-pointer px-2.5 py-2 text-[13px] whitespace-nowrap disabled:cursor-not-allowed disabled:opacity-60";
    if is_open {
        return cn(&[PICK, base, "bg-primary/10 font-medium"]);
    }
    cn(&[PICK, base, "hover:bg-foreground/5"])
}

fn output_title_of(run: Option<&Run>, is_running: bool) -> String {
    if is_running {
        return "Writing".to_string();
    }
    match run {
        Some(run) => format!("Output of run {}", run.number),
        None => "Output".to_string(),
    }
}

fn ending_of(run: &Run) -> &'static str {
    let words = run.text.split_whitespace().count();
    if run.is_stopped {
        return "You stopped this run.";
    }
    if is_cut(run.prompt, &run.settings, words) {
        return "Cut at the longest reply. Raise it to read the end.";
    }
    "The reply is complete."
}

fn run_numbered(runs: &[Run], number: Option<usize>) -> Option<Run> {
    let number = number?;
    let found = runs.iter().find(|run| run.number == number);
    found.cloned()
}

#[component]
pub fn AiStudioBlock01() -> impl IntoView {
    let prompts = RwSignal::new(starting_prompts());
    let open_prompt = RwSignal::new(0_usize);
    let settings = RwSignal::new(starting_settings());
    let runs = RwSignal::new(Vec::<Run>::new());
    let open_run = RwSignal::new(None::<usize>);
    let written = RwSignal::new(0_usize);
    let is_running = RwSignal::new(false);
    let system =
        Signal::derive(move || prompts.with(|current| current[open_prompt.get()].system.clone()));
    let input =
        Signal::derive(move || prompts.with(|current| current[open_prompt.get()].input.clone()));
    let is_blank = Signal::derive(move || input.with(|text| text.trim().is_empty()));
    let shown_run = Memo::new(move |_| runs.with(|current| run_numbered(current, open_run.get())));
    let live_text = move || {
        let words = settings.with(|current| reply_of(open_prompt.get(), current));
        let count = written.get().min(words.len());
        words[..count].join(" ")
    };
    let title = move || shown_run.with(|run| output_title_of(run.as_ref(), is_running.get()));

    let finish = move |is_stopped: bool| {
        let current = settings.get_untracked();
        let prompt = open_prompt.get_untracked();
        let words = reply_of(prompt, &current);
        let count = written.get_untracked().min(words.len());
        let number = runs.with_untracked(Vec::len) + 1;
        let run = Run {
            number,
            prompt,
            settings: current,
            text: words[..count].join(" "),
            is_stopped,
        };
        is_running.set(false);
        runs.update(|entries| entries.push(run));
        open_run.set(Some(number));
    };
    use_steps(is_running, WORD_MS, move || {
        let prompt = open_prompt.get_untracked();
        let total = settings.with_untracked(|current| reply_of(prompt, current).len());
        let next = written.get_untracked() + 1;
        written.set(next);
        if next >= total {
            finish(false);
        }
    });
    let start = move |_: ev::MouseEvent| {
        written.set(0);
        open_run.set(None);
        is_running.set(true);
    };
    let stop = move |_: ev::MouseEvent| finish(true);
    let show_run = move |number: usize| {
        let found = runs.with_untracked(|current| run_numbered(current, Some(number)));
        let is_busy = is_running.get_untracked();
        let Some(run) = found.filter(|_| !is_busy) else {
            return;
        };
        open_prompt.set(run.prompt);
        settings.set(run.settings);
        open_run.set(Some(number));
    };
    let change_system = move |next: String| {
        let index = open_prompt.get_untracked();
        prompts.update(|current| current[index].system = next);
    };
    let change_input = move |next: String| {
        let index = open_prompt.get_untracked();
        prompts.update(|current| current[index].input = next);
    };
    let names = starting_prompts().into_iter().enumerate();
    let entries = names.map(move |(place, entry)| {
        let is_open = move || open_prompt.get() == place;
        let choose = move |_: ev::MouseEvent| {
            open_prompt.set(place);
            open_run.set(None);
        };
        view! {
            <button
                type="button"
                aria-current=move || is_open().then_some("true")
                disabled=move || is_running.get()
                class=move || prompt_class_of(is_open())
                on:click=choose
            >
                {entry.name}
            </button>
        }
    });
    let run_button = move || {
        view! {
            <Button disabled=is_blank on_click=start>
                <PlayIcon />
                "Run prompt"
            </Button>
        }
    };
    let copy = move || {
        let run = shown_run.get()?;
        Some(view! { <CopyButton text=run.text label="Copy the output" /> })
    };
    let output = move || {
        if is_running.get() {
            let line = view! {
                <p class="text-[13px] leading-relaxed text-pretty">{live_text}</p>
            };
            return line.into_any();
        }
        match shown_run.get() {
            Some(run) => {
                let ending = ending_of(&run);
                view! {
                    <p class="text-[13px] leading-relaxed text-pretty">{run.text}</p>
                    <p class=HINT>{ending}</p>
                }
                .into_any()
            }
            None => view! { <p class=HINT>"Run the prompt to read the reply here."</p> }.into_any(),
        }
    };

    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full">
            <div class="mx-auto flex max-w-7xl flex-col gap-5 p-4 @3xl:p-6">
                <header class="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <h1 class="text-lg font-semibold">"Playground"</h1>
                        <p class="text-muted-foreground text-[13px]">
                            "Write a prompt, run it, and go back to any earlier run."
                        </p>
                    </div>
                    <p class=HINT>"Fictional models, simulated replies."</p>
                </header>
                <div class="grid gap-4 @4xl:grid-cols-[11rem_minmax(0,1fr)_16rem] @4xl:items-start">
                    <nav
                        aria-label="Prompts"
                        class="-mx-4 flex gap-1 overflow-x-auto px-4 @4xl:mx-0 @4xl:flex-col @4xl:px-0"
                    >
                        {entries.collect_view()}
                    </nav>
                    <main class=COLUMN>
                        <div class="flex flex-col gap-1.5">
                            <span class="text-[13px] font-medium">"Instructions"</span>
                            <Textarea
                                value=system
                                attr:aria-label="Instructions"
                                attr:disabled=is_running
                                on_value_change=change_system
                            />
                        </div>
                        <div class="flex flex-col gap-1.5">
                            <span class="text-[13px] font-medium">"Message"</span>
                            <Textarea
                                value=input
                                attr:aria-label="Message"
                                class="min-h-24"
                                attr:disabled=is_running
                                on_value_change=change_input
                            />
                        </div>
                        <div class="flex justify-end">
                            <Show when=move || is_running.get() fallback=run_button>
                                <Button variant=ButtonVariant::Outline on_click=stop>
                                    <SquareIcon />
                                    "Stop"
                                </Button>
                            </Show>
                        </div>
                        <section
                            aria-label="Output"
                            class=cn(&[WELL, "flex min-h-44 flex-col gap-2 p-4"])
                        >
                            <div class="flex min-h-7 items-center justify-between gap-2">
                                <h2 role="status" class="text-[13px] font-medium">
                                    {title}
                                </h2>
                                {copy}
                            </div>
                            {output}
                        </section>
                    </main>
                    <aside class="flex min-w-0 flex-col gap-4">
                        <div class=COLUMN>
                            <Controls settings=settings is_locked=is_running.into() />
                        </div>
                        <div class=COLUMN>
                            <History runs=runs open=open_run.into() on_open=show_run />
                        </div>
                    </aside>
                </div>
            </div>
        </div>
    }
}

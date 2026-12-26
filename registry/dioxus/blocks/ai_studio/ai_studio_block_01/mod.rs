pub mod controls;
pub mod data;
pub mod panel;

use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PlayIcon, SquareIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::textarea::Textarea;

use self::controls::{Controls, History};

use self::data::{Run, Settings, is_cut, reply_of, starting_prompts, starting_settings};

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
pub fn AiStudioBlock01() -> Element {
    let mut prompts = use_signal(starting_prompts);
    let mut open_prompt = use_signal(|| 0_usize);
    let mut settings = use_signal(starting_settings);
    let mut runs = use_signal(Vec::<Run>::new);
    let mut open_run = use_signal(|| None::<usize>);
    let mut written = use_signal(|| 0_usize);
    let mut is_running = use_signal(|| false);
    let index = open_prompt();
    let running = is_running();
    let prompt = prompts.read()[index].clone();
    let shown_run = run_numbered(&runs.read(), open_run());
    let live_words = reply_of(index, &settings.read());
    let live_text = live_words[..written().min(live_words.len())].join(" ");
    let is_blank = prompt.input.trim().is_empty();

    let mut finish = move |is_stopped: bool| {
        let words = reply_of(*open_prompt.peek(), &settings.peek());
        let count = (*written.peek()).min(words.len());
        let number = runs.peek().len() + 1;
        let run = Run {
            number,
            prompt: *open_prompt.peek(),
            settings: settings.peek().clone(),
            text: words[..count].join(" "),
            is_stopped,
        };
        is_running.set(false);
        runs.write().push(run);
        open_run.set(Some(number));
    };
    use_steps(is_running, WORD_MS, move || {
        let total = reply_of(*open_prompt.peek(), &settings.peek()).len();
        let next = *written.peek() + 1;
        written.set(next);
        if next >= total {
            finish(false);
        }
    });
    let start = move |_| {
        written.set(0);
        open_run.set(None);
        is_running.set(true);
    };
    let show_run = move |number: usize| {
        let found = run_numbered(&runs.peek(), Some(number));
        let is_busy = *is_running.peek();
        let Some(run) = found.filter(|_| !is_busy) else {
            return;
        };
        open_prompt.set(run.prompt);
        settings.set(run.settings);
        open_run.set(Some(number));
    };

    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex max-w-7xl flex-col gap-5 p-4 @3xl:p-6",
                header { class: "flex flex-wrap items-end justify-between gap-3",
                    div {
                        h1 { class: "text-lg font-semibold", "Playground" }
                        p { class: "text-muted-foreground text-[13px]", "Write a prompt, run it, and go back to any earlier run." }
                    }
                    p { class: HINT, "Fictional models, simulated replies." }
                }
                div { class: "grid gap-4 @4xl:grid-cols-[11rem_minmax(0,1fr)_16rem] @4xl:items-start",
                    nav { "aria-label": "Prompts", class: "-mx-4 flex gap-1 overflow-x-auto px-4 @4xl:mx-0 @4xl:flex-col @4xl:px-0",
                        for (place, entry) in prompts.read().iter().enumerate() {
                            button {
                                key: "{entry.name}",
                                r#type: "button",
                                aria_current: (place == index).then_some("true"),
                                disabled: running,
                                class: prompt_class_of(place == index),
                                onclick: move |_| {
                                    open_prompt.set(place);
                                    open_run.set(None);
                                },
                                "{entry.name}"
                            }
                        }
                    }
                    main { class: COLUMN,
                        div { class: "flex flex-col gap-1.5",
                            span { class: "text-[13px] font-medium", "Instructions" }
                            Textarea {
                                value: prompt.system.clone(),
                                aria_label: "Instructions",
                                disabled: running,
                                on_value_change: move |next: String| prompts.write()[index].system = next,
                            }
                        }
                        div { class: "flex flex-col gap-1.5",
                            span { class: "text-[13px] font-medium", "Message" }
                            Textarea {
                                value: prompt.input.clone(),
                                aria_label: "Message",
                                class: "min-h-24",
                                disabled: running,
                                on_value_change: move |next: String| prompts.write()[index].input = next,
                            }
                        }
                        div { class: "flex justify-end",
                            if running {
                                Button { variant: ButtonVariant::Outline, onclick: move |_| finish(true),
                                    SquareIcon {}
                                    "Stop"
                                }
                            } else {
                                Button { disabled: is_blank, onclick: start,
                                    PlayIcon {}
                                    "Run prompt"
                                }
                            }
                        }
                        section { "aria-label": "Output", class: cn(&[WELL, "flex min-h-44 flex-col gap-2 p-4"]),
                            div { class: "flex min-h-7 items-center justify-between gap-2",
                                h2 { role: "status", class: "text-[13px] font-medium", {output_title_of(shown_run.as_ref(), running)} }
                                if let Some(run) = shown_run.clone() {
                                    CopyButton { text: run.text, label: "Copy the output" }
                                }
                            }
                            if running {
                                p { class: "text-[13px] leading-relaxed text-pretty", "{live_text}" }
                            } else if let Some(run) = shown_run {
                                p { class: "text-[13px] leading-relaxed text-pretty", "{run.text}" }
                                p { class: HINT, {ending_of(&run)} }
                            } else {
                                p { class: HINT, "Run the prompt to read the reply here." }
                            }
                        }
                    }
                    aside { class: "flex min-w-0 flex-col gap-4",
                        div { class: COLUMN,
                            Controls {
                                settings: settings(),
                                is_locked: running,
                                on_change: move |next: Settings| settings.set(next),
                            }
                        }
                        div { class: COLUMN,
                            History { runs: runs(), open: open_run(), on_open: show_run }
                        }
                    }
                }
            }
        }
    }
}

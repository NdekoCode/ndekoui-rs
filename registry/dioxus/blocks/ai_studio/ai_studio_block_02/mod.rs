pub mod data;
pub mod panel;
pub mod trend;

use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, ChevronDownIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use self::data::{
    CASES, CHANGES, DATES, RUNS, TOPICS, broken_in, cases_in, failing_in, fixed_in, passed_in,
    rate_of,
};
use self::panel::{ENTER, HINT, Meter, PICK, PanelCard, WELL};
use self::trend::{Trend, percent};

const LAST_RUN: usize = RUNS - 1;

fn topic_segments() -> Vec<Segment> {
    let mut segments = vec![Segment::new("all", "All")];
    for topic in TOPICS {
        segments.push(Segment::new(topic, topic));
    }
    segments
}

fn change_line_of(run: usize, topic: &str) -> String {
    if run == 0 {
        return "Nothing to compare yet".to_string();
    }
    let difference = rate_of(run, topic) - rate_of(run - 1, topic);
    let points = difference.abs();
    if points < 0.5 {
        return "Same as the run before".to_string();
    }
    if difference > 0.0 {
        return format!("{points:.0} points above the run before");
    }
    format!("{points:.0} points below the run before")
}

fn passed_line_of(run: usize, topic: &str) -> String {
    let passed = passed_in(run, topic);
    let total = cases_in(topic);
    format!("{passed} of {total} cases passed")
}

fn run_title_of(run: usize) -> String {
    let number = run + 1;
    format!("Run {number}, {}", DATES[run])
}

fn case_names_of(cases: &[usize]) -> String {
    if cases.is_empty() {
        return "None".to_string();
    }
    let names = cases.iter().map(|index| CASES[*index].ask);
    names.collect::<Vec<&str>>().join(", ")
}

fn failing_line_of(count: usize) -> String {
    if count == 0 {
        return "Every case passes in this run.".to_string();
    }
    let cases = count_of(count, "case", None);
    format!("{cases} to look at")
}

fn chevron_class_of(is_open: bool) -> &'static str {
    if is_open {
        return "text-muted-foreground size-4 rotate-180 transition-transform duration-150";
    }
    "text-muted-foreground size-4 transition-transform duration-150"
}

fn failing_since(case: usize, run: usize) -> usize {
    let mut since = run;
    while since > 0 && !data::has_passed(&CASES[case], since - 1) {
        since -= 1;
    }
    since
}

fn since_line_of(case: usize, run: usize) -> String {
    let since = failing_since(case, run);
    if since == run {
        return "New in this run".to_string();
    }
    let number = since + 1;
    format!("Fails since run {number}")
}

#[component]
fn FailingCase(case: usize, run: usize, is_open: bool, on_toggle: EventHandler<usize>) -> Element {
    let entry = &CASES[case];
    rsx! {
        li { class: cn(&[WELL, ENTER]),
            button {
                r#type: "button",
                aria_expanded: "{is_open}",
                class: cn(&[PICK, "flex w-full cursor-pointer items-center gap-3 px-3 py-2.5"]),
                onclick: move |_| on_toggle.call(case),
                span { class: "min-w-0 flex-1",
                    span { class: "block text-[13px] font-medium", "{entry.ask}" }
                    span { class: cn(&[HINT, "block"]), "{entry.topic}. {since_line_of(case, run)}" }
                }
                ChevronDownIcon { class: chevron_class_of(is_open) }
            }
            if is_open {
                dl { class: cn(&[ENTER, "grid gap-3 px-3 pb-3 text-[13px] @2xl:grid-cols-2"]),
                    div {
                        dt { class: HINT, "Expected" }
                        dd { "{entry.expected}" }
                    }
                    div {
                        dt { class: HINT, "Got" }
                        dd { "{entry.got}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AiStudioBlock02() -> Element {
    let mut topic = use_signal(|| "all".to_string());
    let mut run = use_signal(|| LAST_RUN);
    let mut open_case = use_signal(|| None::<usize>);
    let current = run();
    let name = topic();
    let failing = failing_in(current, &name);
    let fixed = fixed_in(current, &name);
    let broken = broken_in(current, &name);

    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:p-6",
                header { class: "flex flex-wrap items-end justify-between gap-3",
                    div {
                        h1 { class: "text-lg font-semibold", "Shop assistant, evaluation" }
                        p { class: "text-muted-foreground text-[13px]", "Twelve questions, asked again after each change." }
                    }
                    Segments {
                        value: name.clone(),
                        segments: topic_segments(),
                        label: "Topic",
                        on_value_change: move |next: String| topic.set(next),
                    }
                }
                div { class: "grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_20rem] @4xl:items-start",
                    PanelCard { title: "Cases passed, run after run", hint: "Choose a run to read it.",
                        Trend { topic: name.clone(), open: current, on_open: move |next: usize| run.set(next) }
                    }
                    PanelCard { title: run_title_of(current), hint: CHANGES[current],
                        div { "aria-live": "polite",
                            p { class: "text-3xl font-semibold tabular-nums", {percent(rate_of(current, &name))} }
                            p { class: HINT, {change_line_of(current, &name)} }
                        }
                        div { class: "flex flex-col gap-1.5",
                            Meter { value: rate_of(current, &name), label: "Cases passed" }
                            p { class: cn(&[HINT, "tabular-nums"]), {passed_line_of(current, &name)} }
                        }
                        dl { class: "flex flex-col gap-3 text-[13px]",
                            div {
                                dt { class: "mb-1",
                                    Badge { variant: BadgeVariant::Success, "Fixed" }
                                }
                                dd { class: "text-pretty", {case_names_of(&fixed)} }
                            }
                            div {
                                dt { class: "mb-1",
                                    Badge { variant: BadgeVariant::Destructive, "Broken" }
                                }
                                dd { class: "text-pretty", {case_names_of(&broken)} }
                            }
                        }
                        if current != LAST_RUN {
                            Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, class: "self-start", onclick: move |_| run.set(LAST_RUN),
                                "Go to the latest run"
                                ArrowRightIcon {}
                            }
                        }
                    }
                }
                PanelCard { title: "Failing cases", hint: failing_line_of(failing.len()), note: "Illustrative results for a fictional shop.",
                    ul { class: "flex flex-col gap-1.5",
                        for case in failing.iter().copied() {
                            FailingCase {
                                key: "{case}",
                                case,
                                run: current,
                                is_open: open_case() == Some(case),
                                on_toggle: move |picked: usize| {
                                    let is_same = open_case() == Some(picked);
                                    let next = (!is_same).then_some(picked);
                                    open_case.set(next);
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

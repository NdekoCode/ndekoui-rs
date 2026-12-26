pub mod data;
pub mod panel;
pub mod trend;

use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, ChevronDownIcon};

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
fn FailingCase(
    case: usize,
    run: RwSignal<usize>,
    open_case: RwSignal<Option<usize>>,
) -> impl IntoView {
    let entry = &CASES[case];
    let is_open = move || open_case.get() == Some(case);
    let toggle = move |_: ev::MouseEvent| {
        let is_same = open_case.get_untracked() == Some(case);
        let next = (!is_same).then_some(case);
        open_case.set(next);
    };
    let chevron_class = Signal::derive(move || chevron_class_of(is_open()).to_string());
    view! {
        <li class=cn(&[WELL, ENTER])>
            <button
                type="button"
                aria-expanded=move || is_open().to_string()
                class=cn(&[PICK, "flex w-full cursor-pointer items-center gap-3 px-3 py-2.5"])
                on:click=toggle
            >
                <span class="min-w-0 flex-1">
                    <span class="block text-[13px] font-medium">{entry.ask}</span>
                    <span class=cn(
                        &[HINT, "block"],
                    )>
                        {move || format!("{}. {}", entry.topic, since_line_of(case, run.get()))}
                    </span>
                </span>
                <ChevronDownIcon class=chevron_class />
            </button>
            <Show when=is_open>
                <dl class=cn(&[ENTER, "grid gap-3 px-3 pb-3 text-[13px] @2xl:grid-cols-2"])>
                    <div>
                        <dt class=HINT>"Expected"</dt>
                        <dd>{entry.expected}</dd>
                    </div>
                    <div>
                        <dt class=HINT>"Got"</dt>
                        <dd>{entry.got}</dd>
                    </div>
                </dl>
            </Show>
        </li>
    }
}

#[component]
pub fn AiStudioBlock02() -> impl IntoView {
    let topic = RwSignal::new("all".to_string());
    let run = RwSignal::new(LAST_RUN);
    let open_case = RwSignal::new(None::<usize>);
    let failing = Memo::new(move |_| topic.with(|name| failing_in(run.get(), name)));
    let rate = Signal::derive(move || topic.with(|name| rate_of(run.get(), name)));
    let title = Signal::derive(move || run_title_of(run.get()));
    let change = Signal::derive(move || Some(CHANGES[run.get()].to_string()));
    let failing_line = Signal::derive(move || Some(failing_line_of(failing.with(Vec::len))));
    let fixed = move || topic.with(|name| case_names_of(&fixed_in(run.get(), name)));
    let broken = move || topic.with(|name| case_names_of(&broken_in(run.get(), name)));
    let change_topic = move |next: String| topic.set(next);
    let open_run = move |next: usize| run.set(next);
    let go_latest = move |_: ev::MouseEvent| run.set(LAST_RUN);

    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full">
            <div class="mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:p-6">
                <header class="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <h1 class="text-lg font-semibold">"Shop assistant, evaluation"</h1>
                        <p class="text-muted-foreground text-[13px]">
                            "Twelve questions, asked again after each change."
                        </p>
                    </div>
                    <Segments
                        value=topic
                        segments=topic_segments()
                        label="Topic"
                        on_value_change=change_topic
                    />
                </header>
                <div class="grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_20rem] @4xl:items-start">
                    <PanelCard title="Cases passed, run after run" hint="Choose a run to read it.">
                        <Trend topic=topic.into() open=run.into() on_open=open_run />
                    </PanelCard>
                    <PanelCard title=title hint=change>
                        <div aria-live="polite">
                            <p class="text-3xl font-semibold tabular-nums">
                                {move || percent(rate.get())}
                            </p>
                            <p class=HINT>
                                {move || topic.with(|name| change_line_of(run.get(), name))}
                            </p>
                        </div>
                        <div class="flex flex-col gap-1.5">
                            <Meter value=rate label="Cases passed" />
                            <p class=cn(&[HINT, "tabular-nums"])>
                                {move || topic.with(|name| passed_line_of(run.get(), name))}
                            </p>
                        </div>
                        <dl class="flex flex-col gap-3 text-[13px]">
                            <div>
                                <dt class="mb-1">
                                    <Badge variant=BadgeVariant::Success>"Fixed"</Badge>
                                </dt>
                                <dd class="text-pretty">{fixed}</dd>
                            </div>
                            <div>
                                <dt class="mb-1">
                                    <Badge variant=BadgeVariant::Destructive>"Broken"</Badge>
                                </dt>
                                <dd class="text-pretty">{broken}</dd>
                            </div>
                        </dl>
                        <Show when=move || run.get() != LAST_RUN>
                            <Button
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Outline
                                class="self-start"
                                on_click=go_latest
                            >
                                "Go to the latest run"
                                <ArrowRightIcon />
                            </Button>
                        </Show>
                    </PanelCard>
                </div>
                <PanelCard
                    title="Failing cases"
                    hint=failing_line
                    note="Illustrative results for a fictional shop."
                >
                    <ul class="flex flex-col gap-1.5">
                        <For each=move || failing.get() key=|case| *case let:case>
                            <FailingCase case=case run=run open_case=open_case />
                        </For>
                    </ul>
                </PanelCard>
            </div>
        </div>
    }
}

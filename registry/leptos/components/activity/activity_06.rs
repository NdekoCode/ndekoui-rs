use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use super::parts::activity_model::{
    ActivityChange, ActivityField, ChangeValue, changed, kind_of_field, set_to,
};
use super::parts::event_parts::{ChangeDetail, EventGlyph, verb_of};
use super::parts::glyphs::{PersonAvatar, PriorityId, StatusId};
use super::parts::motion_parts::Swap;
use super::parts::people::{actor_name_of, person_of};
use super::parts::time::{clock_of, count_label, minutes_between};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChangeEvent {
    id: &'static str,
    actor_id: &'static str,
    at: &'static str,
    change: ActivityChange,
}

/// Changes one person made close together: the first, then the others.
#[derive(Clone, Debug, PartialEq)]
struct ChangeRun {
    first: ChangeEvent,
    rest: Vec<ChangeEvent>,
}

const RUN_WINDOW_MINUTES: i64 = 30;

const MORNING: [ChangeEvent; 7] = [
    ChangeEvent {
        id: "m1",
        actor_id: "leo",
        at: "2026-11-05T09:31:00",
        change: changed(
            ActivityField::Estimate,
            ChangeValue::Minutes(240),
            ChangeValue::Minutes(360),
        ),
    },
    ChangeEvent {
        id: "m2",
        actor_id: "leo",
        at: "2026-11-05T09:32:00",
        change: changed(
            ActivityField::Due,
            ChangeValue::Day("2026-11-06"),
            ChangeValue::Day("2026-11-07"),
        ),
    },
    ChangeEvent {
        id: "m3",
        actor_id: "leo",
        at: "2026-11-05T09:36:00",
        change: changed(
            ActivityField::Priority,
            ChangeValue::Priority(PriorityId::Medium),
            ChangeValue::Priority(PriorityId::High),
        ),
    },
    ChangeEvent {
        id: "m4",
        actor_id: "leo",
        at: "2026-11-05T09:40:00",
        change: set_to(ActivityField::Label, ChangeValue::Label("reports")),
    },
    ChangeEvent {
        id: "m5",
        actor_id: "mei",
        at: "2026-11-05T10:05:00",
        change: set_to(ActivityField::Assignee, ChangeValue::Person("tomas")),
    },
    ChangeEvent {
        id: "m6",
        actor_id: "tomas",
        at: "2026-11-05T10:20:00",
        change: changed(
            ActivityField::Status,
            ChangeValue::Status(StatusId::InProgress),
            ChangeValue::Status(StatusId::InReview),
        ),
    },
    ChangeEvent {
        id: "m7",
        actor_id: "tomas",
        at: "2026-11-05T10:22:00",
        change: changed(
            ActivityField::Estimate,
            ChangeValue::Minutes(360),
            ChangeValue::Minutes(300),
        ),
    },
];

const FOLD_BUTTON: &str = "text-muted-foreground hover:text-foreground hover:bg-foreground/[0.04] focus-visible:ring-ring/25 -ms-1.5 mt-1 inline-flex h-7 cursor-pointer items-center gap-1 rounded-md px-1.5 text-xs font-medium transition-colors outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

fn last_of(run: &ChangeRun) -> &ChangeEvent {
    let last = run.rest.last();
    last.unwrap_or(&run.first)
}

fn belongs_to_run(run: &ChangeRun, event: &ChangeEvent) -> bool {
    let last = last_of(run);
    let is_same_actor = last.actor_id == event.actor_id;
    let gap = minutes_between(event.at, last.at);
    let is_close = gap.is_some_and(|gap| gap <= RUN_WINDOW_MINUTES);
    is_same_actor && is_close
}

fn runs_of(events: &[ChangeEvent]) -> Vec<ChangeRun> {
    let mut runs: Vec<ChangeRun> = Vec::new();
    for event in events {
        let last = runs.last_mut();
        let open_run = last.filter(|run| belongs_to_run(run, event));
        if let Some(run) = open_run {
            run.rest.push(*event);
            continue;
        }
        let rest = Vec::new();
        runs.push(ChangeRun {
            first: *event,
            rest,
        });
    }
    runs
}

fn fold_label_of(hidden_count: usize, is_open: bool) -> String {
    if is_open {
        return "Show fewer".to_string();
    }
    let count = count_label(hidden_count, "more change", "more changes");
    format!("Show {count}")
}

fn run_sentence_of(run: &ChangeRun) -> String {
    let count = run.rest.len() + 1;
    if count == 1 {
        let verb = verb_of(run.first.change);
        return verb.to_string();
    }
    let changes = count_label(count, "change", "changes");
    format!("made {changes}")
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    cn(&[CHEVRON])
}

#[component]
fn ChangeLine(event: ChangeEvent) -> impl IntoView {
    view! {
        <li class="flex items-center gap-2.5 py-1">
            <EventGlyph kind=kind_of_field(event.change.field) class="size-5" />
            <span class="text-muted-foreground shrink-0 text-xs">{verb_of(event.change)}</span>
            <ChangeDetail change=event.change class="min-w-0" />
            <time
                datetime=event.at
                class="text-muted-foreground ms-auto shrink-0 text-xs tabular-nums"
            >
                {clock_of(event.at)}
            </time>
        </li>
    }
}

/// One person's run of changes: the first shows, a button unfolds the
/// others.
#[component]
fn RunBlock(run: ChangeRun) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let list_id = use_id();
    let hidden_count = run.rest.len();
    let has_fold = hidden_count > 0;
    let actor_id = run.first.actor_id;
    let sentence = run_sentence_of(&run);
    let label = Signal::derive(move || fold_label_of(hidden_count, is_open.get()));
    let expanded = move || is_open.get().to_string();
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    let toggle = move |_| is_open.update(|open| *open = !*open);
    let rest = StoredValue::new(run.rest);
    let unfolded = move || {
        let lines = rest.get_value().into_iter();
        let views = lines.map(|event| view! { <ChangeLine event=event /> });
        is_open.get().then(|| views.collect_view())
    };
    let fold = has_fold.then(|| {
        view! {
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=list_id.clone()
                on:click=toggle
                class=FOLD_BUTTON
            >
                <ChevronDownIcon class=chevron_class />
                <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width>
                    <Swap swap_key=label>{move || label.get()}</Swap>
                </AnimatedSize>
            </button>
        }
    });
    view! {
        <li class="flex gap-3 py-2.5">
            <PersonAvatar person=person_of(actor_id) class="size-7 text-[10px]" />
            <div class="min-w-0 flex-1">
                <p class="text-muted-foreground text-[13px] leading-5">
                    <span class="text-foreground font-medium">{actor_name_of(actor_id)}</span>
                    " "
                    {sentence}
                </p>
                <AnimatedSize class="mt-1">
                    <ul id=list_id>
                        <ChangeLine event=run.first />
                        {unfolded}
                    </ul>
                </AnimatedSize>
                {fold}
            </div>
        </li>
    }
}

/// A morning of changes folded by person: changes one person made within
/// half an hour gather under one line that unfolds.
#[component]
pub fn Activity06() -> impl IntoView {
    let runs = runs_of(&MORNING);
    let count = count_label(MORNING.len(), "change", "changes");
    let blocks = runs
        .into_iter()
        .map(|run| view! { <RunBlock run=run /> })
        .collect_view();
    view! {
        <section aria-label="This morning" class="w-full max-w-md">
            <header class="flex items-baseline justify-between gap-3">
                <h3 class="text-sm font-medium">"This morning"</h3>
                <p class="text-muted-foreground text-xs">{count} ", grouped by person"</p>
            </header>
            <ol class="mt-1">{blocks}</ol>
        </section>
    }
}

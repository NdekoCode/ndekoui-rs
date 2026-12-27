use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ClockIcon, ListChecksIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::skeleton::Skeleton;

use super::data::{Point, SPEAKERS};
use super::model::{Action, Phase, clock_of};
use super::store::{Store, act};

const POINT: &str = "group/point flex w-full cursor-pointer flex-col gap-1 rounded-lg px-2.5 py-2 text-start outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25";

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Open,
    Writing,
    TooShort,
    Ready,
}

fn stage_of(store: Store) -> Stage {
    store.with(|recorder| {
        let Some(meeting) = recorder.meeting() else {
            return Stage::Open;
        };
        let is_writing = recorder.phase == Phase::Writing && recorder.is_live_open();
        if is_writing {
            return Stage::Writing;
        }
        if !meeting.is_finished {
            return Stage::Open;
        }
        if meeting.points().is_empty() {
            return Stage::TooShort;
        }
        Stage::Ready
    })
}

fn action_tone_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through decoration-foreground/30";
    }
    "text-foreground"
}

fn point_row(store: Store, point: Point) -> impl IntoView {
    let at = clock_of(f64::from(point.at));
    view! {
        <li>
            <button
                type="button"
                class=POINT
                on:click=move |_| act(store, |recorder| recorder.focus_moment(point.at))
            >
                <span class="text-[13px] leading-5 text-pretty">{point.text}</span>
                <span class="text-muted-foreground group-hover/point:text-primary-ink inline-flex items-center gap-1 text-xs tabular-nums transition-colors duration-150">
                    <ClockIcon class="size-3" />
                    {format!("Said at {at}")}
                </span>
            </button>
        </li>
    }
}

fn is_action_done(store: Store, id: usize) -> bool {
    store.with(|recorder| {
        let action = recorder
            .meeting()
            .and_then(|meeting| meeting.actions.get(id));
        action.is_some_and(|action| action.is_done)
    })
}

fn action_row(store: Store, action: Action) -> impl IntoView {
    let owner = SPEAKERS[action.owner].name;
    let is_done = Memo::new(move |_| is_action_done(store, action.id));
    let tone = move || {
        cn(&[
            "text-[13px] leading-5 text-pretty transition-colors duration-150",
            action_tone_of(is_done.get()),
        ])
    };
    view! {
        <li class="flex items-start gap-2.5 px-2.5 py-2">
            <span class="flex h-5 items-center">
                <Checkbox
                    checked=is_done
                    attr:aria-label=action.text
                    on_checked_change=move |_: bool| {
                        act(store, |recorder| recorder.toggle_action(action.id));
                    }
                />
            </span>
            <div class="min-w-0 flex-1">
                <p class=tone>{action.text}</p>
                <p class="text-muted-foreground flex items-center gap-1.5 pt-1 text-xs">
                    <Avatar seed=owner class="size-4" />
                    <span class="truncate">{owner}</span>
                </p>
            </div>
        </li>
    }
}

fn waiting() -> AnyView {
    view! {
        <div class="flex flex-col items-center gap-1 px-6 py-14 text-center">
            <span class="keycap-3d text-muted-foreground mb-2 grid size-9 place-items-center rounded-lg">
                <ListChecksIcon class="size-4" />
            </span>
            <p class="text-sm font-medium">"The summary comes at the end"</p>
            <p class="text-muted-foreground text-[13px] text-balance">
                "Finish the recording to get the main points and who does what."
            </p>
        </div>
    }
    .into_any()
}

fn writing() -> AnyView {
    view! {
        <div aria-hidden="true" class="flex flex-col gap-3 px-2.5 py-2">
            <Skeleton class="h-3.5 w-full" />
            <Skeleton class="h-3.5 w-4/5" />
            <Skeleton class="h-3.5 w-11/12" />
            <Skeleton class="h-3.5 w-3/5" />
        </div>
    }
    .into_any()
}

fn too_short() -> AnyView {
    view! {
        <p class="text-muted-foreground px-2.5 py-14 text-center text-[13px] text-balance">
            "This recording was too short to summarize."
        </p>
    }
    .into_any()
}

#[component]
fn Findings(store: Store) -> impl IntoView {
    let meeting = store.with_untracked(|recorder| recorder.meeting().cloned());
    let points = meeting
        .as_ref()
        .map(|meeting| meeting.points())
        .unwrap_or_default();
    let actions = meeting.map(|meeting| meeting.actions).unwrap_or_default();
    let left = move || {
        let left = store.with(|recorder| recorder.meeting().map(|meeting| meeting.open_actions()));
        let left = count_of(left.unwrap_or_default(), "action", None);
        format!("{left} left")
    };
    let points = points.into_iter().map(|point| point_row(store, point));
    let points = points.collect_view();
    let actions = actions.into_iter().map(|action| action_row(store, action));
    let actions = actions.collect_view();
    view! {
        <div class="flex flex-col gap-5 pb-36 transition-opacity duration-200 starting:opacity-0 @4xl:pb-6">
            <section class="flex flex-col gap-1">
                <h2 class="px-2.5 text-[13px] font-semibold">"Main points"</h2>
                <ul class="flex flex-col gap-px">{points}</ul>
            </section>
            <section class="flex flex-col gap-1">
                <div class="flex items-baseline justify-between px-2.5">
                    <h2 class="text-[13px] font-semibold">"Who does what"</h2>
                    <p class="text-muted-foreground text-xs tabular-nums">{left}</p>
                </div>
                <ul class="bg-card hairline-ring ring-border flex flex-col rounded-xl py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    {actions}
                </ul>
            </section>
        </div>
    }
}

#[component]
pub fn Insights(store: Store) -> impl IntoView {
    let shown = Memo::new(move |_| {
        let open = store.with(|recorder| recorder.open);
        (open, stage_of(store))
    });
    move || {
        let (_, stage) = shown.get();
        match stage {
            Stage::Open => waiting(),
            Stage::Writing => writing(),
            Stage::TooShort => too_short(),
            Stage::Ready => view! { <Findings store=store /> }.into_any(),
        }
    }
}

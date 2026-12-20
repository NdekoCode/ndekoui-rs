use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;

use super::data::{TaskDetail, WorkedTime};
use super::detail_model::{duration_label, person_of, worked_minutes_of};
use super::task_glyphs::PersonAvatar;

fn limit_share_of(worked: u32, estimate: u32) -> f64 {
    if estimate == 0 {
        return 0.0;
    }
    let worked_share = f64::from(worked);
    let estimate_share = f64::from(estimate);
    let share = worked_share / estimate_share;
    share.min(1.0)
}

fn verdict_of(worked: u32, estimate: Option<u32>) -> String {
    let Some(estimate) = estimate else {
        return "Add an estimate to compare the time spent".to_string();
    };
    if worked <= estimate {
        let left = estimate - worked;
        let left_label = duration_label(left);
        return format!("{left_label} left");
    }
    let over = worked - estimate;
    let over_label = duration_label(over);
    format!("{over_label} over the estimate")
}

fn is_over_of(worked: u32, estimate: Option<u32>) -> bool {
    estimate.is_some_and(|limit| worked > limit)
}

fn scale_style_of(share: f64) -> String {
    let scale = number_text(share);
    format!("transform:scaleX({scale})")
}

fn limit_style_of(worked: u32, estimate: Option<u32>) -> String {
    let limit = estimate.unwrap_or_default();
    let share = limit_share_of(worked, limit);
    scale_style_of(share)
}

fn limit_bar_class_of(is_over: bool) -> String {
    let over_class = is_over.then_some("bg-destructive");
    let over_classes = over_class.unwrap_or_default();
    let under_class = (!is_over).then_some("bg-primary");
    let under_classes = under_class.unwrap_or_default();
    cn(&[
        "absolute inset-0 origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong)",
        over_classes,
        under_classes,
    ])
}

fn verdict_class_of(is_over: bool) -> String {
    let over_class = is_over.then_some("text-destructive-ink");
    let over_classes = over_class.unwrap_or_default();
    let under_class = (!is_over).then_some("text-muted-foreground");
    let under_classes = under_class.unwrap_or_default();
    cn(&["text-xs", over_classes, under_classes])
}

fn share_of(minutes: u32, worked: u32) -> f64 {
    let minutes_share = f64::from(minutes);
    let worked_share = f64::from(worked);
    minutes_share / worked_share
}

fn worked_row_of(entry: WorkedTime, worked: u32) -> impl IntoView {
    let person = person_of(entry.person_id);
    let share = share_of(entry.minutes, worked);
    view! {
        <li class="flex items-center gap-2">
            <PersonAvatar person=person />
            <span class="min-w-0 flex-1 truncate text-[13px]">{person.name}</span>
            <span class="bg-foreground/10 relative h-1 w-12 overflow-hidden rounded-full">
                <span
                    style=scale_style_of(share)
                    class="bg-primary/70 absolute inset-0 origin-left rounded-full"
                ></span>
            </span>
            <span class="text-muted-foreground w-14 text-right text-xs tabular-nums">
                {duration_label(entry.minutes)}
            </span>
        </li>
    }
}

fn worked_rows_of(entries: &[WorkedTime], worked: u32) -> impl IntoView + use<> {
    let entries = entries.to_vec();
    let entries = entries.into_iter();
    let rows = entries.map(move |entry| worked_row_of(entry, worked));
    rows.collect_view()
}

/// The time tracked on the task against its estimate, then who tracked it.
#[component]
pub fn TimeSummary(#[prop(into)] task: Signal<TaskDetail>) -> impl IntoView {
    let worked = Memo::new(move |_| task.with(worked_minutes_of));
    let estimate = Memo::new(move |_| task.with(|current| current.estimate_minutes));
    let has_worked = move || worked.get() > 0;
    let has_estimate = move || estimate.get().is_some();
    let is_over = Signal::derive(move || is_over_of(worked.get(), estimate.get()));
    let worked_label = move || duration_label(worked.get());
    let estimate_label = move || {
        let limit = estimate.get().unwrap_or_default();
        duration_label(limit)
    };
    let limit_style = move || limit_style_of(worked.get(), estimate.get());
    let limit_class = move || limit_bar_class_of(is_over.get());
    let verdict = move || verdict_of(worked.get(), estimate.get());
    let verdict_class = move || verdict_class_of(is_over.get());
    let rows = move || task.with(|current| worked_rows_of(&current.worked, worked.get()));
    view! {
        <Show
            when=has_worked
            fallback=|| {
                view! {
                    <p class="text-muted-foreground py-1 text-[13px]">
                        "No time tracked on this task yet"
                    </p>
                }
            }
        >
            <div class="flex flex-col gap-3 py-1">
                <div class="flex flex-col gap-1.5">
                    <p class="text-[13px]">
                        <span class="font-medium tabular-nums">{worked_label}</span>
                        <Show when=has_estimate>
                            <span class="text-muted-foreground">
                                " of "
                                <span class="tabular-nums">{estimate_label}</span>
                                " estimated"
                            </span>
                        </Show>
                    </p>
                    <Show when=has_estimate>
                        <span class="bg-foreground/10 relative h-1.5 overflow-hidden rounded-full">
                            <span style=limit_style class=limit_class></span>
                        </span>
                    </Show>
                    <p class=verdict_class>{verdict}</p>
                </div>
                <ul class="flex flex-col gap-2">{rows}</ul>
            </div>
        </Show>
    }
}

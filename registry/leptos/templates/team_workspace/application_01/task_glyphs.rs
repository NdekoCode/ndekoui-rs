use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookmarkIcon, CheckIcon, CircleAlertIcon, ListTreeIcon, ZapIcon};
use ndekoui_leptos::progress::number_text;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

use super::data::{IssueTypeId, Label, Person, PriorityId, StatusId, SubTaskCount};
use super::task_model::{issue_type_of, labels_of, status_of};

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

fn pie_dash_of(share: f64) -> String {
    let filled = share * PIE_CIRCUMFERENCE;
    let filled_text = number_text(filled);
    let circumference_text = number_text(PIE_CIRCUMFERENCE);
    format!("{filled_text} {circumference_text}")
}

/// A ring with a pie that fills as the work moves on.
#[component]
fn StartedShape(share: f64) -> impl IntoView {
    view! {
        <circle cx="7" cy="7" r="6" stroke="currentColor" stroke-width="1.5" />
        <circle
            cx="7"
            cy="7"
            r="2"
            stroke="currentColor"
            stroke-width="4"
            stroke-dasharray=pie_dash_of(share)
            transform="rotate(-90 7 7)"
        />
    }
}

fn status_shape_of(status: StatusId) -> AnyView {
    match status {
        StatusId::Backlog => view! {
            <circle
                cx="7"
                cy="7"
                r="6"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-dasharray="1.6 1.9"
            />
        }
        .into_any(),
        StatusId::Todo => view! {
            <circle cx="7" cy="7" r="6" stroke="currentColor" stroke-width="1.5" />
        }
        .into_any(),
        StatusId::InProgress => view! { <StartedShape share=0.5 /> }.into_any(),
        StatusId::InReview => view! { <StartedShape share=0.75 /> }.into_any(),
        StatusId::Done => view! {
            <circle cx="7" cy="7" r="7" fill="currentColor" />
            <path
                d="M4.4 7.2 6.2 9l3.4-3.8"
                stroke="var(--card)"
                stroke-width="1.6"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        }
        .into_any(),
    }
}

fn glyph_style_of(status: StatusId) -> String {
    let color = status_of(status).color;
    format!("color:{color}")
}

/// The shape and color of a status.
#[component]
pub fn StatusGlyph(#[prop(into)] status: Signal<StatusId>) -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 14 14"
            fill="none"
            aria-hidden="true"
            style=move || glyph_style_of(status.get())
            class="size-3.5 shrink-0"
        >
            {move || status_shape_of(status.get())}
        </svg>
    }
}

/// One bar of the priority glyph: where it stands and how tall it is.
struct PriorityBar {
    x: f64,
    height: f64,
}

const PRIORITY_BARS: [PriorityBar; 3] = [
    PriorityBar {
        x: 1.5,
        height: 4.0,
    },
    PriorityBar {
        x: 5.75,
        height: 7.0,
    },
    PriorityBar {
        x: 10.0,
        height: 10.0,
    },
];

fn filled_bar_count_of(priority: PriorityId) -> usize {
    match priority {
        PriorityId::Urgent => 3,
        PriorityId::High => 3,
        PriorityId::Medium => 2,
        PriorityId::Low => 1,
        PriorityId::None => 0,
    }
}

fn bar_opacity_of(index: usize, filled_count: usize) -> &'static str {
    if index < filled_count {
        return "0.75";
    }
    "0.2"
}

fn flat_bar_of(bar: &PriorityBar) -> impl IntoView + use<> {
    view! { <rect x=number_text(bar.x) y="6.25" width="2.5" height="1.5" rx="0.75" /> }
}

fn level_bar_of(index: usize, bar: &PriorityBar, filled_count: usize) -> impl IntoView + use<> {
    let top = 12.0 - bar.height;
    view! {
        <rect
            x=number_text(bar.x)
            y=number_text(top)
            width="2.5"
            height=number_text(bar.height)
            rx="0.75"
            fill-opacity=bar_opacity_of(index, filled_count)
        />
    }
}

fn priority_shape_of(priority: PriorityId) -> AnyView {
    if priority == PriorityId::Urgent {
        return view! {
            <g style="color:var(--destructive)">
                <rect
                    x="1"
                    y="1"
                    width="12"
                    height="12"
                    rx="3.5"
                    fill="currentColor"
                    fill-opacity="0.16"
                />
                <rect x="6.25" y="3.5" width="1.5" height="4.75" rx="0.75" fill="currentColor" />
                <circle cx="7" cy="10.1" r="0.95" fill="currentColor" />
            </g>
        }
        .into_any();
    }
    if priority == PriorityId::None {
        let bars = PRIORITY_BARS.iter().map(flat_bar_of);
        let drawn = bars.collect_view();
        return view! {
            <g fill="currentColor" fill-opacity="0.45">
                {drawn}
            </g>
        }
        .into_any();
    }
    let filled_count = filled_bar_count_of(priority);
    let indexed = PRIORITY_BARS.iter().enumerate();
    let bars = indexed.map(|(index, bar)| level_bar_of(index, bar, filled_count));
    let drawn = bars.collect_view();
    view! { <g fill="currentColor">{drawn}</g> }.into_any()
}

/// The bars of a priority, or the urgent mark.
#[component]
pub fn PriorityGlyph(
    #[prop(into)] priority: Signal<PriorityId>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&["text-foreground size-3.5 shrink-0", class]);
    view! {
        <svg viewBox="0 0 14 14" aria-hidden="true" class=classes>
            {move || priority_shape_of(priority.get())}
        </svg>
    }
}

fn type_glyph_of(kind: IssueTypeId) -> AnyView {
    match kind {
        IssueTypeId::Task => view! { <CheckIcon stroke_width=2.5 class="size-2.5" /> }.into_any(),
        IssueTypeId::Bug => {
            view! { <CircleAlertIcon stroke_width=2.5 class="size-2.5" /> }.into_any()
        }
        IssueTypeId::Story => {
            view! { <BookmarkIcon stroke_width=2.5 class="size-2.5" /> }.into_any()
        }
        IssueTypeId::Epic => view! { <ZapIcon stroke_width=2.5 class="size-2.5" /> }.into_any(),
    }
}

/// The small colored plate that tells a task's type.
#[component]
pub fn IssueTypeGem(kind: IssueTypeId) -> impl IntoView {
    let meta = issue_type_of(kind);
    let gem_style = format!("--gem:{}", meta.color);
    view! {
        <span
            role="img"
            aria-label=meta.name
            style=gem_style
            class="gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px]"
        >
            {type_glyph_of(kind)}
        </span>
    }
}

/// Tells that someone tracks time on the task right now.
#[component]
pub fn LivePill(person_name: &'static str) -> impl IntoView {
    let spoken = format!(", {person_name} is tracking time on it");
    view! {
        <span class="bg-success/10 text-success-foreground inline-flex h-5 shrink-0 items-center gap-1 rounded-full px-1.5 text-[11px] font-medium">
            <span aria-hidden="true" class="bg-success size-1.5 rounded-full"></span>
            "Live"
            <span class="sr-only">{spoken}</span>
        </span>
    }
}

/// How many of the task's sub-tasks are done.
#[component]
pub fn SubTaskCountTag(count: SubTaskCount) -> impl IntoView {
    let fraction = format!("{}/{}", count.done, count.total);
    view! {
        <span class="text-muted-foreground inline-flex shrink-0 items-center gap-1 text-xs tabular-nums">
            <ListTreeIcon class="size-3" />
            {fraction}
            <span class="sr-only">"sub-tasks done"</span>
        </span>
    }
}

/// A person's face.
#[component]
pub fn PersonAvatar(person: Person, #[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&["size-5 text-[9px]", class]);
    view! { <Avatar class=classes seed=person.name /> }
}

const MAX_STACKED_PEOPLE: usize = 3;

const HIDDEN_PEOPLE: &str = "bg-muted text-muted-foreground ring-background relative inline-flex size-5 items-center justify-center rounded-full text-[10px] font-medium tabular-nums ring-2";

fn stacked_avatar_of(person: Person) -> impl IntoView + use<> {
    view! { <PersonAvatar person=person class="ring-background ring-2" /> }
}

/// Up to three faces, then the count of the others.
#[component]
pub fn PeopleStack(people: Vec<Person>) -> impl IntoView {
    let shown_count = people.len().min(MAX_STACKED_PEOPLE);
    let hidden_count = people.len() - shown_count;
    let has_hidden = hidden_count > 0;
    let shown = people.into_iter().take(MAX_STACKED_PEOPLE);
    let avatars = shown.map(stacked_avatar_of);
    let drawn = avatars.collect_view();
    let hidden_label = format!("+{hidden_count}");
    view! {
        <span class="flex items-center -space-x-1.5">
            {drawn}
            {has_hidden.then(|| view! { <span class=HIDDEN_PEOPLE>{hidden_label}</span> })}
        </span>
    }
}

const MAX_SHOWN_LABELS: usize = 2;

fn label_chip_of(label: Label) -> impl IntoView + use<> {
    view! {
        <Chip color=label.color class="min-w-0 shrink">
            <span class="truncate">{label.name}</span>
        </Chip>
    }
}

/// Up to two labels, then the count of the others.
#[component]
pub fn LabelChips(label_ids: Vec<&'static str>) -> impl IntoView {
    let labels = labels_of(&label_ids);
    let shown_count = labels.len().min(MAX_SHOWN_LABELS);
    let hidden_count = labels.len() - shown_count;
    let has_hidden = hidden_count > 0;
    let shown = labels.into_iter().take(MAX_SHOWN_LABELS);
    let chips = shown.map(label_chip_of);
    let drawn = chips.collect_view();
    let hidden_label = format!("+{hidden_count}");
    view! {
        <span class="flex min-w-0 items-center gap-1">
            {drawn}
            {has_hidden
                .then(|| {
                    view! {
                        <Badge
                            variant=BadgeVariant::Secondary
                            class="text-muted-foreground tabular-nums"
                        >
                            {hidden_label}
                        </Badge>
                    }
                })}
        </span>
    }
}

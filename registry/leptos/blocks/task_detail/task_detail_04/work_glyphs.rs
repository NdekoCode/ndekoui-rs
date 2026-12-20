use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CircleDashedIcon, ClockIcon, ListTreeIcon, MessageCircleIcon, PlusIcon, UserIcon,
};
use ndekoui_leptos::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::data::{Person, StatusId, WorkEventKind};
use super::work_model::{Segment, segments_of};

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

const RING_RADIUS: f64 = 6.5;

const RING_LENGTH: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;

const RING_ARC: &str =
    "stroke-primary transition-[stroke-dashoffset,stroke] duration-300 ease-(--ease-out-strong)";

const STRIKE_TITLE: &str = "relative min-w-0 truncate text-[13px] transition-colors duration-200";

const STRIKE_LINE: &str = "bg-foreground/35 pointer-events-none absolute inset-x-0 top-1/2 h-px origin-left scale-x-0 transition-transform duration-200 ease-(--ease-out-strong)";

const GLYPH_FRAME: &str = "keycap-3d text-muted-foreground relative flex size-6 shrink-0 items-center justify-center rounded-full [&_svg]:size-3";

const MENTION_CHIP: &str =
    "bg-primary/10 text-primary-ink dark:bg-primary/20 rounded-[4px] px-0.5 font-medium";

const COMMENT_TEXT: &str = "text-[13px] leading-5 [overflow-wrap:anywhere] whitespace-pre-wrap";

fn status_color_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "var(--muted-foreground)",
        StatusId::Todo => "var(--muted-foreground)",
        StatusId::InProgress => "var(--warning)",
        StatusId::InReview => "var(--primary)",
        StatusId::Done => "var(--success)",
    }
}

pub fn status_name_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "Backlog",
        StatusId::Todo => "Todo",
        StatusId::InProgress => "In progress",
        StatusId::InReview => "In review",
        StatusId::Done => "Done",
    }
}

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
    let color = status_color_of(status);
    format!("color:{color}")
}

/// The shape and color of a status.
#[component]
pub fn StatusGlyph(status: StatusId) -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 14 14"
            fill="none"
            aria-hidden="true"
            style=glyph_style_of(status)
            class="size-3.5 shrink-0"
        >
            {status_shape_of(status)}
        </svg>
    }
}

/// A person's face.
#[component]
pub fn PersonAvatar(person: Person, class: &'static str) -> impl IntoView {
    let classes = cn(&["size-6 text-[10px]", class]);
    view! { <Avatar class=classes seed=person.name /> }
}

fn stacked_avatar_of(person: Person) -> impl IntoView + use<> {
    view! { <PersonAvatar person=person class="size-5 text-[9px] ring-2 ring-background" /> }
}

/// The faces of the people on the task, ringed in the page's color.
#[component]
pub fn PeopleStack(people: Vec<Person>) -> impl IntoView {
    let avatars = people.into_iter().map(stacked_avatar_of);
    let drawn = avatars.collect_view();
    view! { <span class="flex items-center -space-x-1.5">{drawn}</span> }
}

fn share_of(done: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    done as f64 / total as f64
}

fn is_complete_of(done: usize, total: usize) -> bool {
    let has_subtasks = total > 0;
    has_subtasks && done == total
}

fn dash_offset_of(done: usize, total: usize) -> String {
    let share = share_of(done, total);
    let offset = RING_LENGTH * (1.0 - share);
    number_text(offset)
}

fn ring_class_of(done: usize, total: usize) -> String {
    let is_complete = is_complete_of(done, total);
    if is_complete {
        return cn(&[RING_ARC, "stroke-success"]);
    }
    cn(&[RING_ARC])
}

/// The share of sub-tasks done, as an arc that travels round a ring.
#[component]
pub fn ProgressRing(
    #[prop(into)] done: Signal<usize>,
    #[prop(into)] total: Signal<usize>,
) -> impl IntoView {
    let dash_offset = move || dash_offset_of(done.get(), total.get());
    let ring_class = move || ring_class_of(done.get(), total.get());
    view! {
        <svg viewBox="0 0 16 16" aria-hidden="true" class="size-4 -rotate-90">
            <circle
                cx="8"
                cy="8"
                r=number_text(RING_RADIUS)
                fill="none"
                stroke-width="2"
                class="stroke-foreground/10"
            />
            <circle
                cx="8"
                cy="8"
                r=number_text(RING_RADIUS)
                fill="none"
                stroke-width="2"
                stroke-linecap="round"
                stroke-dasharray=number_text(RING_LENGTH)
                stroke-dashoffset=dash_offset
                class=ring_class
            />
        </svg>
    }
}

fn title_class_of(is_done: bool, class: &str) -> String {
    if is_done {
        return cn(&[STRIKE_TITLE, "text-muted-foreground", class]);
    }
    cn(&[STRIKE_TITLE, class])
}

fn line_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[STRIKE_LINE, "scale-x-100"]);
    }
    cn(&[STRIKE_LINE])
}

/// A title struck from left to right when its sub-task is done.
#[component]
pub fn StrikeTitle(
    title: String,
    #[prop(into)] is_done: Signal<bool>,
    class: &'static str,
) -> impl IntoView {
    view! {
        <span class=move || title_class_of(is_done.get(), class)>
            {title}
            <span aria-hidden="true" class=move || line_class_of(is_done.get())></span>
        </span>
    }
}

fn event_icon_of(kind: WorkEventKind) -> AnyView {
    match kind {
        WorkEventKind::Created => view! { <PlusIcon /> }.into_any(),
        WorkEventKind::Status => view! { <CircleDashedIcon /> }.into_any(),
        WorkEventKind::Assignee => view! { <UserIcon /> }.into_any(),
        WorkEventKind::Estimate => view! { <ClockIcon /> }.into_any(),
        WorkEventKind::Subtask => view! { <ListTreeIcon /> }.into_any(),
        WorkEventKind::Comment => view! { <MessageCircleIcon /> }.into_any(),
    }
}

/// The kind of a change on a small key cap.
#[component]
pub fn EventGlyph(kind: WorkEventKind, class: &'static str) -> impl IntoView {
    let classes = cn(&[GLYPH_FRAME, class]);
    view! { <span class=classes>{event_icon_of(kind)}</span> }
}

fn segment_view_of(segment: Segment) -> AnyView {
    if segment.is_mention {
        return view! { <span class=MENTION_CHIP>{segment.text}</span> }.into_any();
    }
    view! { <span>{segment.text}</span> }.into_any()
}

/// A comment's words, with each mention of a known person drawn as a
/// tinted chip.
#[component]
pub fn CommentText(body: String) -> impl IntoView {
    let segments = segments_of(&body);
    let pieces = segments.into_iter().map(segment_view_of);
    let drawn = pieces.collect_view();
    view! { <p class=COMMENT_TEXT>{drawn}</p> }
}

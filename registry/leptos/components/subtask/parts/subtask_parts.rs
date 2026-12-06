use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;
use ndekoui_leptos::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::motion_parts::Swap;
use super::people::Person;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

impl StatusId {
    /// The status as the React demo names it, for keys and menu values.
    pub fn value(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::InReview => "in_review",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub id: StatusId,
    pub name: &'static str,
    pub color: &'static str,
}

pub const STATUSES: [Status; 5] = [
    Status {
        id: StatusId::Backlog,
        name: "Backlog",
        color: "var(--muted-foreground)",
    },
    Status {
        id: StatusId::Todo,
        name: "Todo",
        color: "var(--muted-foreground)",
    },
    Status {
        id: StatusId::InProgress,
        name: "In progress",
        color: "var(--warning)",
    },
    Status {
        id: StatusId::InReview,
        name: "In review",
        color: "var(--primary)",
    },
    Status {
        id: StatusId::Done,
        name: "Done",
        color: "var(--success)",
    },
];

/// A screen reader line's text, or none while it is empty, so the line
/// holds no text at all, as React draws an empty string.
pub fn spoken_text_of(message: String) -> Option<String> {
    let is_empty = message.is_empty();
    if is_empty {
        return None;
    }
    Some(message)
}

pub fn status_of(id: StatusId) -> Status {
    let mut candidates = STATUSES.iter();
    let found = candidates.find(|status| status.id == id);
    found.copied().unwrap_or(STATUSES[0])
}

/// The status a menu value names, if it names one.
pub fn status_id_of(value: &str) -> Option<StatusId> {
    let mut candidates = STATUSES.iter();
    let found = candidates.find(|status| status.id.value() == value);
    found.map(|status| status.id)
}

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

fn pie_dasharray_of(share: f64) -> String {
    let filled = share * PIE_CIRCUMFERENCE;
    let filled_text = number_text(filled);
    let circumference_text = number_text(PIE_CIRCUMFERENCE);
    format!("{filled_text} {circumference_text}")
}

fn glyph_style_of(status: StatusId) -> String {
    let color = status_of(status).color;
    format!("color:{color}")
}

const RING_RADIUS: f64 = 6.5;

const RING_LENGTH: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;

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

fn ring_key_of(is_complete: bool) -> String {
    if is_complete {
        return "complete".to_string();
    }
    "ring".to_string()
}

fn dash_offset_of(done: usize, total: usize) -> String {
    let share = share_of(done, total);
    let offset = RING_LENGTH * (1.0 - share);
    number_text(offset)
}

const RING_ARC: &str =
    "stroke-primary transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong)";

const COMPLETE_MARK: &str =
    "bg-success/15 text-success-foreground flex size-4 items-center justify-center rounded-full";

const STRIKE_TITLE: &str = "relative min-w-0 truncate text-[13px] transition-colors duration-200";

const STRIKE_LINE: &str = "bg-foreground/35 pointer-events-none absolute inset-x-0 top-1/2 h-px origin-left scale-x-0 transition-transform duration-200 ease-(--ease-out-strong)";

const SEGMENT: &str = "bg-foreground/10 relative h-1.5 min-w-1 flex-1 overflow-hidden rounded-full";

const SEGMENT_FILL: &str = "bg-success absolute inset-0 origin-left scale-x-0 rounded-full transition-transform duration-200 ease-(--ease-out-strong)";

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

fn fill_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[SEGMENT_FILL, "scale-x-100"]);
    }
    cn(&[SEGMENT_FILL])
}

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
            stroke-dasharray=pie_dasharray_of(share)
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

#[component]
pub fn PersonAvatar(person: Person, #[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&["size-5 text-[9px]", class]);
    view! { <Avatar class=classes seed=person.name /> }
}

/// The arc of the share done.
#[component]
fn RingArc(done: Signal<usize>, total: Signal<usize>) -> impl IntoView {
    let dash_offset = move || dash_offset_of(done.get(), total.get());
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
                class=RING_ARC
            />
        </svg>
    }
}

/// The share of sub-tasks done; the arc travels on each check and becomes a
/// check mark once all are done.
#[component]
pub fn ProgressRing(
    #[prop(into)] done: Signal<usize>,
    #[prop(into)] total: Signal<usize>,
) -> impl IntoView {
    let is_complete = Signal::derive(move || is_complete_of(done.get(), total.get()));
    let ring_key = Signal::derive(move || ring_key_of(is_complete.get()));
    let ring = move || view! { <RingArc done=done total=total /> };
    view! {
        <Swap swap_key=ring_key>
            <Show when=move || is_complete.get() fallback=ring>
                <span class=COMPLETE_MARK>
                    <CheckIcon stroke_width=3.0 class="size-2.5" />
                </span>
            </Show>
        </Swap>
    }
}

/// A title that gets struck through from left to right when its sub-task is
/// done.
#[component]
pub fn StrikeTitle(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] is_done: Signal<bool>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    view! {
        <span class=move || title_class_of(is_done.get(), class)>
            {move || title.get()}
            <span aria-hidden="true" class=move || line_class_of(is_done.get())></span>
        </span>
    }
}

/// One segment per sub-task, filled from the left when it is done.
#[component]
pub fn SegmentMeter(
    #[prop(into)] states: Signal<Vec<bool>>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&["flex gap-0.5", class]);
    let indexes = move || 0..states.with(Vec::len);
    view! {
        <span aria-hidden="true" class=classes>
            <For each=indexes key=|index| *index let:index>
                <span class=SEGMENT>
                    <span class=move || {
                        let is_done = states.with(|all| all.get(index).copied().unwrap_or_default());
                        fill_class_of(is_done)
                    }></span>
                </span>
            </For>
        </span>
    }
}

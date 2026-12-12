use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::comment_model::{CommentItem, comment_of, comment_word_of};
use super::parts::comment_parts::CommentBlock;
use super::parts::motion_parts::{Swap, height_presence_of};

const LAST_READ_AT: &str = "2026-11-05T09:30:00";

const ROW: &str = "-mx-2 mb-1 rounded-lg px-2 py-2 transition-colors duration-300";

const UNREAD_ROW: &str = "bg-primary/[0.05] dark:bg-primary/[0.08]";

fn comments() -> Vec<CommentItem> {
    vec![
        comment_of(
            "u1",
            "sana",
            "2026-11-05T08:55:00",
            "I put the column picker behind a setting for now.",
        ),
        comment_of(
            "u2",
            "leo",
            "2026-11-05T09:12:00",
            "Thanks, I will turn it on for the billing team only.",
        ),
        comment_of(
            "u3",
            "tomas",
            "2026-11-05T10:05:00",
            "@Amara Okafor the time zone fix is in review. Dates now follow the account setting.",
        ),
        comment_of(
            "u4",
            "mei",
            "2026-11-05T10:40:00",
            "The download button is in. It reads the range from the filter above the table.",
        ),
    ]
}

/// A row of the list: the marker before the first unread comment, or a
/// comment.
#[derive(Clone, PartialEq)]
enum Row {
    Marker(usize),
    Comment(CommentItem),
}

fn is_after(at: &str, reference: &str) -> bool {
    at > reference
}

fn read_state_key_of(has_unread: bool) -> String {
    if has_unread {
        return "unread".to_string();
    }
    "read".to_string()
}

fn unread_of(last_read_at: &str) -> Vec<CommentItem> {
    let mut unread = comments();
    unread.retain(|comment| is_after(comment.at, last_read_at));
    unread
}

fn rows_of(last_read_at: &str) -> Vec<Row> {
    let unread = unread_of(last_read_at);
    let unread_count = unread.len();
    let first_unread_id = unread.first().map(|comment| comment.id.clone());
    let mut rows = Vec::new();
    for comment in comments() {
        let is_first_unread = first_unread_id.as_ref() == Some(&comment.id);
        if is_first_unread {
            rows.push(Row::Marker(unread_count));
        }
        rows.push(Row::Comment(comment));
    }
    rows
}

/// When the newest comment was written.
fn latest_at() -> &'static str {
    let all = comments();
    let latest = all.last();
    latest.map_or(LAST_READ_AT, |comment| comment.at)
}

fn row_key_of(row: &Row) -> String {
    match row {
        Row::Marker(_) => "new-marker".to_string(),
        Row::Comment(comment) => comment.id.clone(),
    }
}

fn row_class_of(is_unread: bool) -> String {
    if is_unread {
        return cn(&[ROW, UNREAD_ROW]);
    }
    ROW.to_string()
}

#[component]
fn NewMarker(count: usize, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <p class="flex items-center gap-2 pt-1 pb-2">
                <span class="bg-primary/10 text-primary-ink dark:bg-primary/20 inline-flex h-5 items-center rounded-full px-2 text-xs font-medium tabular-nums">
                    {format!("{count} new")}
                </span>
                <span class="text-muted-foreground text-xs">"since your last visit"</span>
            </p>
        </li>
    }
}

#[component]
fn CommentRow(comment: CommentItem, last_read_at: RwSignal<&'static str>) -> impl IntoView {
    let at = comment.at;
    let is_unread = Signal::derive(move || is_after(at, last_read_at.get()));
    view! {
        <li class=move || row_class_of(is_unread.get())>
            <CommentBlock comment=comment />
            <Show when=move || is_unread.get()>
                <span class="sr-only">"Unread"</span>
            </Show>
        </li>
    }
}

fn row_view_of(
    row: Row,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    last_read_at: RwSignal<&'static str>,
) -> AnyView {
    match row {
        Row::Marker(count) => {
            view! { <NewMarker count=count presence=presence motion=motion /> }.into_any()
        }
        Row::Comment(comment) => {
            view! { <CommentRow comment=comment last_read_at=last_read_at /> }.into_any()
        }
    }
}

/// Comments with the unread ones tinted under a "new" marker, and a button
/// that marks them all as read.
#[component]
pub fn Comment07() -> impl IntoView {
    let last_read_at = RwSignal::new(LAST_READ_AT);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let unread_count = Signal::derive(move || last_read_at.with(|at| unread_of(at).len()));
    let read_key = Signal::derive(move || read_state_key_of(unread_count.get() > 0));
    let rows = Signal::derive(move || last_read_at.with(|at| rows_of(at)));
    let list = use_presence_list(rows, row_key_of, PresenceMode::Sync);
    let total = comments().len();
    let latest_at = latest_at();
    let state_view = move || {
        let count = unread_count.get();
        if count > 0 {
            let word = comment_word_of(count);
            let label = format!("Mark {count} {word} as read");
            return view! {
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| last_read_at.set(latest_at)
                >
                    {label}
                </Button>
            }
            .into_any();
        }
        view! {
            <span role="status" class="text-muted-foreground inline-flex h-7 items-center text-xs">
                "All caught up"
            </span>
        }
        .into_any()
    };
    view! {
        <section aria-label="Comments" class="w-full max-w-md">
            <header class="flex min-h-8 items-center justify-between gap-3">
                <h3 class="text-sm font-medium">
                    "Comments "
                    <span class="text-muted-foreground font-normal tabular-nums">{total}</span>
                </h3>
                <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width>
                    <Swap swap_key=read_key>{state_view}</Swap>
                </AnimatedSize>
            </header>
            <ul class="mt-2">
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    {row_view_of(row.item, row.presence, motion, last_read_at)}
                </For>
            </ul>
        </section>
    }
}

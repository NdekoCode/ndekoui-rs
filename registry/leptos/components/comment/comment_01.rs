use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use super::parts::comment_field::CommentField;
use super::parts::comment_model::{CommentItem, comment_of, draft_comment_of, reply_word_of};
use super::parts::comment_parts::{CommentBlock, TEXT_ACTION};
use super::parts::motion_parts::{Swap, height_presence_of};

const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

#[derive(Clone)]
struct Thread {
    comment: CommentItem,
    replies: Vec<CommentItem>,
}

fn threads() -> Vec<Thread> {
    let first = Thread {
        comment: comment_of(
            "c1",
            "sana",
            "2026-11-05T08:40:00",
            "Should the export include voided invoices? Finance filters them out by hand today.",
        ),
        replies: vec![
            comment_of(
                "c2",
                "leo",
                "2026-11-05T09:05:00",
                "I would keep them with a Status column, so the totals still match the ledger.",
            ),
            comment_of(
                "c3",
                "tomas",
                "2026-11-05T09:22:00",
                "Agreed. @Sana Iqbal can you confirm with finance before Léo adds the column?",
            ),
        ],
    };
    let second = Thread {
        comment: comment_of(
            "c4",
            "mei",
            "2026-11-05T10:10:00",
            "The download button can sit next to the date filter, since it reads the same range.",
        ),
        replies: Vec::new(),
    };
    vec![first, second]
}

fn fold_label_of(count: usize, shows_replies: bool) -> String {
    let word = reply_word_of(count);
    if shows_replies {
        return format!("Hide {word}");
    }
    format!("Show {count} {word}")
}

fn chevron_class_of(shows_replies: bool) -> String {
    if shows_replies {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    CHEVRON.to_string()
}

fn reply_key_of(reply: &CommentItem) -> String {
    reply.id.clone()
}

#[component]
fn ReplyRow(
    reply: CommentItem,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <CommentBlock comment=reply avatar_class="size-6 text-[9px]" class="pt-3" />
        </li>
    }
}

/// A comment, its replies that fold away, and a field to answer it.
#[component]
fn ThreadView(thread: Thread) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let replies = RwSignal::new(thread.replies);
    let shows_replies = RwSignal::new(true);
    let is_replying = RwSignal::new(false);
    let replies_id = use_id();
    let reply_count = Signal::derive(move || replies.with(Vec::len));
    let has_replies = move || reply_count.get() > 0;
    let fold_label = Signal::derive(move || fold_label_of(reply_count.get(), shows_replies.get()));
    let rows = use_presence_list(replies, reply_key_of, PresenceMode::Sync);
    let replies_presence = use_presence(shows_replies, motion);
    let field_presence = use_presence(is_replying, motion);
    let post_reply = move |body: String| {
        let reply = draft_comment_of(&body);
        replies.update(|current| current.push(reply));
        shows_replies.set(true);
        is_replying.set(false);
    };
    let controls_id = replies_id.clone();
    view! {
        <li class="py-3">
            <CommentBlock comment=thread.comment />
            <div class="mt-1 flex items-center gap-3 ps-10">
                <button
                    type="button"
                    aria-expanded=move || is_replying.get().to_string()
                    on:click=move |_| is_replying.set(true)
                    class=TEXT_ACTION
                >
                    "Reply"
                </button>
                <Show when=has_replies>
                    <button
                        type="button"
                        aria-expanded=move || shows_replies.get().to_string()
                        aria-controls=controls_id.clone()
                        on:click=move |_| shows_replies.update(|current| *current = !*current)
                        class=TEXT_ACTION
                    >
                        <ChevronDownIcon class=Signal::derive(move || chevron_class_of(shows_replies.get())) />
                        <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width>
                            <Swap swap_key=fold_label>{move || fold_label.get()}</Swap>
                        </AnimatedSize>
                    </button>
                </Show>
            </div>
            <div id=replies_id class="ps-10">
                <Show when=move || replies_presence.is_mounted()>
                    <ul
                        class="overflow-hidden"
                        style=move || replies_presence.style()
                        node_ref=replies_presence.node()
                    >
                        <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                            <ReplyRow reply=row.item presence=row.presence motion=motion />
                        </For>
                    </ul>
                </Show>
                <Show when=move || field_presence.is_mounted()>
                    <div
                        class="-mx-1 overflow-hidden px-1 pb-1"
                        style=move || field_presence.style()
                        node_ref=field_presence.node()
                    >
                        <CommentField
                            auto_focus=true
                            placeholder="Write a reply"
                            submit_label="Reply"
                            on_submit=post_reply
                            on_cancel=move |_| is_replying.set(false)
                            class="pt-3"
                        />
                    </div>
                </Show>
            </div>
        </li>
    }
}

/// Comment threads whose replies fold away, each with a field to answer it.
#[component]
pub fn Comment01() -> impl IntoView {
    let views = move || {
        threads()
            .into_iter()
            .map(|thread| view! { <ThreadView thread=thread /> })
            .collect_view()
    };
    view! {
        <section aria-label="Comments" class="w-full max-w-md">
            <h3 class="text-sm font-medium">"Comments"</h3>
            <ul class="mt-1">{views}</ul>
        </section>
    }
}

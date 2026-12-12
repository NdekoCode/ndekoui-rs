use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::ui::animated_size::AnimatedSize;

use super::parts::comment_field::CommentField;
use super::parts::comment_model::{comment_of, draft_comment_of};
use super::parts::comment_parts::{CommentMeta, CommentText, PersonAvatar};
use super::parts::motion_parts::{ENTER, height_presence_of};
use super::parts::people::person_of;
use super::parts::time::NOW;

const FIRST_TYPING_MS: u64 = 3200;

const TYPING_STARTS_AFTER_MS: u64 = 900;

const TYPING_LASTS_MS: u64 = 2600;

const DOT_DELAYS: [f64; 3] = [0.0, 0.15, 0.3];

const DOT_ROUND_SECONDS: f64 = 1.2;

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

/// The look a dot has before it breathes, as motion's first keyframe
/// writes it.
const DOT_FIRST_STYLE: &str = "opacity:0.25";

const FIRST_REPLY: &str = "Bold is fine, finance prints it anyway.";

/// A row of the thread: a comment, or someone still typing one.
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: String,
    author_id: &'static str,
    at: &'static str,
    /// Empty while the author is still typing.
    body: Option<String>,
}

#[derive(Clone, Copy)]
struct Reply {
    author_id: &'static str,
    body: &'static str,
}

const LATER_REPLIES: [Reply; 2] = [
    Reply {
        author_id: "tomas",
        body: "Thanks, I will check it on the October file after lunch.",
    },
    Reply {
        author_id: "leo",
        body: "Noted. I will fold that into the totals row change.",
    },
];

const CONTENT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// The new content of a row fades in; the old one goes at once.
const CONTENT_FADE: PresenceMotion = PresenceMotion {
    initial: CONTENT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: CONTENT_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

fn first_entries() -> Vec<Entry> {
    vec![
        Entry {
            id: "w1".to_string(),
            author_id: "leo",
            at: "2026-11-05T10:31:00",
            body: Some("Totals row is done. Anyone against bold for that last line?".to_string()),
        },
        Entry {
            id: "w2".to_string(),
            author_id: "sana",
            at: NOW,
            body: None,
        },
    ]
}

fn content_key_of(entry: &Entry) -> String {
    let id = &entry.id;
    if entry.body.is_none() {
        return format!("{id}-typing");
    }
    format!("{id}-comment")
}

fn entry_key_of(entry: &Entry) -> String {
    entry.id.clone()
}

fn with_body(entries: &mut [Entry], entry_id: &str, body: &str) {
    let mut candidates = entries.iter_mut();
    let found = candidates.find(|entry| entry.id == entry_id);
    if let Some(entry) = found {
        entry.body = Some(body.to_string());
    }
}

/// The entry `id` names, or the one the row showed last once it is gone.
fn held_entry_of(previous: Option<&Entry>, entries: &[Entry], id: &str) -> Entry {
    let mut candidates = entries.iter();
    let found = candidates.find(|entry| entry.id == id);
    if let Some(entry) = found {
        return entry.clone();
    }
    let fallback = first_entries().remove(0);
    previous.cloned().unwrap_or(fallback)
}

fn dot_plan(delay: f64) -> KeyframeLoop {
    let values = [LoopValue::Opacity(vec![0.25, 1.0, 0.25])];
    let timing = LoopTiming {
        duration: DOT_ROUND_SECONDS,
        ease: LINEAR,
        delay,
    };
    KeyframeLoop::new(&values, timing)
}

#[component]
fn TypingDot(delay: f64) -> impl IntoView {
    let looped = use_keyframe_loop(Signal::stored(dot_plan(delay)));
    view! {
        <span
            class="bg-muted-foreground size-1.5 rounded-full"
            style=DOT_FIRST_STYLE
            node_ref=looped
        ></span>
    }
}

#[component]
fn TypingDots() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let dots = move || {
        if should_reduce_motion.get() {
            return DOT_DELAYS
                .map(|_| view! { <span class="bg-muted-foreground/60 size-1.5 rounded-full"></span> })
                .into_any();
        }
        DOT_DELAYS
            .map(|delay| view! { <TypingDot delay=delay /> })
            .into_any()
    };
    view! {
        <span aria-hidden="true" class="flex gap-1">
            {dots}
        </span>
    }
}

fn content_view_of(entry: Entry) -> AnyView {
    let person = person_of(entry.author_id);
    let Some(body) = entry.body else {
        let typing = format!("{} is typing", person.first_name);
        return view! {
            <p class="text-muted-foreground flex min-h-7 items-center gap-2 text-xs">
                <TypingDots />
                {typing}
            </p>
        }
        .into_any();
    };
    let comment = comment_of(&entry.id, entry.author_id, entry.at, &body);
    view! {
        <div class="flex min-h-7 items-center">
            <CommentMeta comment=comment />
        </div>
        <CommentText body=body />
    }
    .into_any()
}

#[component]
fn EntryContent(entry: Entry, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, CONTENT_FADE);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {content_view_of(entry)}
        </div>
    }
}

/// One row that holds the typing state, then becomes the comment once it is
/// sent.
#[component]
fn EntryRow(
    id: String,
    entries: RwSignal<Vec<Entry>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let entry = Memo::new(move |previous: Option<&Entry>| {
        entries.with(|entries| held_entry_of(previous, entries, &id))
    });
    let person = person_of(entry.get_untracked().author_id);
    let contents = use_swap(entry, content_key_of);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex gap-3 py-2">
                <PersonAvatar person=person />
                <AnimatedSize class="min-w-0 flex-1">
                    <For each=move || contents.rows() key=|row| row.key.clone() let:row>
                        <EntryContent entry=row.item presence=row.presence />
                    </For>
                </AnimatedSize>
            </div>
        </li>
    }
}

/// Someone answers after a while: their typing row shows first, then turns
/// into the comment.
fn answer(timeouts: Timeouts, entries: RwSignal<Vec<Entry>>, reply: Reply, reply_index: usize) {
    let typing_id = format!("reply-{reply_index}");
    let typing = Entry {
        id: typing_id.clone(),
        author_id: reply.author_id,
        at: NOW,
        body: None,
    };
    let start_typing = move || {
        entries.update(|current| current.push(typing));
        let send = move || entries.update(|current| with_body(current, &typing_id, reply.body));
        timeouts.schedule(send, TYPING_LASTS_MS);
    };
    timeouts.schedule(start_typing, TYPING_STARTS_AFTER_MS);
}

/// A comment thread that shows who is typing, each typing row turning into
/// the comment once it is sent; a comment of one's own draws a reply.
#[component]
pub fn Comment08() -> impl IntoView {
    let entries = RwSignal::new(first_entries());
    let replies_used = RwSignal::new(0usize);
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let list = use_presence_list(entries, entry_key_of, PresenceMode::Sync);
    Effect::new(move |_| {
        let send_first = move || entries.update(|current| with_body(current, "w2", FIRST_REPLY));
        timeouts.schedule(send_first, FIRST_TYPING_MS);
    });
    let post = move |body: String| {
        let comment = draft_comment_of(&body);
        let entry = Entry {
            id: comment.id,
            author_id: comment.author_id,
            at: comment.at,
            body: Some(comment.body),
        };
        entries.update(|current| current.push(entry));
        let used = replies_used.get_untracked();
        let Some(reply) = LATER_REPLIES.get(used) else {
            return;
        };
        replies_used.set(used + 1);
        answer(timeouts, entries, *reply, used);
    };
    view! {
        <section aria-label="Comments" class="w-full max-w-md">
            <h3 class="text-sm font-medium">"Comments"</h3>
            <ul aria-live="polite" class="mt-1">
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    <EntryRow id=row.key entries=entries presence=row.presence motion=motion />
                </For>
            </ul>
            <CommentField placeholder="Write a comment" on_submit=post class="mt-2" />
        </section>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_timeouts::{Timeouts, use_timeouts};
use crate::components::animated_size::AnimatedSize;

use self::parts::comment_field::CommentField;
use self::parts::comment_model::{comment_of, draft_comment_of};
use self::parts::comment_parts::{CommentMeta, CommentText, PersonAvatar};
use self::parts::motion_parts::{ENTER, height_presence_of};
use self::parts::people::person_of;
use self::parts::time::NOW;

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
fn TypingDot(delay: f64) -> Element {
    let looped = use_keyframe_loop(&dot_plan(delay));
    rsx! {
        span {
            class: "bg-muted-foreground size-1.5 rounded-full",
            style: DOT_FIRST_STYLE,
            "data-ndekoui-loop": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
        }
    }
}

#[component]
fn TypingDots() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    rsx! {
        span { aria_hidden: "true", class: "flex gap-1",
            for delay in DOT_DELAYS {
                if should_reduce_motion() {
                    span {
                        key: "{delay}",
                        class: "bg-muted-foreground/60 size-1.5 rounded-full",
                    }
                } else {
                    TypingDot { key: "{delay}", delay }
                }
            }
        }
    }
}

fn content_view_of(entry: &Entry) -> Element {
    let person = person_of(entry.author_id);
    let Some(body) = entry.body.clone() else {
        let first_name = person.first_name;
        return rsx! {
            p { class: "text-muted-foreground flex min-h-7 items-center gap-2 text-xs",
                TypingDots {}
                "{first_name} is typing"
            }
        };
    };
    let comment = comment_of(&entry.id, entry.author_id, entry.at, &body);
    rsx! {
        div { class: "flex min-h-7 items-center",
            CommentMeta { comment }
        }
        CommentText { body }
    }
}

#[component]
fn EntryContent(entry: Entry, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, CONTENT_FADE);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content_view_of(&entry)}
        }
    }
}

/// One row that holds the typing state, then becomes the comment once it is
/// sent.
#[component]
fn EntryRow(entry: Entry, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let person = person_of(entry.author_id);
    let contents = use_swap(&entry, content_key_of);
    let rows = contents.rows();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            div { class: "flex gap-3 py-2",
                PersonAvatar { person }
                AnimatedSize { class: "min-w-0 flex-1",
                    for row in rows {
                        EntryContent {
                            key: "{row.key}",
                            entry: row.item,
                            presence: row.presence,
                        }
                    }
                }
            }
        }
    }
}

/// Someone answers after a while: their typing row shows first, then turns
/// into the comment.
fn answer(timeouts: Timeouts, mut entries: Signal<Vec<Entry>>, reply: Reply, reply_index: usize) {
    let typing_id = format!("reply-{reply_index}");
    let typing = Entry {
        id: typing_id.clone(),
        author_id: reply.author_id,
        at: NOW,
        body: None,
    };
    let start_typing = move || {
        entries.write().push(typing);
        let send = move || with_body(&mut entries.write(), &typing_id, reply.body);
        timeouts.schedule(send, TYPING_LASTS_MS);
    };
    timeouts.schedule(start_typing, TYPING_STARTS_AFTER_MS);
}

/// A comment thread that shows who is typing, each typing row turning into
/// the comment once it is sent; a comment of one's own draws a reply.
#[component]
pub fn Comment08() -> Element {
    let mut entries = use_signal(first_entries);
    let mut replies_used = use_signal(|| 0usize);
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let list = use_presence_list(&entries.read(), entry_key_of, PresenceMode::Sync);
    let rows = list.rows();
    // Runs once, after the first render in the browser.
    use_effect(move || {
        let send_first = move || with_body(&mut entries.write(), "w2", FIRST_REPLY);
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
        entries.write().push(entry);
        let used = *replies_used.peek();
        let Some(reply) = LATER_REPLIES.get(used) else {
            return;
        };
        replies_used.set(used + 1);
        answer(timeouts, entries, *reply, used);
    };
    rsx! {
        section { aria_label: "Comments", class: "w-full max-w-md",
            h3 { class: "text-sm font-medium", "Comments" }
            ul { aria_live: "polite", class: "mt-1",
                for row in rows {
                    EntryRow {
                        key: "{row.key}",
                        entry: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
            CommentField {
                placeholder: "Write a comment",
                on_submit: post,
                class: "mt-2",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

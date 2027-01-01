use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::motion::{
    CubicBezier, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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

fn dot_first_style_look() -> Look {
    Look::new().opacity(0.25)
}

const FIRST_REPLY: &str = "Bold is fine, finance prints it anyway.";

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: String,
    author_id: &'static str,
    at: &'static str,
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

struct TypingDot {
    key: Key,
    delay: f64,
}

component!(TypingDot);

impl TypingDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            delay: 0.0,
        }
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }
}

impl RenderOnce for TypingDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { delay, .. } = self;

        let looped = use_keyframe_loop(window, cx, &dot_plan(delay));
        div()
            .look(cn([
                Look::new()
                    .bg(theme().muted_foreground)
                    .size_1p5()
                    .rounded_full(),
                dot_first_style_look(),
            ]))
            .carried(looped)
    }
}

struct TypingDots {
    key: Key,
}

component!(TypingDots);

impl TypingDots {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TypingDots {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        div()
            .look(Look::new().flex().gap_1())
            .data("aria-hidden", true)
            .children(DOT_DELAYS.into_iter().map(|delay| {
                if should_reduce_motion() {
                    return div()
                        .id(delay.to_string())
                        .look(
                            Look::new()
                                .bg(theme().muted_foreground.opacity(0.6))
                                .size_1p5()
                                .rounded_full(),
                        )
                        .into_any_element();
                }
                TypingDot::new()
                    .key(delay.to_string())
                    .delay(delay)
                    .into_any_element()
            }))
    }
}

fn content_view_of(entry: &Entry) -> Roots {
    let person = person_of(entry.author_id);
    let Some(body) = entry.body.clone() else {
        let first_name = person.first_name;
        return Roots::new().child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .min_h_7()
                        .items_center()
                        .gap_2()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(TypingDots::new())
                .child(format!("{first_name} is typing")),
        );
    };
    let comment = comment_of(&entry.id, entry.author_id, entry.at, &body);
    Roots::new()
        .child(
            div()
                .look(Look::new().flex().min_h_7().items_center())
                .child(CommentMeta::new(comment)),
        )
        .child(CommentText::new().body(body))
}

struct EntryContent {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
}

component!(EntryContent);

impl EntryContent {
    #[track_caller]
    pub fn new(entry: Entry, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
        }
    }
}

impl RenderOnce for EntryContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, CONTENT_FADE);
        div()
            .look(presence.look())
            .children(content_view_of(&entry))
            .carried(presence)
    }
}

struct EntryRow {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(EntryRow);

impl EntryRow {
    #[track_caller]
    pub fn new(entry: Entry, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
        }
    }
}

impl RenderOnce for EntryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let person = person_of(entry.author_id);
        let contents = use_swap(window, cx, &entry, content_key_of);
        let rows = contents.rows();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().gap_3().py_2())
                    .child(PersonAvatar::new(person))
                    .child(
                        AnimatedSize::new()
                            .look(Look::new().min_w_0().flex_1())
                            .children(rows.into_iter().map(|row| {
                                EntryContent::new(row.item, row.presence).key(row.key.clone())
                            })),
                    ),
            )
            .carried(presence)
    }
}

fn answer(timeouts: Timeouts, entries: Signal<Vec<Entry>>, reply: Reply, reply_index: usize) {
    let typing_id = format!("reply-{reply_index}");
    let typing = Entry {
        id: typing_id.clone(),
        author_id: reply.author_id,
        at: NOW,
        body: None,
    };
    let start_typing = {
        let timeouts = timeouts.clone();
        move || {
            entries.write().push(typing);
            let send = {
                let entries = entries.clone();
                let reply = reply.clone();
                let typing_id = typing_id.clone();
                move || with_body(&mut entries.write(), &typing_id, reply.body)
            };
            timeouts.schedule(send, TYPING_LASTS_MS);
        }
    };
    timeouts.schedule(start_typing, TYPING_STARTS_AFTER_MS);
}

pub struct Comment08 {
    key: Key,
}

component!(Comment08);
ndekoui_gpui::default_new!(Comment08);

#[allow(dead_code)]
impl Comment08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = use_signal(window, cx, first_entries);
        let replies_used = use_signal(window, cx, || 0usize);
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let list = use_presence_list(
            window,
            cx,
            &entries.read(),
            entry_key_of,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        use_effect(window, cx, {
            let entries = entries.clone();
            let timeouts = timeouts.clone();
            move || {
                let send_first = {
                    let entries = entries.clone();
                    move || with_body(&mut entries.write(), "w2", FIRST_REPLY)
                };
                timeouts.schedule(send_first, FIRST_TYPING_MS);
            }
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
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Comments")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Comments"),
            )
            .child(
                div().look(Look::new().mt_1()).role(Role::List).children(
                    rows.into_iter().map(|row| {
                        EntryRow::new(row.item, row.presence, motion).key(row.key.clone())
                    }),
                ),
            )
            .child(
                CommentField::new()
                    .look(Look::new().mt_2())
                    .placeholder("Write a comment")
                    .on_submit(post),
            )
    }
}

use std::cmp::Ordering;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::animated_size::AnimatedSize;

use super::comment_composer::CommentComposer;
use super::data::{NOW, TaskComment, WorkEvent, WorkEventKind};
use super::motion_parts::{ENTER, FADE_PRESENCE, RollingCount, height_presence_of};
use super::work_glyphs::{CommentText, EventGlyph, PersonAvatar};
use super::work_model::{actor_name_of, clock_of, person_of, relative_time_of};

const PANE: &str = "bg-card hairline-ring ring-border flex min-h-0 flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DOT_DELAYS: [f64; 3] = [0.0, 0.15, 0.3];

const DOT_ROUND_SECONDS: f64 = 1.2;

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

/// The look a dot has before it breathes, as motion's first keyframe
/// writes it.
const DOT_FIRST_STYLE: &str = "opacity:0.25";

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

/// Brings the end of the conversation into sight: at once the first time,
/// then with a glide unless motion is reduced.
const SCROLL_TO_END: &str = r#"
const [mark, isFirst, behavior] = await dioxus.recv();
const area = document.querySelector(`[data-ndekoui-conversation="${mark}"]`);
if (area && isFirst) {
  area.scrollTop = area.scrollHeight;
}
if (area && !isFirst) {
  area.scrollTo({ top: area.scrollHeight, behavior });
}
"#;

/// Someone answering, drawn as a typing row until the reply arrives.
#[derive(Clone, Debug, PartialEq)]
pub struct Typing {
    pub id: String,
    pub author_id: &'static str,
}

/// A comment, or the place of one still being typed.
#[derive(Clone, Debug, PartialEq)]
struct CommentItem {
    comment: TaskComment,
    is_typing: bool,
}

/// A row of the conversation: a comment or a change made around it.
#[derive(Clone, Debug, PartialEq)]
enum Item {
    Comment(CommentItem),
    Event(WorkEvent),
}

fn comment_item_of(comment: &TaskComment) -> Item {
    let entry = CommentItem {
        comment: comment.clone(),
        is_typing: false,
    };
    Item::Comment(entry)
}

fn event_item_of(event: &WorkEvent) -> Item {
    Item::Event(event.clone())
}

/// The typing row sorts after everything else.
fn typing_item_of(typing: &Typing) -> Item {
    let placeholder = TaskComment {
        id: typing.id.clone(),
        author_id: typing.author_id,
        at: NOW,
        body: String::new(),
        seq: u64::MAX,
    };
    let entry = CommentItem {
        comment: placeholder,
        is_typing: true,
    };
    Item::Comment(entry)
}

fn is_shown_event(event: &&WorkEvent) -> bool {
    event.kind != WorkEventKind::Comment
}

fn item_key_of(item: &Item) -> String {
    match item {
        Item::Comment(entry) => entry.comment.id.clone(),
        Item::Event(event) => event.id.clone(),
    }
}

fn at_of(item: &Item) -> &'static str {
    match item {
        Item::Comment(entry) => entry.comment.at,
        Item::Event(event) => event.at,
    }
}

fn seq_of(item: &Item) -> u64 {
    match item {
        Item::Comment(entry) => entry.comment.seq,
        Item::Event(event) => event.seq,
    }
}

fn by_time_then_order(first: &Item, second: &Item) -> Ordering {
    let by_time = at_of(first).cmp(at_of(second));
    let by_order = seq_of(first).cmp(&seq_of(second));
    by_time.then(by_order)
}

/// Comments and the changes made around them, in the order they happened.
fn items_of(comments: &[TaskComment], events: &[WorkEvent], typing: Option<&Typing>) -> Vec<Item> {
    let comment_items = comments.iter().map(comment_item_of);
    let shown_events = events.iter().filter(is_shown_event);
    let event_items = shown_events.map(event_item_of);
    let mut items: Vec<Item> = comment_items.collect();
    items.extend(event_items);
    if let Some(typing) = typing {
        let typing_item = typing_item_of(typing);
        items.push(typing_item);
    }
    items.sort_by(by_time_then_order);
    items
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

/// A dot that breathes, a little after the one before it.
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

/// Three dots that breathe in turn; still under reduced motion.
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

fn content_key_of(entry: &CommentItem) -> String {
    if entry.is_typing {
        return "typing".to_string();
    }
    "comment".to_string()
}

fn content_view_of(entry: &CommentItem) -> Element {
    let comment = &entry.comment;
    if entry.is_typing {
        let person = person_of(comment.author_id);
        let first_name = person.first_name;
        return rsx! {
            p { class: "text-muted-foreground flex min-h-7 items-center gap-2 text-xs",
                TypingDots {}
                "{first_name} is typing"
            }
        };
    }
    let name = actor_name_of(comment.author_id);
    let time = relative_time_of(comment.at);
    rsx! {
        p { class: "flex min-h-7 items-center gap-1.5 text-[13px]",
            span { class: "truncate font-medium", "{name}" }
            span { aria_hidden: "true", class: "text-muted-foreground", "·" }
            time {
                datetime: "{comment.at}",
                class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                "{time}"
            }
        }
        CommentText { body: comment.body.clone() }
    }
}

/// What a comment row says: someone typing, or the comment itself.
#[component]
fn EntryContent(entry: CommentItem, presence: PresenceRow) -> Element {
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

/// One row that holds the typing state, then becomes the comment once it
/// is sent.
#[component]
fn CommentEntry(entry: CommentItem, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let person = person_of(entry.comment.author_id);
    let contents = use_swap(&entry, content_key_of);
    let rows = contents.rows();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            div { class: "flex gap-3 py-2",
                PersonAvatar { person, class: "size-7 text-[10px]" }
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

/// A change made around the comments, in small type.
#[component]
fn EventLine(event: WorkEvent, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, FADE_PRESENCE);
    let name = actor_name_of(event.actor_id);
    let clock = clock_of(event.at);
    rsx! {
        li {
            class: "flex gap-3 py-1.5 ps-0.5",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            EventGlyph { kind: event.kind, class: "size-6" }
            p { class: "text-muted-foreground min-w-0 flex-1 pt-0.5 text-xs leading-5",
                span { class: "text-foreground font-medium", "{name}" }
                " "
                "{event.text}"
                time { datetime: "{event.at}", class: "ms-1.5 tabular-nums", "{clock}" }
            }
        }
    }
}

/// A row of the list: a comment entry or a change line.
#[component]
fn ItemRow(item: Item, presence: PresenceRow, motion: PresenceMotion) -> Element {
    match item {
        Item::Event(event) => rsx! {
            EventLine { event, presence }
        },
        Item::Comment(entry) => rsx! {
            CommentEntry { entry, presence, motion }
        },
    }
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn scroll_to_end(mark: String, is_first: bool, should_reduce_motion: bool) {
    let behavior = scroll_behavior_of(should_reduce_motion);
    let script = document::eval(SCROLL_TO_END);
    let _ = script.send((mark, is_first, behavior));
}

fn comment_word_of(count: usize) -> String {
    if count == 1 {
        return "comment".to_string();
    }
    "comments".to_string()
}

/// The comments of the task and the changes made around them, in the order
/// they happened, with someone typing as they answer and the field to write
/// to the team.
#[component]
pub fn ConversationPane(
    comments: Vec<TaskComment>,
    events: Vec<WorkEvent>,
    typing: Option<Typing>,
    on_post: EventHandler<String>,
    class: String,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = height_presence_of(reduce);
    let area_mark = use_id();
    let mut is_area_mounted = use_signal(|| false);
    let mut has_scrolled = use_hook(|| CopyValue::new(false));
    let items = items_of(&comments, &events, typing.as_ref());
    let item_count = items.len();
    let comment_count = comments.len();
    let comment_word = comment_word_of(comment_count);
    let comment_value = comment_count as f64;
    let pane_class = cn(&[PANE, class.as_str()]);
    let list = use_presence_list(&items, item_key_of, PresenceMode::Sync);
    let rows = list.rows();
    let shown_mark = is_area_mounted().then(|| area_mark.clone());
    let follow = use_reactive(
        (&item_count, &reduce, &shown_mark),
        move |(_item_count, reduce, shown_mark)| {
            let Some(mark) = shown_mark else {
                return;
            };
            let is_first = !*has_scrolled.peek();
            has_scrolled.set(true);
            scroll_to_end(mark, is_first, reduce);
        },
    );
    use_effect(follow);
    rsx! {
        aside { aria_label: "Conversation", class: pane_class,
            header { class: "flex items-baseline justify-between gap-3 px-4 pt-4",
                h2 { class: "text-sm font-medium", "Conversation" }
                p { class: "text-muted-foreground text-xs",
                    RollingCount { value: comment_count }
                    " "
                    WordRoll { text: comment_word, value: comment_value }
                }
            }
            div {
                class: "min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 py-2",
                "data-ndekoui-conversation": shown_mark,
                onmounted: move |_| is_area_mounted.set(true),
                ul { aria_live: "polite",
                    for row in rows {
                        ItemRow {
                            key: "{row.key}",
                            item: row.item,
                            presence: row.presence,
                            motion,
                        }
                    }
                }
            }
            CommentComposer { on_submit: on_post, class: "px-4 pt-2 pb-4" }
        }
    }
}

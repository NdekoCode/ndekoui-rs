use std::cmp::Ordering;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::motion::{
    CubicBezier, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

fn live_event_of(item: &Item, id: &str) -> Option<WorkEvent> {
    let Item::Event(event) = item else {
        return None;
    };
    if event.id != id {
        return None;
    }
    Some(event.clone())
}

/// The change `first` started as, as the list holds it now, or as the row
/// showed it last once it is gone.
fn held_event_of(previous: Option<&WorkEvent>, items: &[Item], first: &WorkEvent) -> WorkEvent {
    let mut candidates = items.iter();
    let found = candidates.find_map(|item| live_event_of(item, &first.id));
    if let Some(event) = found {
        return event;
    }
    let held = previous.unwrap_or(first);
    held.clone()
}

fn live_entry_of(item: &Item, id: &str) -> Option<CommentItem> {
    let Item::Comment(entry) = item else {
        return None;
    };
    if entry.comment.id != id {
        return None;
    }
    Some(entry.clone())
}

/// The comment row `first` started as, as the list holds it now, or as the
/// row showed it last once it is gone.
fn held_entry_of(
    previous: Option<&CommentItem>,
    items: &[Item],
    first: &CommentItem,
) -> CommentItem {
    let mut candidates = items.iter();
    let found = candidates.find_map(|item| live_entry_of(item, &first.comment.id));
    if let Some(entry) = found {
        return entry;
    }
    let held = previous.unwrap_or(first);
    held.clone()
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

/// Three dots that breathe in turn; still under reduced motion.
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

fn content_key_of(entry: &CommentItem) -> String {
    if entry.is_typing {
        return "typing".to_string();
    }
    "comment".to_string()
}

fn content_view_of(entry: CommentItem) -> AnyView {
    let comment = entry.comment;
    if entry.is_typing {
        let person = person_of(comment.author_id);
        let typing = format!("{} is typing", person.first_name);
        return view! {
            <p class="text-muted-foreground flex min-h-7 items-center gap-2 text-xs">
                <TypingDots />
                {typing}
            </p>
        }
        .into_any();
    }
    let name = actor_name_of(comment.author_id);
    let time = relative_time_of(comment.at);
    view! {
        <p class="flex min-h-7 items-center gap-1.5 text-[13px]">
            <span class="truncate font-medium">{name}</span>
            <span aria-hidden="true" class="text-muted-foreground">
                "·"
            </span>
            <time
                datetime=comment.at
                class="text-muted-foreground shrink-0 text-xs tabular-nums"
            >
                {time}
            </time>
        </p>
        <CommentText body=comment.body />
    }
    .into_any()
}

/// What a comment row says: someone typing, or the comment itself.
#[component]
fn EntryContent(entry: CommentItem, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, CONTENT_FADE);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {content_view_of(entry)}
        </div>
    }
}

/// One row that holds the typing state, then becomes the comment once it
/// is sent.
#[component]
fn CommentEntry(
    entry: Memo<CommentItem>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let author_id = entry.with_untracked(|shown| shown.comment.author_id);
    let person = person_of(author_id);
    let contents = use_swap(entry, content_key_of);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex gap-3 py-2">
                <PersonAvatar person=person class="size-7 text-[10px]" />
                <AnimatedSize class="min-w-0 flex-1">
                    <For each=move || contents.rows() key=|row| row.key.clone() let:row>
                        <EntryContent entry=row.item presence=row.presence />
                    </For>
                </AnimatedSize>
            </div>
        </li>
    }
}

fn event_text_view_of(event: WorkEvent) -> impl IntoView + use<> {
    let name = actor_name_of(event.actor_id);
    let clock = clock_of(event.at);
    view! {
        <p class="text-muted-foreground min-w-0 flex-1 pt-0.5 text-xs leading-5">
            <span class="text-foreground font-medium">{name}</span>
            " "
            {event.text}
            <time datetime=event.at class="ms-1.5 tabular-nums">
                {clock}
            </time>
        </p>
    }
}

/// A change made around the comments, in small type.
#[component]
fn EventLine(event: Memo<WorkEvent>, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, FADE_PRESENCE);
    let kind = event.with_untracked(|shown| shown.kind);
    view! {
        <li
            class="flex gap-3 py-1.5 ps-0.5"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <EventGlyph kind=kind class="size-6" />
            {move || event_text_view_of(event.get())}
        </li>
    }
}

/// A row of the list; it follows its item, which a kept row of `For` does
/// not see change.
#[component]
fn ItemRow(
    first: Item,
    items: Memo<Vec<Item>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    match first {
        Item::Event(first) => {
            let event = Memo::new(move |previous: Option<&WorkEvent>| {
                items.with(|all| held_event_of(previous, all, &first))
            });
            view! { <EventLine event=event presence=presence /> }.into_any()
        }
        Item::Comment(first) => {
            let entry = Memo::new(move |previous: Option<&CommentItem>| {
                items.with(|all| held_entry_of(previous, all, &first))
            });
            view! { <CommentEntry entry=entry presence=presence motion=motion /> }.into_any()
        }
    }
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn comment_word_of(count: usize) -> String {
    if count == 1 {
        return "comment".to_string();
    }
    "comments".to_string()
}

fn pane_class_of(class: &str) -> String {
    cn(&[PANE, class])
}

/// The comments of the task and the changes made around them, in the order
/// they happened, with someone typing as they answer and the field to write
/// to the team.
#[component]
pub fn ConversationPane(
    #[prop(into)] comments: Signal<Vec<TaskComment>>,
    #[prop(into)] events: Signal<Vec<WorkEvent>>,
    #[prop(into)] typing: Signal<Option<Typing>>,
    on_post: Callback<String>,
    #[prop(into)] class: Signal<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let scroll_area = NodeRef::<Div>::new();
    let has_scrolled = StoredValue::new(false);
    let items = Memo::new(move |_| {
        let comments = comments.get();
        let events = events.get();
        let typing = typing.get();
        items_of(&comments, &events, typing.as_ref())
    });
    let item_count = Signal::derive(move || items.with(Vec::len));
    let comment_count = Signal::derive(move || comments.with(Vec::len));
    let comment_word = Signal::derive(move || comment_word_of(comment_count.get()));
    let comment_value = Signal::derive(move || comment_count.get() as f64);
    let list = use_presence_list(items, item_key_of, PresenceMode::Sync);
    Effect::new(move |_| {
        item_count.track();
        let should_reduce = should_reduce_motion.get();
        let Some(area) = scroll_area.get() else {
            return;
        };
        let scroll_height = area.scroll_height();
        if !has_scrolled.get_value() {
            has_scrolled.set_value(true);
            area.set_scroll_top(scroll_height);
            return;
        }
        let behavior = scroll_behavior_of(should_reduce);
        let options = ScrollToOptions::new();
        let top = f64::from(scroll_height);
        options.set_top(top);
        options.set_behavior(behavior);
        area.scroll_to_with_scroll_to_options(&options);
    });
    view! {
        <aside aria-label="Conversation" class=move || pane_class_of(&class.get())>
            <header class="flex items-baseline justify-between gap-3 px-4 pt-4">
                <h2 class="text-sm font-medium">"Conversation"</h2>
                <p class="text-muted-foreground text-xs">
                    <RollingCount value=comment_count />
                    " "
                    <WordRoll text=comment_word value=comment_value />
                </p>
            </header>
            <div
                node_ref=scroll_area
                class="min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 py-2"
            >
                <ul aria-live="polite">
                    <For each=move || list.rows() key=|row| row.key.clone() let:row>
                        <ItemRow first=row.item items=items presence=row.presence motion=motion />
                    </For>
                </ul>
            </div>
            <CommentComposer on_submit=on_post class="px-4 pt-2 pb-4" />
        </aside>
    }
}

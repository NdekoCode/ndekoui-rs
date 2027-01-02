use std::cmp::Ordering;

use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::motion::{
    CubicBezier, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::animated_size::AnimatedSize;

use super::comment_composer::CommentComposer;
use super::data::{NOW, TaskComment, WorkEvent, WorkEventKind};
use super::motion_parts::{ENTER, FADE_PRESENCE, RollingCount, height_presence_of};
use super::work_glyphs::{CommentText, EventGlyph, PersonAvatar};
use super::work_model::{actor_name_of, clock_of, person_of, relative_time_of};

fn pane_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_h_0()
        .flex_col()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const DOT_DELAYS: [f64; 3] = [0.0, 0.15, 0.3];

const DOT_ROUND_SECONDS: f64 = 1.2;

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

fn dot_first_style_look() -> Look {
    Look::new().opacity(0.25)
}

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

#[derive(Clone, Debug, PartialEq)]
pub struct Typing {
    pub id: String,
    pub author_id: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct CommentItem {
    comment: TaskComment,
    is_typing: bool,
}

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

fn content_key_of(entry: &CommentItem) -> String {
    if entry.is_typing {
        return "typing".to_string();
    }
    "comment".to_string()
}

fn content_view_of(entry: &CommentItem) -> Roots {
    let comment = &entry.comment;
    if entry.is_typing {
        let person = person_of(comment.author_id);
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
    }
    let name = actor_name_of(comment.author_id);
    let time = relative_time_of(comment.at);
    Roots::new()
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .min_h_7()
                        .items_center()
                        .gap_1p5()
                        .text_size(px(13.0)),
                )
                .child(
                    div()
                        .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                        .child(name),
                )
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .data("aria-hidden", true)
                        .child("·"),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex_shrink_0()
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(time),
                ),
        )
        .child(CommentText::new().body(comment.body.clone()))
}

struct EntryContent {
    key: Key,
    entry: CommentItem,
    presence: PresenceRow,
}

component!(EntryContent);

impl EntryContent {
    #[track_caller]
    pub fn new(entry: CommentItem, presence: PresenceRow) -> Self {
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

struct CommentEntry {
    key: Key,
    entry: CommentItem,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CommentEntry);

impl CommentEntry {
    #[track_caller]
    pub fn new(entry: CommentItem, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
        }
    }
}

impl RenderOnce for CommentEntry {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let person = person_of(entry.comment.author_id);
        let contents = use_swap(window, cx, &entry, content_key_of);
        let rows = contents.rows();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().gap_3().py_2())
                    .child(PersonAvatar::new(person).look(Look::new().size_7().text_size(px(10.0))))
                    .child(
                        AnimatedSize::new()
                            .look(Look::new().min_w_0().flex_1())
                            .children(
                                rows.into_iter().map(|row| {
                                    EntryContent::new(row.item, row.presence).key(row.key)
                                }),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct EventLine {
    key: Key,
    event: WorkEvent,
    presence: PresenceRow,
}

component!(EventLine);

impl EventLine {
    #[track_caller]
    pub fn new(event: WorkEvent, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            event,
            presence,
        }
    }
}

impl RenderOnce for EventLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            event, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_PRESENCE);
        let name = actor_name_of(event.actor_id);
        let clock = clock_of(event.at);
        div()
            .look(cn([
                Look::new().flex().gap_3().py_1p5().pl_0p5(),
                presence.look(),
            ]))
            .child(EventGlyph::new(event.kind).look(Look::new().size_6()))
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .pt_0p5()
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
                    )
                    .child(format!(" {}", event.text))
                    .child(div().look(Look::new().ml_1p5().tabular()).child(clock)),
            )
            .carried(presence)
    }
}

struct ItemRow {
    key: Key,
    item: Item,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ItemRow);

impl ItemRow {
    #[track_caller]
    pub fn new(item: Item, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ItemRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            motion,
            ..
        } = self;

        match item {
            Item::Event(event) => EventLine::new(event, presence).into_any_element(),
            Item::Comment(entry) => CommentEntry::new(entry, presence, motion).into_any_element(),
        }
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
    scroll_to_end_script(&mark, is_first, behavior);
}

fn comment_word_of(count: usize) -> String {
    if count == 1 {
        return "comment".to_string();
    }
    "comments".to_string()
}

pub struct ConversationPane {
    key: Key,
    comments: Vec<TaskComment>,
    events: Vec<WorkEvent>,
    typing: Option<Typing>,
    on_post: EventHandler<String>,
    look: Look,
}

component!(ConversationPane);

#[allow(dead_code)]
impl ConversationPane {
    #[track_caller]
    pub fn new(comments: Vec<TaskComment>, events: Vec<WorkEvent>) -> Self {
        Self {
            key: Key::here(),
            comments,
            events,
            typing: None,
            on_post: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn typing(mut self, typing: Typing) -> Self {
        self.typing = Some(typing);
        self
    }

    pub fn on_post(mut self, on_post: impl Fn(String) + 'static) -> Self {
        self.on_post = Callback::new(on_post);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ConversationPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            comments,
            events,
            typing,
            on_post,
            look,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = height_presence_of(reduce);
        let area_mark = use_id(window, cx);
        let is_area_mounted = use_signal(window, cx, || false);
        let has_scrolled = use_hook(window, cx, || CopyValue::new(false));
        let items = items_of(&comments, &events, typing.as_ref());
        let item_count = items.len();
        let comment_count = comments.len();
        let comment_word = comment_word_of(comment_count);
        let comment_value = comment_count as f64;
        let own_pane_look = cn([pane_look(), look]);
        let list = use_presence_list(window, cx, &items, item_key_of, PresenceMode::Sync);
        let rows = list.rows();
        let shown_mark = is_area_mounted().then(|| area_mark.clone());
        use_reactive_effect(
            window,
            cx,
            (item_count, reduce, shown_mark.clone()),
            move |(_item_count, reduce, shown_mark)| {
                let Some(mark) = shown_mark else {
                    return;
                };
                let is_first = !*has_scrolled.peek();
                has_scrolled.set(true);
                scroll_to_end(mark, is_first, reduce);
            },
        );
        div()
            .look(own_pane_look)
            .role(Role::Complementary)
            .aria_label("Conversation")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_4()
                            .pt_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Conversation"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(RollingCount::new().value(comment_count))
                            .child(" ")
                            .child(WordRoll::new().text(comment_word).value(comment_value)),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_4()
                            .py_2(),
                    )
                    .when_some(shown_mark, |parent, mark| {
                        parent.data(format!("ndekoui-conversation={}", mark), true)
                    })
                    .on_mounted(move |_| is_area_mounted.set(true))
                    .child(
                        div().look(Look::new()).role(Role::List).children(
                            rows.into_iter().map(|row| {
                                ItemRow::new(row.item, row.presence, motion).key(row.key)
                            }),
                        ),
                    ),
            )
            .child(
                CommentComposer::new()
                    .look(Look::new().px_4().pt_2().pb_4())
                    .on_submit(move |event| on_post.call(event)),
            )
    }
}

pub(super) fn scroll_to_end_script(mark: &str, is_first: bool, behavior: &str) {
    let glides = !is_first && behavior == "smooth";
    page::scroll_to_end_on(&format!("ndekoui-conversation={mark}"), glides);
}

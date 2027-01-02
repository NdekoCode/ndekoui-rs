pub mod data;
pub mod session;
pub mod thread;

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{FileIcon, PlusIcon};
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{
    LineKind, NumberedLine, PULL_REQUEST, count_of_kind, file_lines_of, is_guard_key, numbered,
};
use self::session::{
    APPLY_MS, LOOP_AFTER_MS, REPLY_MS, ReviewAction, ReviewState, Thread, has_guard_of, initial,
    reducer, resting, script, thread_of,
};
use self::thread::{ReviewThread, line_tint_of, sign_of};

fn row_look() -> Look {
    Look::new()
        .group("row")
        .flex()
        .items_start()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.5))
}

fn plus_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::Default)
        .group_hover("row", |look| look.opacity(1.0))
        .focus_visible(|look| look.opacity(1.0))
        .active(|look| look.scale(0.97))
}

const FIELD_KEY: &str = "field";

fn line_word_of(kind: LineKind) -> Option<&'static str> {
    match kind {
        LineKind::Same => None,
        LineKind::Added => Some("Added: "),
        LineKind::Removed => Some("Removed: "),
    }
}

fn text_of(text: &'static str) -> Option<&'static str> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

fn number_text_of(number: Option<u32>) -> Option<String> {
    let number = number?;
    Some(number.to_string())
}

fn is_open_thread(thread: &Thread) -> bool {
    !thread.is_resolved
}

fn open_count_of(state: &ReviewState) -> usize {
    state
        .threads
        .iter()
        .filter(|thread| is_open_thread(thread))
        .count()
}

fn conversations_of(count: usize) -> String {
    if count == 0 {
        return String::from("Every conversation is resolved");
    }
    if count == 1 {
        return String::from("1 open conversation");
    }
    format!("{count} open conversations")
}

fn plus_look_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.9).opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn fresh_look_of(is_fresh: bool) -> Look {
    if is_fresh {
        return Look::new()
            .transition(Moves::COLORS, 1000, Curve::Out)
            .starting(|look| look.bg(theme().primary.opacity(0.3)));
    }
    Look::new()
}

fn line_number_of(line: &NumberedLine) -> u32 {
    let number = line.new_number.or(line.old_number);
    number.unwrap_or_default()
}

fn is_plus_of(control: &str, key: &str) -> bool {
    control.strip_prefix("plus-") == Some(key)
}

fn field_items_of(state: &ReviewState, key: &str) -> Vec<String> {
    let is_open = state.open_line == Some(key);
    if !is_open {
        return Vec::new();
    }
    vec![state.draft.clone()]
}

fn thread_items_of(state: &ReviewState, key: &str) -> Vec<Thread> {
    let thread = thread_of(state, key);
    thread.into_iter().cloned().collect()
}

struct DiffRow {
    key: Key,
    line: NumberedLine,
    can_comment: bool,
    is_plus_pressed: bool,
    on_open: EventHandler<()>,
}

component!(DiffRow);

impl DiffRow {
    #[track_caller]
    pub fn new(line: NumberedLine) -> Self {
        Self {
            key: Key::here(),
            line,
            can_comment: false,
            is_plus_pressed: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn can_comment(mut self, can_comment: bool) -> Self {
        self.can_comment = can_comment;
        self
    }

    pub fn is_plus_pressed(mut self, is_plus_pressed: bool) -> Self {
        self.is_plus_pressed = is_plus_pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(()) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for DiffRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            line,
            can_comment,
            is_plus_pressed,
            on_open,
            ..
        } = self;

        let kind = line.line.kind;
        let is_fresh = is_guard_key(line.line.key);
        let own_row_look = cn([row_look(), line_tint_of(kind), fresh_look_of(is_fresh)]);
        let number = line_number_of(&line);
        let own_plus_look = cn([plus_look(), plus_look_of(is_plus_pressed)]);
        let old_number = number_text_of(line.old_number);
        let new_number = number_text_of(line.new_number);

        div()
            .look(own_row_look)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_6()
                            .w_7()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center(),
                    )
                    .when(can_comment, |parent| {
                        parent.child(
                            html::button()
                                .look(own_plus_look)
                                .aria_label(format!("Comment on line {number}"))
                                .on_click(move |_| on_open.call(()))
                                .child(PlusIcon::new().look(Look::new().size_3p5())),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground.opacity(0.7))
                            .hidden()
                            .w_8()
                            .flex_shrink_0()
                            .text_right()
                            .tabular()
                            .select_none()
                            .at_container(px(448.0), |look| look.block()),
                    )
                    .children(old_number),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground.opacity(0.7))
                            .w_8()
                            .flex_shrink_0()
                            .text_right()
                            .tabular()
                            .select_none(),
                    )
                    .children(new_number),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_6()
                            .flex_shrink_0()
                            .text_center()
                            .select_none(),
                    )
                    .data("aria-hidden", true)
                    .child(sign_of(kind)),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .children(line_word_of(kind)),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new().min_w_0().flex_1().pr_3().whitespace_normal(),
                    ]))
                    .children(text_of(line.line.text)),
            )
    }
}

struct CommentField {
    key: Key,
    draft: String,
    should_focus: bool,
    is_post_pressed: bool,
    on_change: EventHandler<String>,
    on_post: EventHandler<()>,
    on_cancel: EventHandler<()>,
}

component!(CommentField);

impl CommentField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            draft: String::new(),
            should_focus: false,
            is_post_pressed: false,
            on_change: Callback::new(|_| {}),
            on_post: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn should_focus(mut self, should_focus: bool) -> Self {
        self.should_focus = should_focus;
        self
    }

    pub fn is_post_pressed(mut self, is_post_pressed: bool) -> Self {
        self.is_post_pressed = is_post_pressed;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_post(mut self, on_post: impl Fn(()) + 'static) -> Self {
        self.on_post = Callback::new(on_post);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for CommentField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            draft,
            should_focus,
            is_post_pressed,
            on_change,
            on_post,
            on_cancel,
            ..
        } = self;

        let can_post = !draft.trim().is_empty();
        let post_look = pressed_solid_of(is_post_pressed);
        let focus_on_mount = move |event: FocusHandle| {
            if !should_focus {
                return;
            }
            spawn(async move {
                control::focus(&event);
            });
        };
        let handle_keys = {
            let can_post = can_post.clone();
            let on_cancel = on_cancel.clone();
            let on_post = on_post.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Escape {
                    on_cancel.call(());
                    return;
                }
                let modifiers = event.keystroke.modifiers;
                let has_modifier = modifiers.platform || modifiers.control;
                let is_enter = key == WebKey::Enter;
                let is_post_key = is_enter && has_modifier;
                let should_post = is_post_key && can_post;
                if should_post {
                    on_post.call(());
                }
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().foreground.opacity(0.12))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_2()
                    .font_family(FONT)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05))
                        .blur_radius(px(2.0))])
                    .transition(Moves::SHADOW, 150, Curve::Default)
                    .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .child(
                html::textarea()
                    .look(
                        Look::new()
                            .bg(transparent_black())
                            .px_1p5()
                            .py_1()
                            .text_base()
                            .line_height(relative(1.5))
                            .placeholder(|look| {
                                look.text_color(theme().muted_foreground.opacity(0.75))
                            })
                            .md(|look| look.text_size(px(13.0))),
                    )
                    .value(draft)
                    .rows(2)
                    .aria_label("Comment on this line")
                    .placeholder("Leave a comment for Coder")
                    .on_input(move |event| on_change.call(event.value()))
                    .on_key_down(handle_keys)
                    .on_mounted(focus_on_mount),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_end().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_cancel.call(()))
                            .child("Cancel"),
                    )
                    .child(
                        Button::new()
                            .look(post_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .disabled(!can_post)
                            .on_click(move |_| on_post.call(()))
                            .child("Post comment"),
                    ),
            )
    }
}

struct LineLayer {
    key: Key,
    presence: PresenceRow,
    children: Vec<AnyElement>,
}

component!(LineLayer);

impl LineLayer {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            children: Vec::new(),
        }
    }
}

impl ParentElement for LineLayer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LineLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, children, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .p_2()
                            .at_container(px(448.0), |look| look.pl_9()),
                    )
                    .children(children),
            )
            .carried(presence)
    }
}

struct LineItem {
    key: Key,
    line: NumberedLine,
    state: ReviewState,
    pressed: Option<&'static str>,
    should_focus: bool,
    on_act: EventHandler<ReviewAction>,
    on_post: EventHandler<()>,
    on_apply: EventHandler<&'static str>,
}

component!(LineItem);

impl LineItem {
    #[track_caller]
    pub fn new(line: NumberedLine, state: ReviewState) -> Self {
        Self {
            key: Key::here(),
            line,
            state,
            pressed: None,
            should_focus: false,
            on_act: Callback::new(|_| {}),
            on_post: Callback::new(|_| {}),
            on_apply: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn should_focus(mut self, should_focus: bool) -> Self {
        self.should_focus = should_focus;
        self
    }

    pub fn on_act(mut self, on_act: impl Fn(ReviewAction) + 'static) -> Self {
        self.on_act = Callback::new(on_act);
        self
    }

    pub fn on_post(mut self, on_post: impl Fn(()) + 'static) -> Self {
        self.on_post = Callback::new(on_post);
        self
    }

    pub fn on_apply(mut self, on_apply: impl Fn(&'static str) + 'static) -> Self {
        self.on_apply = Callback::new(on_apply);
        self
    }
}

impl RenderOnce for LineItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            line,
            state,
            pressed,
            should_focus,
            on_act,
            on_post,
            on_apply,
            ..
        } = self;

        let key = line.line.key;
        let fields = field_items_of(&state, key);
        let threads = thread_items_of(&state, key);
        let can_comment = threads.is_empty();
        let is_plus_pressed = pressed.is_some_and(|control| is_plus_of(control, key));
        let is_post_pressed = pressed == Some("post");
        let field_list = use_presence_list(
            window,
            cx,
            &fields,
            |_: &String| FIELD_KEY,
            PresenceMode::Sync,
        );
        let field_rows = field_list.rows();
        let thread_list = use_presence_list(
            window,
            cx,
            &threads,
            |thread: &Thread| thread.line_key,
            PresenceMode::Sync,
        );
        let thread_rows = thread_list.rows();

        div()
            .child(
                DiffRow::new(line)
                    .can_comment(can_comment)
                    .is_plus_pressed(is_plus_pressed)
                    .on_open({
                        let on_act = on_act.clone();
                        move |_| on_act.call(ReviewAction::Opened(key))
                    }),
            )
            .children(field_rows.into_iter().map(|row| {
                LineLayer::new(row.presence).key(row.key).child(
                    CommentField::new()
                        .draft(row.item.clone())
                        .should_focus(should_focus)
                        .is_post_pressed(is_post_pressed)
                        .on_change({
                            let on_act = on_act.clone();
                            move |text| on_act.call(ReviewAction::Typed(text))
                        })
                        .on_post({
                            let on_post = on_post.clone();
                            move |event| on_post.call(event)
                        })
                        .on_cancel({
                            let on_act = on_act.clone();
                            move |_| on_act.call(ReviewAction::Closed)
                        }),
                )
            }))
            .children(thread_rows.into_iter().map(|row| {
                LineLayer::new(row.presence).key(row.key).child(
                    ReviewThread::new(row.item)
                        .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                        .on_apply({
                            let on_apply = on_apply.clone();
                            move |event| on_apply.call(event)
                        })
                        .on_resolve({
                            let on_act = on_act.clone();
                            move |line_key| on_act.call(ReviewAction::Resolved(line_key))
                        })
                        .on_toggle_fold({
                            let on_act = on_act.clone();
                            move |line_key| on_act.call(ReviewAction::Folded(line_key))
                        }),
                )
            }))
    }
}

pub struct AgentReview02 {
    key: Key,
}

component!(AgentReview02);
ndekoui_gpui::default_new!(AgentReview02);

#[allow(dead_code)]
impl AgentReview02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentReview02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let has_guard = has_guard_of(&state);
        let file_lines = file_lines_of(has_guard);
        let lines = numbered(&file_lines);
        let additions = count_of_kind(&file_lines, LineKind::Added) as f64;
        let deletions = count_of_kind(&file_lines, LineKind::Removed) as f64;
        let open_count = open_count_of(&state);
        let conversations = conversations_of(open_count);
        let message = spoken_unless(is_autoplaying, &conversations).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let should_focus = !is_autoplaying;
        let open_line = state.open_line;
        let post = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                session.act(ReviewAction::Posted);
                let Some(line_key) = open_line else {
                    return;
                };
                let reply = {
                    let session = session.clone();
                    move || session.act(ReviewAction::Replied(line_key))
                };
                timeouts.schedule(reply, REPLY_MS);
            }
        };
        let apply = {
            let session = session.clone();
            move |line_key: &'static str| {
                session.act(ReviewAction::Applying(line_key));
                let finish = {
                    let session = session.clone();
                    move || session.act(ReviewAction::Applied(line_key))
                };
                timeouts.schedule(finish, APPLY_MS);
            }
        };
        let section_label = format!("Changes in {}", PULL_REQUEST.file);

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full()
                        .p_3()
                        .at_container(px(768.0), |look| look.p_8()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(48.0))
                                .flex_col()
                                .gap_4(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_3()
                                        .gap_y_2(),
                                )
                                .child(
                                    BrandTile::new()
                                        .brand(BrandSlug::GitHub)
                                        .size(BrandTileSize::Lg)
                                        .title("GitHub"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_40()
                                                .flex_1()
                                                .flex_col()
                                                .line_height(relative(1.25)),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(PULL_REQUEST.title),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(conversations),
                                        ),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(can_replay)
                                        .on_replay({
                                            let session = session.clone();
                                            move |_| session.restart()
                                        })
                                        .label("Replay the review"),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().card)
                                        .ring(theme().hairline, theme().border)
                                        .overflow_hidden()
                                        .rounded(theme().radius_xl)
                                        .shadow_css(&[BoxShadow::new(
                                            px(0.0),
                                            px(1.0),
                                            black().opacity(0.04),
                                        )
                                        .blur_radius(px(2.0))])
                                        .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                                )
                                .role(Role::Region)
                                .aria_label(section_label)
                                .child(
                                    div()
                                        .look(
                                            Look::new().flex().h_10().items_center().gap_2().px_3(),
                                        )
                                        .child(
                                            FileIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .size_4()
                                                    .flex_shrink_0(),
                                            ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .truncate()
                                                        .font_family(MONO)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(PULL_REQUEST.file),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(
                                                    MotionNumber::new()
                                                        .look(
                                                            Look::new().text_color(
                                                                theme().success_foreground,
                                                            ),
                                                        )
                                                        .value(additions)
                                                        .prefix("+"),
                                                )
                                                .child(
                                                    MotionNumber::new()
                                                        .look(
                                                            Look::new().text_color(
                                                                theme().destructive_ink,
                                                            ),
                                                        )
                                                        .value(deletions)
                                                        .prefix("-"),
                                                ),
                                        ),
                                )
                                .child(div().look(Look::new().pb_2()).role(Role::List).children(
                                    lines.into_iter().map(|line| {
                                        LineItem::new(line, state.clone())
                                            .key(line.line.key)
                                            .when_some(pressed, |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .should_focus(should_focus)
                                            .on_act({
                                                let session = session.clone();
                                                move |action| session.act(action)
                                            })
                                            .on_post(post)
                                            .on_apply(apply)
                                    }),
                                )),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}

use gpui::Role;
use ndekoui_gpui::css::css;
use ndekoui_gpui::icons::{MessageSquareTextIcon, MousePointerIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::avatar::Avatar;

use super::parts::delay::delay_while;
use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowTask {
    pub title: &'static str,
    pub owner: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowSubtask {
    pub id: &'static str,
    pub title: &'static str,
    pub role: &'static str,
    pub assignee: &'static str,
    pub note_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowCursor {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardState {
    Home,
    Held,
    Carried,
    Landed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CursorState {
    Waiting,
    Near,
    Moved,
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Beat {
    is_branched: bool,
    has_cards: bool,
    card: CardState,
    cursor: CursorState,
}

#[derive(Clone, Debug, PartialEq)]
struct Pose {
    translate: String,
    rotate: String,
    scale: &'static str,
    duration: &'static str,
}

const TASK_PX: usize = 56;

const ROWS_TOP_PX: usize = 68;

const ROW_PX: usize = 48;

const ROW_PITCH_PX: usize = 56;

const CARD_STAGGER_MS: u64 = 110;

const BRANCH_AFTER_MS: u64 = 200;

const BRANCH_STAGGER_MS: u64 = 100;

const TILTS_DEG: [f64; 4] = [-1.2, 0.9, -0.7, 1.1];

const REST: Beat = Beat {
    is_branched: true,
    has_cards: true,
    card: CardState::Landed,
    cursor: CursorState::Moved,
};

const GONE: Beat = Beat {
    is_branched: false,
    has_cards: false,
    card: CardState::Landed,
    cursor: CursorState::Gone,
};

const EMPTY: Beat = Beat {
    card: CardState::Home,
    cursor: CursorState::Waiting,
    ..GONE
};

const BRANCHED: Beat = Beat {
    is_branched: true,
    ..EMPTY
};

const SETTLED: Beat = Beat {
    has_cards: true,
    ..BRANCHED
};

const NEAR: Beat = Beat {
    cursor: CursorState::Near,
    ..SETTLED
};

const HELD: Beat = Beat {
    card: CardState::Held,
    ..NEAR
};

const CARRIED: Beat = Beat {
    cursor: CursorState::Moved,
    card: CardState::Carried,
    ..SETTLED
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .left_5()
        .h_12()
        .w_calc(0.5, px(-26.0))
        .rounded(theme().radius_lg)
        .opacity(0.0)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::InOutStrong)
        .when_data("shown=true", |look| look.opacity(1.0))
}

fn line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .absolute()
        .left_2()
}

fn drawn_down_look() -> Look {
    Look::new()
        .w_px()
        .origin(0.5, 0.0)
        .scale_y(0.0)
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .when_data("drawn=true", |look| look.scale_y(1.0))
}

fn drawn_across_look() -> Look {
    Look::new()
        .h_px()
        .w_3()
        .origin(0.0, 0.5)
        .scale_x(0.0)
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .when_data("drawn=true", |look| look.scale_x(1.0))
}

fn slot_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.25))
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1()
        .flex()
        .h_12()
        .w_calc(0.5, px(-26.0))
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .border_dashed()
        .text_size(px(11.0))
        .transition(Moves::COLORS | Moves::OPACITY, 200, Curve::Default)
        .when_data("aimed=true", |look| {
            look.border_color(theme().primary.opacity(0.6))
                .bg(theme().primary.opacity(0.06))
        })
        .when_data("filled=true", |look| look.opacity(0.0))
}

fn lift_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .rounded_inherit()
        .opacity(0.0)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.06))
                .blur_radius(px(8.0))
                .spread_radius(px(-2.0)),
            BoxShadow::new(px(0.0), px(12.0), black().opacity(0.12))
                .blur_radius(px(32.0))
                .spread_radius(px(-4.0)),
        ])
        .transition(Moves::OPACITY, 200, Curve::Default)
        .when_data("lifted=true", |look| look.opacity(1.0))
}

fn cursor_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .left_5()
        .z(10)
        .h_12()
        .w_calc(0.5, px(-26.0))
        .opacity(0.0)
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::InOutStrong)
        .when_data("seen=true", |look| look.opacity(1.0))
}

fn task_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .top_0()
        .left_0()
        .flex()
        .h(rems(3.5))
        .w(relative(0.66))
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .px_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn beats() -> Vec<SceneFrame<Beat>> {
    vec![
        SceneFrame {
            state: REST,
            hold_ms: 2800,
        },
        SceneFrame {
            state: GONE,
            hold_ms: 420,
        },
        SceneFrame {
            state: EMPTY,
            hold_ms: 260,
        },
        SceneFrame {
            state: BRANCHED,
            hold_ms: 520,
        },
        SceneFrame {
            state: SETTLED,
            hold_ms: 900,
        },
        SceneFrame {
            state: NEAR,
            hold_ms: 820,
        },
        SceneFrame {
            state: HELD,
            hold_ms: 300,
        },
        SceneFrame {
            state: CARRIED,
            hold_ms: 980,
        },
    ]
}

fn row_top_of(index: usize) -> usize {
    let rows_down = index * ROW_PITCH_PX;
    ROWS_TOP_PX + rows_down
}

fn row_middle_of(index: usize) -> usize {
    let half_row = ROW_PX / 2;
    row_top_of(index) + half_row
}

fn branch_delay_of(index: usize) -> u64 {
    let stagger = index as u64 * BRANCH_STAGGER_MS;
    BRANCH_AFTER_MS + stagger
}

fn tilt_of(index: usize) -> f64 {
    let slot = index % TILTS_DEG.len();
    TILTS_DEG[slot]
}

fn hidden_home(duration: &'static str) -> Pose {
    Pose {
        translate: "0px -6px".to_string(),
        rotate: "0deg".to_string(),
        scale: "1",
        duration,
    }
}

fn settled_pose_of(is_shown: bool, tilt: f64) -> Pose {
    if is_shown {
        return Pose {
            translate: "0px 0px".to_string(),
            rotate: format!("{tilt}deg"),
            scale: "1",
            duration: "320ms",
        };
    }
    hidden_home("200ms")
}

fn moved_pose_of(card: CardState, is_shown: bool, tilt: f64, carry: &str) -> Pose {
    match card {
        CardState::Held => Pose {
            translate: "0px -2px".to_string(),
            rotate: "1.5deg".to_string(),
            scale: "1.03",
            duration: "240ms",
        },
        CardState::Carried => Pose {
            translate: carry.to_string(),
            rotate: "1.5deg".to_string(),
            scale: "1.03",
            duration: "900ms",
        },
        CardState::Landed => Pose {
            translate: carry.to_string(),
            rotate: "-0.6deg".to_string(),
            scale: "1",
            duration: "280ms",
        },
        CardState::Home => home_pose_of(is_shown, tilt),
    }
}

fn home_pose_of(is_shown: bool, tilt: f64) -> Pose {
    if is_shown {
        return settled_pose_of(true, tilt);
    }
    hidden_home("0ms")
}

fn pose_style_of(pose: &Pose) -> Look {
    let Pose {
        translate,
        rotate,
        scale,
        duration,
    } = pose;
    css(&format!(
        "translate:{translate};rotate:{rotate};scale:{scale};transition-duration:{duration}"
    ))
}

fn cursor_pose_of(cursor: CursorState, carry: &str) -> Look {
    match cursor {
        CursorState::Near => Look::new()
            .translate(px(0.0), px(0.0))
            .transition_duration(700),
        CursorState::Moved => cn([
            css(&format!("translate:{carry}")),
            Look::new().transition_duration(900),
        ]),
        CursorState::Gone => cn([
            css(&format!("translate:{carry}")),
            Look::new().transition_duration(260),
        ]),
        CursorState::Waiting => Look::new()
            .translate(px(34.0), px(40.0))
            .transition_duration(0),
    }
}

fn is_cursor_seen(cursor: CursorState) -> bool {
    let is_near = cursor == CursorState::Near;
    let has_moved = cursor == CursorState::Moved;
    is_near || has_moved
}

fn is_lifted(card: CardState) -> bool {
    let is_held = card == CardState::Held;
    let is_carried = card == CardState::Carried;
    is_held || is_carried
}

fn is_still_in_list(card: CardState) -> bool {
    let is_home = card == CardState::Home;
    let is_held = card == CardState::Held;
    is_home || is_held
}

fn carry_of(last_index: usize, slot_index: usize) -> String {
    let rows_up = last_index - slot_index;
    let up = rows_up * ROW_PITCH_PX;
    format!("calc(50cqw + 2px) -{up}px")
}

fn subtask_count_of(count: usize) -> String {
    if count == 1 {
        return "1 subtask".to_string();
    }
    format!("{count} subtasks")
}

fn label_of(task: &FlowTask, subtasks: &[FlowSubtask], cursor: &FlowCursor) -> String {
    let titles: Vec<&str> = subtasks.iter().map(|subtask| subtask.title).collect();
    let Some(moved) = titles.last() else {
        return task.title.to_string();
    };
    let list = titles.join(", ");
    let title = task.title;
    let name = cursor.name;
    format!("{title} branches into {list}. {name} moves {moved} to the next slot")
}

struct SubtaskFace {
    key: Key,
    subtask: FlowSubtask,
}

component!(SubtaskFace);

impl SubtaskFace {
    #[track_caller]
    pub fn new(subtask: FlowSubtask) -> Self {
        Self {
            key: Key::here(),
            subtask,
        }
    }
}

impl RenderOnce for SubtaskFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { subtask, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .flex_col()
                    .justify_center()
                    .gap_1()
                    .px_2p5(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(subtask.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_size(px(11.0))
                            .line_height(rems(1.0)),
                    )
                    .child(
                        Avatar::new()
                            .look(Look::new().size_4())
                            .seed(subtask.assignee),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(subtask.role),
                    )
                    .child(MessageSquareTextIcon::new().look(Look::new().size_3().flex_shrink_0()))
                    .child(
                        div()
                            .look(Look::new().tabular())
                            .child(subtask.note_count.to_string()),
                    ),
            )
    }
}

struct NamedCursor {
    key: Key,
    cursor: FlowCursor,
    state: CursorState,
    carry: String,
    top: usize,
}

component!(NamedCursor);

impl NamedCursor {
    #[track_caller]
    pub fn new(cursor: FlowCursor, state: CursorState) -> Self {
        Self {
            key: Key::here(),
            cursor,
            state,
            carry: String::new(),
            top: 0,
        }
    }

    pub fn carry(mut self, carry: impl Into<String>) -> Self {
        self.carry = carry.into();
        self
    }

    pub fn top(mut self, top: usize) -> Self {
        self.top = top;
        self
    }
}

impl RenderOnce for NamedCursor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cursor,
            state,
            carry,
            top,
            ..
        } = self;

        let color = series_color_of(cursor.series);
        let seen = is_cursor_seen(state);
        let pose = cursor_pose_of(state, &carry);
        div()
            .look(cn([
                cn([Look::new().top(px(top as f32)), pose]),
                cursor_look(),
            ]))
            .data("seen=true", seen)
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .top(relative(0.55))
                            .left(relative(0.38))
                            .flex()
                            .items_start(),
                    )
                    .child(
                        MousePointerIcon::new().look(cn([
                            Look::new()
                                .size_4()
                                .using(|look, vars| look.fill(vars.current())),
                            Look::new().text_color(color),
                        ])),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().var("gem", color),
                                Look::new()
                                    .using(|look, vars| {
                                        look.gem_plate(vars.color_or("gem", vars.current()))
                                    })
                                    .mt_3()
                                    .rounded_full()
                                    .px_2()
                                    .py_0p5()
                                    .text_size(px(11.0))
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .whitespace_nowrap(),
                            ]))
                            .child(cursor.name),
                    ),
            )
    }
}

fn card_style_of(beat: Beat, index: usize, is_last: bool, carry: &str) -> Look {
    let tilt = tilt_of(index);
    let delay_ms = index as u64 * CARD_STAGGER_MS;
    let top = row_top_of(index);
    if is_last {
        let pose = moved_pose_of(beat.card, beat.has_cards, tilt, carry);
        let pose = pose_style_of(&pose);
        let is_home = beat.card == CardState::Home;
        let is_entering = beat.has_cards && is_home;
        let delay = delay_while(is_entering, delay_ms);
        return cn([Look::new().top(px(top as f32)), pose, delay]);
    }
    let pose = settled_pose_of(beat.has_cards, tilt);
    let pose = pose_style_of(&pose);
    let delay = delay_while(beat.has_cards, delay_ms);
    cn([Look::new().top(px(top as f32)), pose, delay])
}

fn branch_style_of(beat: Beat, index: usize, last_index: usize) -> (bool, Look) {
    let is_last = index == last_index;
    let leads_to_card = !is_last || is_still_in_list(beat.card);
    let is_drawn = beat.is_branched && leads_to_card;
    let top = row_middle_of(index);
    let delay = delay_while(is_drawn, branch_delay_of(index));
    let style = cn([Look::new().top(px(top as f32)), delay]);
    (is_drawn, style)
}

struct TaskFlow {
    key: Key,
    task: FlowTask,
    subtasks: &'static [FlowSubtask],
    cursor: FlowCursor,
    look: Option<Look>,
}

component!(TaskFlow);

impl TaskFlow {
    #[track_caller]
    pub fn new(task: FlowTask, subtasks: &'static [FlowSubtask], cursor: FlowCursor) -> Self {
        Self {
            key: Key::here(),
            task,
            subtasks,
            cursor,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TaskFlow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task,
            subtasks,
            cursor,
            look,
            ..
        } = self;

        let play = use_scene_play(window, cx);
        let frames = use_hook(window, cx, beats);
        let beat = use_scene_frames(window, cx, &frames, play.is_playing, play.is_still);
        let count = subtasks.len();
        let last_index = count.saturating_sub(1);
        let slot_index = count.saturating_sub(2);
        let carry = carry_of(last_index, slot_index);
        let stage_height = row_top_of(last_index) + ROW_PX;
        let trunk_height = row_middle_of(slot_index) - TASK_PX;
        let slot_middle = row_middle_of(slot_index);
        let last_trunk_height = row_middle_of(last_index) - slot_middle;
        let slot_top = row_top_of(slot_index);
        let cursor_top = row_top_of(last_index);
        let is_last_in_list = is_still_in_list(beat.card);
        let is_last_drawn = beat.is_branched && is_last_in_list;
        let has_landed = beat.card == CardState::Landed;
        let is_slot_filled = beat.has_cards && has_landed;
        let is_slot_aimed = beat.card == CardState::Carried;
        let is_lifted_now = is_lifted(beat.card);
        let subtask_count = subtask_count_of(count);
        let branches: Vec<(&str, bool, Look)> = subtasks
            .iter()
            .enumerate()
            .map(|(index, subtask)| {
                let (is_drawn, style) = branch_style_of(beat, index, last_index);
                (subtask.id, is_drawn, style)
            })
            .collect();
        let caller_look = look.unwrap_or_default();
        let root_look = cn([
            Look::new()
                .container()
                .relative()
                .w_full()
                .max_w(rems(26.0)),
            caller_look,
        ]);
        div()
            .look(cn([Look::new().h(px(stage_height as f32)), root_look]))
            .role(Role::Image)
            .aria_label(label_of(&task, subtasks, &cursor))
            .child(
                div()
                    .look(task_look())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(task.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(11.0))
                                            .line_height(rems(1.0)),
                                    )
                                    .child(subtask_count),
                            ),
                    )
                    .child(Avatar::new().look(Look::new().size_6()).seed(task.owner)),
            )
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .top(px(TASK_PX as f32))
                            .h(px(trunk_height as f32)),
                        cn([line_look(), drawn_down_look()]),
                    ]))
                    .data("drawn=true", beat.is_branched),
            )
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .top(px(slot_middle as f32))
                            .h(px(last_trunk_height as f32)),
                        cn([
                            line_look(),
                            drawn_down_look(),
                            Look::new().when_data("drawn=true", |look| look.transition_delay(150)),
                        ]),
                    ]))
                    .data("drawn=true", is_last_drawn),
            )
            .children(branches.into_iter().map(|(id, is_drawn, style)| {
                div()
                    .id(id.to_string())
                    .look(cn([style, cn([line_look(), drawn_across_look()])]))
                    .data("drawn=true", is_drawn)
            }))
            .child(
                div()
                    .look(cn([Look::new().top(px(slot_top as f32)), slot_look()]))
                    .data("aimed=true", is_slot_aimed)
                    .data("filled", is_slot_filled)
                    .data("filled=true", is_slot_filled)
                    .child("Next up"),
            )
            .children(subtasks.iter().enumerate().map(|(index, subtask)| {
                if index == last_index {
                    return div()
                        .id(subtask.id)
                        .look(cn([
                            card_style_of(beat, index, true, &carry),
                            cn([card_look(), Look::new().z(5)]),
                        ]))
                        .data("shown", beat.has_cards)
                        .data("shown=false", !beat.has_cards)
                        .data("shown=true", beat.has_cards)
                        .child(
                            div()
                                .look(lift_look())
                                .data("lifted", is_lifted_now)
                                .data("lifted=true", is_lifted_now),
                        )
                        .child(SubtaskFace::new(*subtask))
                        .into_any_element();
                }
                div()
                    .id(subtask.id)
                    .look(cn([card_style_of(beat, index, false, &carry), card_look()]))
                    .data("shown", beat.has_cards)
                    .data("shown=false", !beat.has_cards)
                    .data("shown=true", beat.has_cards)
                    .child(SubtaskFace::new(*subtask))
                    .into_any_element()
            }))
            .child(
                NamedCursor::new(cursor, beat.cursor)
                    .carry(carry.clone())
                    .top(cursor_top),
            )
            .child(play.probe())
    }
}

const TASK: FlowTask = FlowTask {
    title: "Launch pricing page",
    owner: "Ines Moreau",
};

const SUBTASKS: [FlowSubtask; 3] = [
    FlowSubtask {
        id: "plans",
        title: "Plan table",
        role: "Design",
        assignee: "Maya Okafor",
        note_count: 2,
    },
    FlowSubtask {
        id: "faq",
        title: "Write the FAQ",
        role: "Copy",
        assignee: "Jonas Weber",
        note_count: 1,
    },
    FlowSubtask {
        id: "checkout",
        title: "Wire checkout",
        role: "Build",
        assignee: "Priya Nair",
        note_count: 3,
    },
];

const CURSOR: FlowCursor = FlowCursor {
    name: "Ines",
    series: SeriesSlot::Five,
};

pub struct Illustration06 {
    key: Key,
}

component!(Illustration06);
ndekoui_gpui::default_new!(Illustration06);

#[allow(dead_code)]
impl Illustration06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TaskFlow::new(TASK, &SUBTASKS, CURSOR)
    }
}

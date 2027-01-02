pub mod canvas;
pub mod data;
pub mod graph;
pub mod inspector;
pub mod layout;
pub mod session;
pub mod side_panel;
pub mod step_card;
pub mod step_tile;
pub mod use_pan_zoom;
pub mod use_width_band;
pub mod wires;
pub mod zoom_control;

use gpui::{ClickEvent, Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, TriangleAlertIcon, UndoIcon, XIcon};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::canvas::Canvas;
use self::data::{Step, WORKFLOW_NAME, shown_name_of};
use self::graph::{problems_of, problems_of_step, step_of};
use self::inspector::Inspector;
use self::layout::{Orientation, layout_of};
use self::session::{BuilderAction, PUBLISH_MS, PublishState, graph_of, session};
use self::side_panel::{BottomSheet, DEFAULT_WIDTH, ResizeHandle, SHEET_SHARE, is_own_escape};
use self::use_width_band::{WidthBand, use_width_band};

const CANVAS_HINT: &str = "Tab moves through the steps. The arrow keys follow the connections. Enter opens a step in the inspector. Alt with an arrow key moves the step along the grid. Delete removes it, and Undo brings it back. The menu of a step connects it without dragging.";

const INSPECTOR_LABEL: &str = "Step inspector";

fn aside_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .using(|look, vars| look.w(vars.px("inspector")))
        .max_w(relative(0.46))
        .flex_shrink_0()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn undo_bar_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .h_9()
        .max_w_full()
        .items_center()
        .gap_1()
        .rounded_full()
        .pl_3p5()
        .pr_1()
        .text_size(px(13.0))
}

/// The field to correct, or the step it belongs to.
const PROBLEM_FIELD: &str = "[aria-invalid=\"true\"], [data-inspector-heading]";

const PROBLEMS: &str = "problems";

const READY: &str = "ready";

const LIVE: &str = "live";

fn publish_labels() -> MorphLabels {
    MorphLabels::new("Publish", "Publishing", "Published")
}

fn morph_of(publish: PublishState) -> MorphState {
    match publish {
        PublishState::Draft => MorphState::Idle,
        PublishState::Publishing => MorphState::Busy,
        PublishState::Live => MorphState::Done,
    }
}

fn orientation_of(band: Option<WidthBand>) -> Orientation {
    let is_wide = band == Some(WidthBand::Wide);
    let is_unknown = band.is_none();
    if is_wide || is_unknown {
        return Orientation::Across;
    }
    Orientation::Down
}

fn steps_word_of(count: usize) -> String {
    if count == 1 {
        return "1 step".to_string();
    }
    format!("{count} steps")
}

fn wires_word_of(count: usize) -> String {
    if count == 1 {
        return "1 connection".to_string();
    }
    format!("{count} connections")
}

fn problem_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "problem";
    }
    "problems"
}

fn status_of(problem_count: usize, is_live: bool) -> &'static str {
    if problem_count > 0 {
        return PROBLEMS;
    }
    if is_live {
        return LIVE;
    }
    READY
}

fn stage_word_of(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Draft"
}

fn stage_variant_of(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn covered_of(is_sheet_open: bool) -> f64 {
    if is_sheet_open {
        return SHEET_SHARE;
    }
    0.0
}

fn shown_step_of(step: Option<&Step>, is_open: bool) -> Option<Step> {
    if is_open {
        return step.cloned();
    }
    None
}

fn step_button_of(id: &str) -> String {
    format!("[data-step-button=\"{id}\"]")
}

struct ProblemStatus {
    key: Key,
    count: usize,
    is_live: bool,
}

component!(ProblemStatus);

impl ProblemStatus {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
            is_live: false,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }
}

impl RenderOnce for ProblemStatus {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { count, is_live, .. } = self;

        let status = status_of(count, is_live);
        let word = problem_word_of(count);
        let has_problems = status == PROBLEMS;
        let is_ready = status == READY;
        div()
            .look(
                Look::new()
                    .flex()
                    .h_8()
                    .items_center()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(Swap::new().swap_key(status).content(move || {
                Roots::new()
                    .when(has_problems, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().warning_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .tabular(),
                                )
                                .child(TriangleAlertIcon::new().look(Look::new().size_3p5()))
                                .child(MotionNumber::new().value(count as f64))
                                .child(word),
                        )
                    })
                    .when(is_ready, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().success_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1p5(),
                                )
                                .child(CircleCheckIcon::new().look(Look::new().size_3p5()))
                                .child("Ready to publish"),
                        )
                    })
            }))
    }
}

struct UndoLine {
    key: Key,
    step: Option<Step>,
    on_undo: EventHandler<()>,
    on_dismiss: EventHandler<()>,
}

component!(UndoLine);

impl UndoLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step: None,
            on_undo: Callback::new(|_| {}),
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn step(mut self, step: Step) -> Self {
        self.step = Some(step);
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(()) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderOnce for UndoLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            on_undo,
            on_dismiss,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let is_shown = step.is_some();
        let presence = use_presence(window, cx, is_shown, motion);
        let kept = use_hook(window, cx, || CopyValue::new(step.clone()));
        if is_shown {
            kept.set(step.clone());
        }
        let Some(shown) = kept.cloned() else {
            return Empty.into_any_element();
        };
        let name = shown_name_of(&shown);
        if presence.is_mounted() {
            div()
                .look(cn([
                    presence.look(),
                    Look::new()
                        .pointer_events_none()
                        .absolute()
                        .left_3()
                        .right_3()
                        .top_3()
                        .flex()
                        .justify_center(),
                ]))
                .child(
                    html::tag()
                        .look(undo_bar_look())
                        .on_pointer_down(|_| stop_propagation())
                        .child(
                            div()
                                .look(Look::new().min_w_0().truncate())
                                .child(format!("{name} removed")),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().text_color(theme().primary_ink).rounded_full())
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .data("undo", true)
                                .on_click(move |_| on_undo.call(()))
                                .child(UndoIcon::new())
                                .child("Undo"),
                        )
                        .child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .rounded_full(),
                                )
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label("Dismiss")
                                .on_click(move |_| on_dismiss.call(()))
                                .child(XIcon::new()),
                        ),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

struct EmptyCanvas {
    key: Key,
    on_restore: EventHandler<()>,
}

component!(EmptyCanvas);

impl EmptyCanvas {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_restore: Callback::new(|_| {}),
        }
    }

    pub fn on_restore(mut self, on_restore: impl Fn(()) + 'static) -> Self {
        self.on_restore = Callback::new(on_restore);
        self
    }
}

impl RenderOnce for EmptyCanvas {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_restore, .. } = self;

        div()
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .p_6()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child("No step is left on the canvas"),
            )
            .child(
                html::tag().on_pointer_down(|_| stop_propagation()).child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_restore.call(()))
                        .child("Restore the sample workflow"),
                ),
            )
    }
}

pub struct Workflows01 {
    key: Key,
}

component!(Workflows01);
ndekoui_gpui::default_new!(Workflows01);

#[allow(dead_code)]
impl Workflows01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Workflows01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
        let (row, band) = use_width_band(window, cx);
        let heading_id = use_id(window, cx);
        let hint_id = use_id(window, cx);
        let inspector_id = use_id(window, cx);
        let inspector_width = use_signal(window, cx, || DEFAULT_WIDTH);
        let round = use_signal(window, cx, || 0_u32);
        let state = session.state();
        let current_band = band();
        let orientation = orientation_of(current_band);
        let is_laid_out = current_band.is_some();
        let layout = layout_of(&state.steps, &state.wires, orientation);
        let graph = graph_of(&state);
        let problems = problems_of(&graph);
        let problem_count = problems.len();
        let selected = step_of(&state.steps, state.selected_id);
        let shown_step = shown_step_of(selected, state.is_inspector_open);
        let is_sheet = current_band == Some(WidthBand::Phone);
        let is_compact = current_band == Some(WidthBand::Compact);
        let is_wide = current_band == Some(WidthBand::Wide);
        let is_panel = is_compact || is_wide;
        let has_shown_step = shown_step.is_some();
        let is_sheet_open = is_sheet && has_shown_step;
        let is_live = state.publish == PublishState::Live;
        let is_empty = state.steps.is_empty();
        let stage_word = stage_word_of(is_live);
        let is_autoplaying = session.is_autoplaying();
        let can_replay = session.is_finished() && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.notice).to_string();
        let steps_word = steps_word_of(state.steps.len());
        let wires_word = wires_word_of(state.wires.len());
        let width = inspector_width();
        let row_style = Look::new().var("inspector", px(width as f32));
        let pressed = session.pressed();
        let is_publish_pressed = pressed == Some("publish");
        let publish_look = pressed_solid_of(is_publish_pressed);
        let canvas_label = format!("Canvas of {WORKFLOW_NAME}");
        let removed = state.removed.as_ref();
        let removed_step = removed.map(|entry| entry.step.clone());

        let act = use_callback(window, cx, {
            let session = session.clone();
            move |action: BuilderAction| session.act(action)
        });
        let open = use_callback(window, cx, {
            let session = session.clone();
            move |(id, is_from_keyboard): (&'static str, bool)| {
                session.act(BuilderAction::Opened { id });
                if is_from_keyboard {
                    page::focus_on("[data-inspector-heading]");
                }
            }
        });
        let close = use_callback(window, cx, {
            let session = session.clone();
            move |_: ()| {
                let selected_id = session.state().selected_id;
                session.act(BuilderAction::Closed);
                let Some(id) = selected_id else {
                    return;
                };
                let selector = step_button_of(id);
                page::focus_on(&selector);
            }
        });
        let remove = use_callback(window, cx, {
            let session = session.clone();
            move |id: &'static str| {
                session.act(BuilderAction::Removed { id });
                page::focus_on("[data-undo]");
            }
        });
        let undo = use_callback(window, cx, {
            let session = session.clone();
            move |_: ()| {
                let lost = session.state().removed;
                session.act(BuilderAction::Undone);
                let Some(lost) = lost else {
                    return;
                };
                let selector = step_button_of(lost.step.id);
                page::focus_on(&selector);
            }
        });
        let dismiss_undo = use_callback(window, cx, {
            let session = session.clone();
            move |_: ()| {
                session.act(BuilderAction::UndoDismissed);
                page::focus_on("[data-canvas-frame]");
            }
        });
        let publish = {
            let session = session.clone();
            move |_: ClickEvent| {
                let current = session.state();
                let current_graph = graph_of(&current);
                let current_problems = problems_of(&current_graph);
                session.act(BuilderAction::PublishStarted);
                if !current_problems.is_empty() {
                    page::focus_on(PROBLEM_FIELD);
                    return;
                }
                if current.publish != PublishState::Draft {
                    return;
                }
                let done = {
                    let session = session.clone();
                    move || session.act(BuilderAction::PublishDone)
                };
                timeouts.schedule(done, PUBLISH_MS);
            }
        };
        let close_on_escape = {
            let close = close.clone();
            move |event: KeyDownEvent| {
                if is_own_escape(&event) {
                    close.call(());
                }
            }
        };
        let inspector_for = |step: Step| {
            let step_problems = problems_of_step(&problems, step.id);
            Inspector::new(step, graph.clone(), step_problems)
                .heading_id(heading_id.clone())
                .on_action({
                    let act = act.clone();
                    move |event| act.call(event)
                })
                .on_remove({
                    let remove = remove.clone();
                    move |event| remove.call(event)
                })
                .on_close({
                    let close = close.clone();
                    move |event| close.call(event)
                })
                .into_any_element()
        };

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .flex()
                        .h(vh(100.0))
                        .min_h(rems(38.0))
                        .w_full()
                        .flex_col()
                        .overflow_hidden(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .min_h_0()
                                .w_full()
                                .max_w(rems(80.0))
                                .flex_1()
                                .flex_col()
                                .gap_3()
                                .p_3()
                                .at_container(px(768.0), |look| look.gap_4().p_4()),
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
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_col()
                                                .gap_0p5(),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().items_center().gap_2())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .truncate()
                                                                .text_lg()
                                                                .line_height(rems(1.75))
                                                                .font_weight(FontWeight::SEMIBOLD),
                                                        )
                                                        .child(WORKFLOW_NAME),
                                                )
                                                .child(
                                                    Badge::new()
                                                        .variant(stage_variant_of(is_live))
                                                        .child(
                                                            Swap::new()
                                                                .swap_key(stage_word)
                                                                .content(move || stage_word),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(format!("{steps_word} · {wires_word}")),
                                        ),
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
                                            ReplayButton::new()
                                                .is_shown(can_replay)
                                                .on_replay({
                                                    let round = round.clone();
                                                    let session = session.clone();
                                                    move |_| {
                                                        session.restart();
                                                        let next = round() + 1;
                                                        round.set(next);
                                                    }
                                                })
                                                .label("Replay the demo"),
                                        )
                                        .child(
                                            ProblemStatus::new()
                                                .count(problem_count)
                                                .is_live(is_live),
                                        )
                                        .child(
                                            MorphButton::new()
                                                .look(publish_look)
                                                .r#type("button")
                                                .state(morph_of(state.publish))
                                                .labels(publish_labels())
                                                .on_click(publish),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(cn([row_style, Look::new().flex().min_h_0().flex_1()]))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .group("canvas")
                                                .bg(theme().foreground.opacity(0.03))
                                                .relative()
                                                .min_w_0()
                                                .flex_1()
                                                .overflow_hidden()
                                                .rounded(theme().radius_xl),
                                        )
                                        .children([round()].into_iter().flat_map(|current_round| {
                                            Canvas::new(
                                                graph.clone(),
                                                problems.clone(),
                                                layout.clone(),
                                                orientation,
                                            )
                                            .key(current_round.to_string())
                                            .is_laid_out(is_laid_out)
                                            .label(canvas_label.clone())
                                            .subject("the workflow")
                                            .hint_id(hint_id.clone())
                                            .when_some(state.selected_id, |parent, selected_id| {
                                                parent.selected_id(selected_id)
                                            })
                                            .is_inspector_open(state.is_inspector_open)
                                            .covered(covered_of(is_sheet_open))
                                            .when_some(state.wiring, |parent, wiring| {
                                                parent.wiring(wiring)
                                            })
                                            .is_demonstrating(is_autoplaying)
                                            .when_some(pressed, |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_action({
                                                let act = act.clone();
                                                move |event| act.call(event)
                                            })
                                            .on_open({
                                                let open = open.clone();
                                                move |event| open.call(event)
                                            })
                                            .on_remove({
                                                let remove = remove.clone();
                                                move |event| remove.call(event)
                                            })
                                            .roots(window, cx)
                                        }))
                                        .child(div().look(Look::new().sr_only()).child(CANVAS_HINT))
                                        .when(is_empty, |parent| {
                                            parent.child(EmptyCanvas::new().on_restore({
                                                let session = session.clone();
                                                move |_| session.act(BuilderAction::Restored)
                                            }))
                                        })
                                        .child(
                                            UndoLine::new()
                                                .when_some(removed_step, |parent, step| {
                                                    parent.step(step)
                                                })
                                                .on_undo(move |event| undo.call(event))
                                                .on_dismiss(move |event| dismiss_undo.call(event)),
                                        )
                                        .when(is_sheet, |parent| {
                                            parent.child(
                                                BottomSheet::new()
                                                    .id(inspector_id.clone())
                                                    .is_open(is_sheet_open)
                                                    .label(INSPECTOR_LABEL)
                                                    .on_close({
                                                        let close = close.clone();
                                                        move |event| close.call(event)
                                                    })
                                                    .when_some(
                                                        shown_step.clone(),
                                                        |parent, step| {
                                                            parent.child(inspector_for(step))
                                                        },
                                                    ),
                                            )
                                        }),
                                )
                                .when(is_panel, |parent| {
                                    parent.when_some(shown_step.clone(), |parent, step| {
                                        parent
                                            .child(
                                                ResizeHandle::new().width(width).on_width_change(
                                                    move |next: f64| inspector_width.set(next),
                                                ),
                                            )
                                            .child(
                                                html::tag()
                                                    .look(aside_look())
                                                    .role(Role::Complementary)
                                                    .id(inspector_id.clone())
                                                    .aria_label(INSPECTOR_LABEL)
                                                    .on_key_down(close_on_escape)
                                                    .child(inspector_for(step)),
                                            )
                                    })
                                })
                                .child(row.probe()),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}

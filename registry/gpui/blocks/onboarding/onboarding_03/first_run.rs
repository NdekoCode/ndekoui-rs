use gpui::{Empty, Role};
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::icons::{CircleCheckIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{
    CallStatus, PlanStep, StepStatus, ToolCall, series_color_of,
};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::wash::Wash;

use super::data::{AGENT_SEED, AGENT_SERIES, ModelId, model_of};
use super::run::{Run, RunTask, calls_of, is_run_done, plan_of, result_of, run_times_of, tasks_of};

fn duration_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .w_12()
        .flex_shrink_0()
        .text_right()
        .text_xs()
        .line_height(rems(1.0))
}

const LAND: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT);

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const LANDING: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.04),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: HIDDEN,
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADING_IN: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn landing_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADING_IN;
    }
    LANDING
}

fn run_word_of(is_done: bool) -> &'static str {
    if is_done {
        return "Done";
    }
    "Running"
}

const fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn step_ink_of(status: StepStatus) -> Look {
    if status == StepStatus::Upcoming {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new().text_color(theme().foreground)
}

fn glyph_view_of(status: StepStatus, starts_at_rest: bool) -> AnyElement {
    if status == StepStatus::Done {
        return DrawnCheck::new()
            .tone(DrawnCheckTone::Success)
            .entrance(DrawnCheckEntrance::Draw)
            .pace(DrawnCheckPace::Calm)
            .starts_at_rest(starts_at_rest)
            .into_any_element();
    }
    if status == StepStatus::Running {
        return LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().primary_ink)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element();
    }
    div()
        .look(
            Look::new()
                .ring(theme().hairline, theme().foreground.opacity(0.25))
                .size_3p5()
                .rounded_full(),
        )
        .into_any_element()
}

struct PlanRow {
    key: Key,
    step: PlanStep,
}

component!(PlanRow);

impl PlanRow {
    #[track_caller]
    pub fn new(step: PlanStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for PlanRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_at_rest = !has_rendered.cloned();
        let status = step.status;
        let swap_key = status.name();
        let glyph = Drawing::new({
            let status = status.clone();
            move || glyph_view_of(status, starts_at_rest)
        });
        let ink = step_ink_of(status);
        let title_look = cn([
            Look::new().min_w_0().flex_1().truncate().transition(
                Moves::COLORS,
                200,
                Curve::Default,
            ),
            ink,
        ]);
        let word = step_word_of(status);
        div()
            .look(
                Look::new()
                    .flex()
                    .h_7()
                    .items_center()
                    .gap_2p5()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .size(px(18.0))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center(),
                    )
                    .child(
                        Swap::new()
                            .swap_key(swap_key)
                            .content(move || glyph.clone()),
                    ),
            )
            .child(
                div()
                    .look(title_look)
                    .child(div().look(Look::new().sr_only()).child(format!("{word}: ")))
                    .child(step.title.clone()),
            )
    }
}

struct CallRow {
    key: Key,
    call: ToolCall,
    task: RunTask,
}

component!(CallRow);

impl CallRow {
    #[track_caller]
    pub fn new(call: ToolCall, task: RunTask) -> Self {
        Self {
            key: Key::here(),
            call,
            task,
        }
    }
}

impl RenderOnce for CallRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { call, task, .. } = self;

        let is_running = call.status == CallStatus::Running;
        let is_done = call.status == CallStatus::Done;
        let has_started = call.started_at.is_some();
        let item = call.timespan();
        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(
                BrandTile::new()
                    .brand(task.tool.brand)
                    .size(BrandTileSize::Lg),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .py_1()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(call.label.clone()),
                    )
                    .child(
                        Fold::new().open(is_done).child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pb_0p5()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(task.task.finding),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2(),
                    )
                    .child(div().look(duration_look()).when(has_started, |parent| {
                        parent.child(LiveDuration::new().item(item).is_running(is_running))
                    }))
                    .child(CallStatusMark::new().status(call.status)),
            )
    }
}

struct ResultCard {
    key: Key,
    run: Run,
    is_done: bool,
    on_run_again: EventHandler<()>,
}

component!(ResultCard);

impl ResultCard {
    #[track_caller]
    pub fn new(run: Run) -> Self {
        Self {
            key: Key::here(),
            run,
            is_done: false,
            on_run_again: Callback::new(|_| {}),
        }
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }

    pub fn on_run_again(mut self, on_run_again: impl Fn(()) + 'static) -> Self {
        self.on_run_again = Callback::new(on_run_again);
        self
    }
}

impl RenderOnce for ResultCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            is_done,
            on_run_again,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = landing_of(should_reduce_motion());
        let card = use_presence(window, cx, is_done, motion);
        let result = result_of(&run);
        if card.is_mounted() {
            div()
                .look(cn([
                    Look::new()
                        .bg(theme().success.opacity(0.1))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .rounded(theme().radius_lg)
                        .p_3p5(),
                    card.look(),
                ]))
                .role(Role::Region)
                .aria_label("Result of the first run")
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            CircleCheckIcon::new().look(
                                Look::new()
                                    .text_color(theme().success_foreground)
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
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("First job done"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().my_neg_1().mr_neg_1p5())
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_run_again.call(()))
                                .child(RotateCcwIcon::new())
                                .child("Run again"),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().text_size(px(13.0)).line_height(relative(1.625)))
                        .child(result),
                )
                .carried(card)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

pub struct FirstRun {
    key: Key,
    run: Run,
    agent_name: String,
    model: ModelId,
    on_run_again: EventHandler<()>,
}

component!(FirstRun);

#[allow(dead_code)]
impl FirstRun {
    #[track_caller]
    pub fn new(run: Run) -> Self {
        Self {
            key: Key::here(),
            run,
            agent_name: String::new(),
            model: "",
            on_run_again: Callback::new(|_| {}),
        }
    }

    pub fn agent_name(mut self, agent_name: impl Into<String>) -> Self {
        self.agent_name = agent_name.into();
        self
    }

    pub fn model(mut self, model: ModelId) -> Self {
        self.model = model;
        self
    }

    pub fn on_run_again(mut self, on_run_again: impl Fn(()) + 'static) -> Self {
        self.on_run_again = Callback::new(on_run_again);
        self
    }
}

impl RenderOnce for FirstRun {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            agent_name,
            model,
            on_run_again,
            ..
        } = self;

        let is_done = is_run_done(&run);
        let is_running = !is_done;
        let plan = plan_of(&run);
        let calls = calls_of(&run);
        let tasks = tasks_of(&run.tools);
        let picked = model_of(model);
        let run_word = run_word_of(is_done);
        let name = agent_name.trim();
        let times = run_times_of(&run);
        let mut call_rows = Vec::new();
        for (index, call) in calls.into_iter().enumerate() {
            let task = tasks.get(index);
            let Some(&task) = task else {
                continue;
            };
            call_rows.push(CallRow::new(call, task).key(index).into_any_element());
        }
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .relative()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(Wash::new().color(theme().info).is_shown(is_running))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(
                                MeshTile::new()
                                    .seed(AGENT_SEED)
                                    .color(series_color_of(AGENT_SERIES))
                                    .size(MeshTileSize::Lg),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(name.to_string()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .min_w_0()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                BrandTile::new()
                                                    .brand(picked.brand)
                                                    .size(BrandTileSize::Sm),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().truncate())
                                                    .child(picked.name),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_shrink_0()
                                            .flex_col()
                                            .items_end()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Swap::new()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .swap_key(run_word)
                                            .content(move || run_word),
                                    )
                                    .child(
                                        LiveDuration::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .w_12()
                                                    .text_right(),
                                            )
                                            .item(times)
                                            .is_running(is_running),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .aria_label("Plan")
                            .children(
                                plan.into_iter()
                                    .enumerate()
                                    .map(|(index, step)| PlanRow::new(step).key(index)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .aria_label("Tool calls")
                            .children(call_rows.into_iter()),
                    ),
            )
            .child(
                ResultCard::new(run.clone())
                    .is_done(is_done)
                    .on_run_again(move |event| on_run_again.call(event)),
            )
    }
}

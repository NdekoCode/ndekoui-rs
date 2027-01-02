use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;

use super::parts::motion_parts::{RollingCount, height_presence_of};
use super::parts::subtask_parts::StrikeTitle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Step {
    id: &'static str,
    title: &'static str,
    is_done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Phase {
    id: &'static str,
    title: &'static str,
    steps: Vec<Step>,
}

fn toggle_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .h_5()
        .flex_shrink_0()
        .items_center()
        .rounded(px(5.0))
        .px_1p5()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn step_label_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .pl_9()
        .pr_2()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn step_of(id: &'static str, title: &'static str, is_done: bool) -> Step {
    Step { id, title, is_done }
}

fn first_phases() -> Vec<Phase> {
    vec![
        Phase {
            id: "design",
            title: "Design the export",
            steps: vec![
                step_of("d1", "Pick the columns finance needs", true),
                step_of("d2", "Agree on the file name pattern", true),
            ],
        },
        Phase {
            id: "build",
            title: "Build the export",
            steps: vec![
                step_of("b1", "CSV writer with escaped fields", true),
                step_of("b2", "Totals row at the end", false),
                step_of("b3", "Dates in the account time zone", false),
            ],
        },
        Phase {
            id: "ship",
            title: "Ship it",
            steps: vec![
                step_of("s1", "Download button on the invoices page", false),
                step_of("s2", "Note in the changelog", false),
            ],
        },
    ]
}

fn done_count_of(steps: &[Step]) -> usize {
    steps.iter().filter(|step| step.is_done).count()
}

fn stepped(step: &Step, step_id: &str, is_done: bool) -> Step {
    if step.id != step_id {
        return *step;
    }
    Step { is_done, ..*step }
}

fn with_step(phase: &Phase, step_id: &str, is_done: bool) -> Phase {
    let steps = phase
        .steps
        .iter()
        .map(|step| stepped(step, step_id, is_done));
    Phase {
        steps: steps.collect(),
        ..phase.clone()
    }
}

fn with_all_steps(phase: &Phase, is_done: bool) -> Phase {
    let steps = phase.steps.iter().map(|step| Step { is_done, ..*step });
    Phase {
        steps: steps.collect(),
        ..phase.clone()
    }
}

fn replaced(phases: &[Phase], next: &Phase) -> Vec<Phase> {
    let all = phases.iter().map(|phase| {
        if phase.id != next.id {
            return phase.clone();
        }
        next.clone()
    });
    all.collect()
}

fn all_steps_of(phases: &[Phase]) -> Vec<Step> {
    let steps = phases.iter().flat_map(|phase| phase.steps.iter().copied());
    steps.collect()
}

fn is_partly_done_of(done_count: usize, total: usize) -> bool {
    let has_some_done = done_count > 0;
    let is_all_done = done_count == total;
    has_some_done && !is_all_done
}

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([chevron_look(), Look::new().rotate(90.0)]);
    }
    chevron_look()
}

fn open_label_of(title: &str) -> String {
    format!("Show the steps of {title}")
}

struct StepRow {
    key: Key,
    step: Step,
    on_change: EventHandler<bool>,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(step: Step) -> Self {
        Self {
            key: Key::here(),
            step,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(bool) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step, on_change, ..
        } = self;

        div().child(
            html::label()
                .look(step_label_look())
                .child(
                    Checkbox::new()
                        .checked(step.is_done)
                        .on_checked_change(move |is_done: bool| on_change.call(is_done)),
                )
                .child(StrikeTitle::new().title(step.title).is_done(step.is_done)),
        )
    }
}

struct PhaseBlock {
    key: Key,
    phase: Phase,
    on_change: EventHandler<Phase>,
}

component!(PhaseBlock);

impl PhaseBlock {
    #[track_caller]
    pub fn new(phase: Phase) -> Self {
        Self {
            key: Key::here(),
            phase,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Phase) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for PhaseBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phase, on_change, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_open = use_signal(window, cx, || true);
        let open = is_open();
        let motion = height_presence_of(should_reduce_motion());
        let steps = use_presence(window, cx, open, motion);
        let done_count = done_count_of(&phase.steps);
        let total = phase.steps.len();
        let is_all_done = done_count == total;
        let is_partly_done = is_partly_done_of(done_count, total);
        let all_changed = phase.clone();
        div()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .items_center()
                            .gap_1()
                            .rounded(theme().radius_lg)
                            .pr_2(),
                    )
                    .child(
                        html::button()
                            .look(toggle_look())
                            .aria_expanded(open)
                            .aria_label(open_label_of(phase.title))
                            .on_click({
                                let open = open.clone();
                                move |_| is_open.set(!open)
                            })
                            .child(ChevronRightIcon::new().look(chevron_look_of(open))),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_3()
                                    .self_stretch(),
                            )
                            .child(
                                Checkbox::new()
                                    .checked(is_all_done)
                                    .indeterminate(is_partly_done)
                                    .on_checked_change({
                                        let on_change = on_change.clone();
                                        move |is_done: bool| {
                                            let next = with_all_steps(&all_changed, is_done);
                                            on_change.call(next);
                                        }
                                    }),
                            )
                            .child(
                                StrikeTitle::new()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .title(phase.title)
                                    .is_done(is_all_done),
                            ),
                    )
                    .child(
                        div()
                            .look(keycap_look())
                            .child(RollingCount::new().value(done_count))
                            .child(format!("/{total}")),
                    ),
            )
            .child(div().when(steps.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), steps.look()]))
                        .role(Role::List)
                        .children(phase.steps.clone().into_iter().map(|step| {
                            StepRow::new(step).key(step.id).on_change({
                                let changed = phase.clone();
                                {
                                    let on_change = on_change.clone();
                                    move |is_done: bool| {
                                        let next = with_step(&changed, step.id, is_done);
                                        on_change.call(next);
                                    }
                                }
                            })
                        }))
                        .carried(steps),
                )
            }))
    }
}

pub struct Subtask05 {
    key: Key,
}

component!(Subtask05);
ndekoui_gpui::default_new!(Subtask05);

#[allow(dead_code)]
impl Subtask05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Subtask05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phases = use_signal(window, cx, first_phases);
        let shown = phases();
        let all_steps = all_steps_of(&shown);
        let done_count = done_count_of(&all_steps);
        let step_count = all_steps.len();
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Nested sub-tasks")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Sub-tasks"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(RollingCount::new().value(done_count))
                            .child(format!(" of {step_count} steps done")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_2().flex().flex_col().gap_1())
                    .role(Role::List)
                    .children(shown.into_iter().map(|phase| {
                        PhaseBlock::new(phase.clone()).key(phase.id).on_change({
                            let phases = phases.clone();
                            move |next: Phase| {
                                let replaced_phases = replaced(&phases.peek(), &next);
                                phases.set(replaced_phases);
                            }
                        })
                    })),
            )
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::hidden_if;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::segments::{Segment, Segments};

const THINKING: &str = "thinking";

const DONE: &str = "done";

const LABEL_HOLD_MS: f64 = 1800.0;

const DONE_HOLD_MS: f64 = 2400.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThinkingDemoAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IndicatorState {
    pub label: String,
    pub is_done: bool,
}

fn phases() -> Vec<Segment> {
    vec![
        Segment::new(THINKING, "Thinking"),
        Segment::new(DONE, "Done"),
    ]
}

fn phase_of(is_done: bool) -> &'static str {
    if is_done {
        return DONE;
    }
    THINKING
}

fn label_of(steps: &[&str], step_index: usize, is_done: bool, done_label: &str) -> String {
    if is_done {
        return done_label.to_string();
    }
    let step = steps.get(step_index).copied();
    let step = step.unwrap_or_default();
    step.to_string()
}

pub struct ThinkingDemo {
    key: Key,
    agent: ThinkingDemoAgent,
    steps: &'static [&'static str],
    done_label: &'static str,
    render_indicator: Callback<IndicatorState, AnyElement>,
    render_beside_name: Option<Callback<IndicatorState, AnyElement>>,
}

component!(ThinkingDemo);

#[allow(dead_code)]
impl ThinkingDemo {
    #[track_caller]
    pub fn new(
        agent: ThinkingDemoAgent,
        steps: &'static [&'static str],
        render_indicator: impl Fn(IndicatorState) -> AnyElement + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            agent,
            steps,
            done_label: "",
            render_indicator: Callback::new(render_indicator),
            render_beside_name: None,
        }
    }

    pub fn done_label(mut self, done_label: &'static str) -> Self {
        self.done_label = done_label;
        self
    }

    pub fn render_beside_name(
        mut self,
        render_beside_name: impl Fn(IndicatorState) -> AnyElement + 'static,
    ) -> Self {
        self.render_beside_name = Some(Callback::new(render_beside_name));
        self
    }
}

impl RenderOnce for ThinkingDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            steps,
            done_label,
            render_indicator,
            render_beside_name,
            ..
        } = self;

        let step_index = use_signal(window, cx, || 0_usize);
        let is_done = use_signal(window, cx, || false);
        let mut autoplay_steps = Vec::new();
        for index in 1..steps.len() {
            let next_label = AutoplayStep::new(LABEL_HOLD_MS, {
                let step_index = step_index.clone();
                move || step_index.set(index)
            });
            autoplay_steps.push(next_label);
        }
        let finish = AutoplayStep::new(LABEL_HOLD_MS, {
            let is_done = is_done.clone();
            move || is_done.set(true)
        });
        autoplay_steps.push(finish);
        let autoplay = use_autoplay(
            window,
            cx,
            autoplay_steps,
            AutoplayOptions::new().loop_after(DONE_HOLD_MS).on_reset({
                let is_done = is_done.clone();
                let step_index = step_index.clone();
                move || {
                    step_index.set(0);
                    is_done.set(false);
                }
            }),
        );
        let kept = use_kept_height(window, cx);
        let choose = {
            let is_done = is_done.clone();
            let step_index = step_index.clone();
            move |phase: String| {
                let is_done_chosen = phase == DONE;
                if is_done_chosen {
                    is_done.set(true);
                    return;
                }
                step_index.set(0);
                is_done.set(false);
            }
        };
        let done = is_done();
        let index = step_index();
        let label = label_of(steps, index, done, done_label);
        let state = IndicatorState {
            label,
            is_done: done,
        };
        let beside = render_beside_name.map(|render| render.call(state.clone()));
        let indicator = render_indicator.call(state);
        let hidden = hidden_if(autoplay.is_autoplaying());
        let color = series_color_of(agent.series);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .w_full()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_xl)
                            .p_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(MeshTile::new().seed(agent.name).color(color))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name),
                            )
                            .children(beside),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().pl_7())
                            .data("aria-hidden", hidden.is_some())
                            .child(indicator),
                    ),
            )
            .child(
                Segments::new()
                    .look(Look::new().w_full().max_w(rems(13.0)))
                    .value(phase_of(done))
                    .segments(phases())
                    .on_value_change(choose)
                    .label("Indicator state"),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

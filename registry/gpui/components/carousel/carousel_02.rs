use gpui::{ClickEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::carousel::{Carousel, CarouselArrows, CarouselContent, CarouselItem};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn part_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .h_1()
        .flex_1()
        .cursor_pointer()
        .overflow_hidden()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

fn part_fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .size_full()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

const TICK_MS: u64 = 1000;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    title: &'static str,
    text: &'static str,
    seconds: u32,
}

const STEPS: [Step; 4] = [
    Step {
        title: "Warm the pot",
        text: "Pour boiling water in the empty pot, swirl it, then throw it away.",
        seconds: 0,
    },
    Step {
        title: "Measure the leaves",
        text: "Two flat spoons of oolong for half a litre.",
        seconds: 0,
    },
    Step {
        title: "First steep",
        text: "Water at 90 degrees, lid on. Do not stir.",
        seconds: 45,
    },
    Step {
        title: "Second steep",
        text: "The same leaves again, a little longer this time.",
        seconds: 70,
    },
];

fn clock_of(seconds: u32) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}

fn fill_style_of(index: usize, current: usize) -> Look {
    if index <= current {
        return Look::new().scale_x(1.0);
    }
    Look::new().scale_x(0.0)
}

fn timer_label_of(is_running: bool, left: u32) -> &'static str {
    if left == 0 {
        return "Start again";
    }
    if is_running {
        return "Pause";
    }
    "Start the timer"
}

struct StepTimer {
    key: Key,
    seconds: u32,
}

component!(StepTimer);

impl StepTimer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            seconds: 0,
        }
    }

    pub fn seconds(mut self, seconds: u32) -> Self {
        self.seconds = seconds;
        self
    }
}

impl RenderOnce for StepTimer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { seconds, .. } = self;

        let left = use_signal(window, cx, || seconds);
        let is_running = use_signal(window, cx, || false);
        use_cleanup_effect(window, cx, {
            let is_running = is_running.clone();
            let left = left.clone();
            move || {
                let now = left();
                let is_ticking = is_running() && now > 0;
                if !is_ticking {
                    return;
                }
                let timer = start_timeout(
                    {
                        let left = left.clone();
                        move || left.set(now - 1)
                    },
                    TICK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let toggle = {
            let is_running = is_running.clone();
            let left = left.clone();
            move |_: ClickEvent| {
                if left() == 0 {
                    left.set(seconds);
                    is_running.set(true);
                    return;
                }
                is_running.toggle();
            }
        };
        let is_done = left() == 0;
        let is_ticking = is_running() && !is_done;
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .role(Role::Timer)
                    .child(clock_of(left())),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(toggle)
                    .map(|parent| {
                        if is_ticking {
                            return parent.child(PauseIcon::new());
                        }
                        parent.child(PlayIcon::new())
                    })
                    .child(timer_label_of(is_running(), left())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().success_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .when(is_done, |parent| parent.child("Pour it now.")),
            )
    }
}

pub struct Carousel02 {
    key: Key,
}

component!(Carousel02);
ndekoui_gpui::default_new!(Carousel02);

#[allow(dead_code)]
impl Carousel02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Carousel02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let index = use_signal(window, cx, || 0_usize);
        let is_last = index() + 1 == STEPS.len();
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("How to brew")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Oolong, step by step"),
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
                            .child(format!("{} of {}", index() + 1, STEPS.len())),
                    ),
            )
            .child(div().look(Look::new().mt_3().flex().gap_1()).children(
                STEPS.into_iter().enumerate().map(|(position, step)| {
                    html::button()
                        .key(step.title)
                        .look(part_look())
                        .aria_label(format!("Go to {}", step.title))
                        .when(position == index(), |parent| parent.aria_current("step"))
                        .on_click({
                            let index = index.clone();
                            let position = position.clone();
                            move |_| index.set(position)
                        })
                        .child(div().look(cn([part_fill_look(), fill_style_of(position, index())])))
                }),
            ))
            .child(
                Carousel::new()
                    .look(Look::new().mt_5())
                    .aria_label("Steps")
                    .index(index())
                    .on_index_change({
                        let index = index.clone();
                        move |next: usize| index.set(next)
                    })
                    .child(
                        CarouselContent::new().children(STEPS.into_iter().map(|step| {
                            CarouselItem::new()
                                .key(step.title)
                                .look(Look::new().flex().min_h_32().flex_col().gap_2().pr_4())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_lg()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(step.title),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0))
                                                .line_height(relative(1.625)),
                                        )
                                        .child(step.text),
                                )
                                .when(step.seconds > 0, |parent| {
                                    parent.child(StepTimer::new().seconds(step.seconds))
                                })
                        })),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_4().flex().items_center().justify_between())
                            .child(CarouselArrows::new())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(!is_last)
                                    .on_click(move |_| index.set(0))
                                    .child("Brew another pot"),
                            ),
                    ),
            )
    }
}

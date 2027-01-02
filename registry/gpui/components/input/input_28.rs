use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::motion::{Course, CubicBezier, Transition};
use ndekoui_gpui::number_field::{
    NumberField, NumberFieldChangeReason, NumberFieldDecrement, NumberFieldGroup,
    NumberFieldIncrement, NumberFieldInput,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::field::{Field, FieldLabel};

const INITIAL_STORAGE: f64 = 2048.0;

fn group_look() -> Look {
    Look::new().flex().h_8().items_stretch().overflow_hidden()
}

fn group_focus_look() -> Look {
    Look::new()
        .focus_within(|look| {
            look.border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .dark(|look| look.focus_within(|look| look.border_color(theme().foreground.opacity(0.25))))
}

fn group_disabled_look() -> Look {
    Look::new().when_data("disabled", |look| look.pointer_events_none().opacity(0.5))
}

fn step_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .aspect_square()
        .h_full()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .transition(Moves::COLORS, 150, Curve::Default)
        .select_none()
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.03))
                .text_color(theme().foreground)
        })
        .when_data("disabled", |look| look.pointer_events_none().opacity(0.5))
}

fn separator_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.12))
        .w(theme().hairline)
        .flex_shrink_0()
        .dark(|look| look.bg(theme().foreground.opacity(0.15)))
}

fn input_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .px_2p5()
        .text_center()
        .tabular()
}

const DIGIT_SHIFT_PX: f64 = 8.0;

const STEP_SLIDE: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

fn is_step_reason(reason: NumberFieldChangeReason) -> bool {
    let is_increment = reason == NumberFieldChangeReason::IncrementPress;
    let is_decrement = reason == NumberFieldChangeReason::DecrementPress;
    let is_keyboard = reason == NumberFieldChangeReason::Keyboard;
    is_increment || is_decrement || is_keyboard
}

fn direction_of(previous: Option<f64>, next: Option<f64>) -> f64 {
    let (Some(previous), Some(next)) = (previous, next) else {
        return 1.0;
    };
    if next < previous {
        return -1.0;
    }
    1.0
}

#[derive(Clone, Copy)]
struct Step {
    direction: f64,
    started_at: f64,
}

#[derive(Clone, Copy)]
struct StepSlide {
    previous_value: CopyValue<Option<f64>>,
    last_step: Signal<Option<Step>>,
}

impl StepSlide {
    fn slide_on_step(self, value: Option<f64>, reason: NumberFieldChangeReason) {
        let previous = *self.previous_value.peek();
        self.previous_value.set(value);
        let is_step = is_step_reason(reason);
        if !is_step {
            return;
        }
        let direction = direction_of(previous, value);
        let started_at = now_ms();
        self.last_step.set(Some(Step {
            direction,
            started_at,
        }));
    }

    /// The digits come in from the side the value goes to.
    fn look(self, window: &Window, cx: &App) -> Look {
        let Some(step) = self.last_step.get() else {
            return Look::new();
        };
        let elapsed = now_ms() - step.started_at;
        let course = Course::new(&STEP_SLIDE);
        if course.is_over(elapsed) {
            return Look::new();
        }
        window.request_animation_frame();
        let share = course.share(elapsed);
        let look = Look::new().opacity(share as f32);
        if prefers_reduced_motion(cx) {
            return look;
        }
        let offset = step.direction * DIGIT_SHIFT_PX * (1.0 - share);
        look.translate_y(px(offset as f32))
    }
}

#[track_caller]
fn use_step_slide(window: &mut Window, cx: &mut App, initial_value: f64) -> StepSlide {
    let previous_value = use_hook(window, cx, || CopyValue::new(Some(initial_value)));
    let last_step = use_signal(window, cx, || None);
    StepSlide {
        previous_value,
        last_step,
    }
}

pub struct Input28 {
    key: Key,
}

component!(Input28);
ndekoui_gpui::default_new!(Input28);

#[allow(dead_code)]
impl Input28 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input28 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step_slide = use_step_slide(window, cx, INITIAL_STORAGE);
        let digits_look = cn([input_look(), step_slide.look(window, cx)]);
        let own_group_look = cn([
            control_recipe(),
            group_look(),
            group_focus_look(),
            group_disabled_look(),
        ]);
        let slide_on_step = move |(value, reason): (Option<f64>, NumberFieldChangeReason)| {
            step_slide.slide_on_step(value, reason);
        };
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Storage in GB"))
            .child(
                NumberField::new()
                    .default_value(INITIAL_STORAGE)
                    .min(0.0)
                    .on_value_change(slide_on_step)
                    .child(
                        NumberFieldGroup::new()
                            .look(own_group_look)
                            .child(
                                NumberFieldDecrement::new()
                                    .look(step_button_look())
                                    .aria_label("Decrease storage")
                                    .child(MinusIcon::new().look(Look::new().size_4())),
                            )
                            .child(div().look(separator_look()).data("aria-hidden", true))
                            .child(NumberFieldInput::new().look(digits_look))
                            .child(div().look(separator_look()).data("aria-hidden", true))
                            .child(
                                NumberFieldIncrement::new()
                                    .look(step_button_look())
                                    .aria_label("Increase storage")
                                    .child(PlusIcon::new().look(Look::new().size_4())),
                            ),
                    ),
            )
    }
}

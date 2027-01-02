#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::{Held, use_held};
use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_gpui::layer::{BareButton, bare_button, is_kept_by};
use ndekoui_gpui::prelude::*;

use crate::components::ui::popover::plain_part;

const IS_COMPLETED: &str = "state=completed";

const IS_HORIZONTAL: &str = "orientation=horizontal";

const IS_VERTICAL: &str = "orientation=vertical";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl StepperOrientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    fn mark(self) -> &'static str {
        match self {
            Self::Horizontal => IS_HORIZONTAL,
            Self::Vertical => IS_VERTICAL,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Active,
    Completed,
    Inactive,
}

impl StepState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Inactive => "inactive",
        }
    }

    fn mark(self) -> &'static str {
        match self {
            Self::Active => "state=active",
            Self::Completed => IS_COMPLETED,
            Self::Inactive => "state=inactive",
        }
    }
}

fn state_of_step(step: usize, active_step: usize, completed: bool) -> StepState {
    let is_before = step < active_step;
    if completed || is_before {
        return StepState::Completed;
    }
    if step == active_step {
        return StepState::Active;
    }
    StepState::Inactive
}

#[derive(Clone, Copy)]
pub struct StepperContext {
    held_step: Held<usize>,
    orientation: StepperOrientation,
}

impl StepperContext {
    pub fn active_step(&self) -> usize {
        self.held_step.get()
    }

    pub fn orientation(&self) -> StepperOrientation {
        self.orientation
    }

    pub fn set_active_step(&self, step: usize) {
        self.held_step.change(step);
    }
}

pub fn use_stepper(window: &mut Window, cx: &mut App) -> StepperContext {
    try_use_context::<StepperContext>(window, cx)
        .expect("use_stepper must be used within a Stepper")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepItem {
    pub step: usize,
    pub state: StepState,
    pub is_disabled: bool,
    pub is_loading: bool,
}

pub fn use_step_item(window: &mut Window, cx: &mut App) -> StepItem {
    try_use_context::<StepItem>(window, cx)
        .expect("use_step_item must be used within a StepperItem")
}

ndekoui_gpui::control! {
    Stepper as "stepper" {
        props {
            default_value: usize = 0,
            orientation: StepperOrientation = StepperOrientation::default(),
        }
        options { value: usize }
        events { on_value_change(usize) }
    }
}

fn stepper(orientation: StepperOrientation) -> Look {
    let look = Look::new().group("stepper").flex();
    match orientation {
        StepperOrientation::Horizontal => look.w_full().flex_row(),
        StepperOrientation::Vertical => look.flex_col(),
    }
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value;
        let orientation = self.orientation;
        let context = StepperContext {
            held_step: use_held(
                window,
                cx,
                self.value,
                || default_value,
                self.on_value_change,
            ),
            orientation,
        };
        let steps = self
            .attributes
            .draw(cn([stepper(orientation), self.look]))
            .data(orientation.mark(), true)
            .children(self.children);
        provide(context, steps)
    }
}

ndekoui_gpui::control! {
    StepperItem as "stepper-item" {
        props {
            step: usize = 0,
            completed: bool = false,
            disabled: bool = false,
            loading: bool = false,
        }
    }
}

fn step_row(orientation: StepperOrientation) -> Look {
    let look = Look::new().group("step").flex().items_center();
    match orientation {
        StepperOrientation::Horizontal => look.flex_row(),
        StepperOrientation::Vertical => look.flex_col(),
    }
}

impl RenderOnce for StepperItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stepper = use_stepper(window, cx);
        let active_step = stepper.active_step();
        let is_active = self.step == active_step;
        let item = StepItem {
            step: self.step,
            state: state_of_step(self.step, active_step, self.completed),
            is_disabled: self.disabled,
            is_loading: self.loading && is_active,
        };
        let row = self
            .attributes
            .draw(cn([step_row(stepper.orientation), self.look]))
            .data(item.state.mark(), true)
            .data("loading", item.is_loading)
            .children(self.children);
        provide(item, row)
    }
}

ndekoui_gpui::control! {
    StepperTrigger as "stepper-trigger" {
        events { on_click(ClickEvent) }
    }
}

fn step_trigger() -> Look {
    let ring = theme().ring.opacity(0.25);
    Look::new()
        .flex()
        .items_center()
        .gap_3()
        .rounded_full()
        .text_left()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .active(|look| look.scale(0.97))
        .focus_visible(move |look| look.z(10).ring(px(3.0), ring))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

impl RenderOnce for StepperTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stepper = use_stepper(window, cx);
        let item = use_step_item(window, cx);
        let on_click = self.on_click;
        let button = BareButton {
            attributes: self.attributes,
            look: cn([step_trigger(), self.look]),
            disabled: item.is_disabled,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if !is_kept {
                stepper.set_active_step(item.step);
            }
        });
        button.children(self.children)
    }
}

fn step_indicator() -> Look {
    let theme = theme();
    let filled = move |look: Look| look.bg(theme.primary).text_color(theme.primary_foreground);
    Look::new()
        .relative()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .bg(theme.foreground.opacity(0.06))
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 200, Curve::Default)
        .when_data("state=active", filled)
        .when_data(IS_COMPLETED, filled)
}

fn faded(look: Look) -> Look {
    look.scale(0.6).opacity(0.0).blur(px(2.0))
}

fn swapping(look: Look) -> Look {
    look.transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
}

fn step_number() -> Look {
    swapping(Look::new())
        .group_data("step", "loading", faded)
        .group_data("step", IS_COMPLETED, faded)
}

fn step_check() -> Look {
    let check = Look::new().absolute().size_3p5();
    swapping(faded(check)).group_data("step", IS_COMPLETED, |look| {
        look.scale(1.0).opacity(1.0).blur(px(0.0))
    })
}

fn step_loader() -> Look {
    Look::new().absolute().size_3p5().animate(Animation::Spin)
}

ndekoui_gpui::control! { StepperIndicator as "stepper-indicator" {} }

impl RenderOnce for StepperIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_step_item(window, cx);
        let indicator = self
            .attributes
            .draw(cn([step_indicator(), self.look]))
            .data(item.state.mark(), true);
        let has_own_content = !self.children.is_empty();
        if has_own_content {
            return indicator.children(self.children);
        }
        let number = SharedString::from(item.step.to_string());
        let check = CheckIcon::new().stroke_width(2.5).look(step_check());
        indicator
            .child(div().look(step_number()).tag("span").child(number))
            .child(check)
            .when(item.is_loading, |indicator| {
                indicator.child(LoaderCircleIcon::new().look(step_loader()))
            })
    }
}

fn step_title() -> Look {
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

ndekoui_gpui::control! { StepperTitle as "stepper-title" {} }

impl RenderOnce for StepperTitle {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes.set_default_role(Role::Heading);
        self.attributes
            .draw(cn([step_title(), self.look]))
            .children(self.children)
    }
}

fn step_description() -> Look {
    Look::new()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .text_color(theme().muted_foreground)
}

plain_part!(StepperDescription as "stepper-description", step_description());

/// The line to the next step, filled once this step is done.
fn step_separator() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .m_0p5()
        .rounded_full()
        .bg(theme.foreground.opacity(0.1))
        .group_data("stepper", IS_HORIZONTAL, |look| {
            look.h_0p5().w_full().flex_1()
        })
        .group_data("stepper", IS_VERTICAL, |look| look.h_12().w_0p5())
        .after(move |look| {
            look.absolute()
                .inset_0()
                .rounded_full()
                .bg(theme.primary)
                .transition(Moves::MOVE, 200, Curve::OutStrong)
                .group_data("stepper", IS_HORIZONTAL, |look| {
                    look.origin(0.0, 0.5).scale_x(0.0)
                })
                .group_data("stepper", IS_VERTICAL, |look| {
                    look.origin(0.5, 0.0).scale_y(0.0)
                })
                .group_data("step", IS_COMPLETED, |look| {
                    look.scale_x(1.0).scale_y(1.0).transition_duration(300)
                })
        })
}

plain_part!(StepperSeparator as "stepper-separator", step_separator());

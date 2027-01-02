use gpui::Role;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::frames::BoxProbe;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::samples::{Sample, SampleId, sample_press_key_of};

pub struct SampleCard {
    key: Key,
    sample: Sample,
    other: Sample,
    is_running: bool,
    pressed: Option<&'static str>,
    probe: BoxProbe,
    on_run: EventHandler<SampleId>,
    on_clear: EventHandler<()>,
}

component!(SampleCard);

#[allow(dead_code)]
impl SampleCard {
    #[track_caller]
    pub fn new(sample: Sample, other: Sample, probe: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            sample,
            other,
            is_running: false,
            pressed: None,
            probe,
            on_run: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_run(mut self, on_run: impl Fn(SampleId) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for SampleCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            sample,
            other,
            is_running,
            pressed,
            probe,
            on_run,
            on_clear,
            ..
        } = self;

        let other_key = sample_press_key_of(other.id);
        let is_other_pressed = pressed == Some(other_key);
        let pressed_look = pressed_quiet_of(is_other_pressed);
        let run_look = cn([Look::new().self_start(), pressed_look]);
        let other_id = other.id;
        html::tag()
            .look(
                Look::new()
                    .surface_raised()
                    .relative()
                    .cursor_default()
                    .flex()
                    .w_full()
                    .max_w(rems(19.0))
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_xl)
                    .p_3(),
            )
            .role(Role::Region)
            .on_pointer_down(|_| stop_propagation())
            .child(probe.probe())
            .aria_label("Sample email of the test run")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(Avatar::new().look(Look::new().size_6()).seed(sample.from))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(sample.from),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(sample.subject),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Sample"),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mr_neg_1()
                                    .size_6(),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Clear the marks of the run")
                            .disabled(is_running)
                            .on_click(move |_| on_clear.call(()))
                            .child(XIcon::new().look(Look::new().size_3p5())),
                    ),
            )
            .children([sample.id].into_iter().map(|sample_id| {
                div()
                    .id(format!("{sample_id:?}"))
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .line_height(relative(1.625))
                            .transition(Moves::OPACITY, 300, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(sample.body)
            }))
            .child(
                Button::new()
                    .look(run_look)
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .disabled(is_running)
                    .on_click(move |_| on_run.call(other_id))
                    .child(other.run_label),
            )
    }
}

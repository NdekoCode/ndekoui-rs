use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::RESULT_COUNT;
use super::session::Phase;

fn generate_look() -> Look {
    Look::new()
        .relative()
        .w_full()
        .overflow_hidden()
        .disabled(|look| look.opacity(1.0))
        .at_container(px(448.0), |look| look.w_64())
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary_foreground.opacity(0.25))
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 500, Curve::Linear)
}

fn fill_of(phase: Phase, progress: u32) -> Look {
    if phase != Phase::Generating {
        return Look::new().scale_x(0.0);
    }
    let share = f64::from(progress) / 100.0;
    Look::new().scale_x(share as f32)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LabelKey {
    Generate,
    Again,
    Generating,
}

impl LabelKey {
    fn key(self) -> &'static str {
        match self {
            Self::Generate => "generate",
            Self::Again => "again",
            Self::Generating => "generating",
        }
    }
}

fn label_key_of(phase: Phase) -> LabelKey {
    if phase == Phase::Generating {
        return LabelKey::Generating;
    }
    if phase == Phase::Done {
        return LabelKey::Again;
    }
    LabelKey::Generate
}

fn label_of(label_key: LabelKey, progress: u32) -> AnyElement {
    match label_key {
        LabelKey::Generate => format!("Generate {RESULT_COUNT} options").into_any_element(),
        LabelKey::Again => "Generate again".into_any_element(),
        LabelKey::Generating => html::inline()
            .child("Generating ")
            .child(
                div()
                    .look(Look::new().tabular())
                    .child(format!("{progress}%")),
            )
            .into_any_element(),
    }
}

pub struct GenerateBar {
    key: Key,
    phase: Phase,
    progress: u32,
    is_pressed: bool,
    on_generate: EventHandler<()>,
    on_start_over: EventHandler<()>,
}

component!(GenerateBar);

#[allow(dead_code)]
impl GenerateBar {
    #[track_caller]
    pub fn new(phase: Phase) -> Self {
        Self {
            key: Key::here(),
            phase,
            progress: 0,
            is_pressed: false,
            on_generate: Callback::new(|_| {}),
            on_start_over: Callback::new(|_| {}),
        }
    }

    pub fn progress(mut self, progress: u32) -> Self {
        self.progress = progress;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_generate(mut self, on_generate: impl Fn(()) + 'static) -> Self {
        self.on_generate = Callback::new(on_generate);
        self
    }

    pub fn on_start_over(mut self, on_start_over: impl Fn(()) + 'static) -> Self {
        self.on_start_over = Callback::new(on_start_over);
        self
    }
}

impl RenderOnce for GenerateBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            phase,
            progress,
            is_pressed,
            on_generate,
            on_start_over,
            ..
        } = self;

        let label_key = label_key_of(phase);
        let is_generating = phase == Phase::Generating;
        let is_done = phase == Phase::Done;
        let fill = fill_of(phase, progress);
        let looks = cn([generate_look(), pressed_solid_of(is_pressed)]);
        let label = Drawing::new({
            let label_key = label_key.clone();
            move || label_of(label_key, progress)
        });
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(
                Button::new()
                    .look(looks)
                    .r#type("button")
                    .size(ButtonSize::Lg)
                    .disabled(is_generating)
                    .focusable_when_disabled(true)
                    .on_click(move |_| on_generate.call(()))
                    .child(
                        div()
                            .look(cn([fill, fill_look()]))
                            .data("aria-hidden", true),
                    )
                    .child(
                        Swap::new()
                            .look(Look::new().relative())
                            .swap_key(label_key.key())
                            .content(move || label.clone()),
                    ),
            )
            .when(is_done, |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Lg)
                        .on_click(move |_| on_start_over.call(()))
                        .child("Start over"),
                )
            })
    }
}

use ndekoui_gpui::html;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

use super::weekly_figures::{duration_parts_of, format_duration};

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

pub struct DurationFigure {
    key: Key,
    minutes: u32,
    look: Look,
}

component!(DurationFigure);
ndekoui_gpui::default_new!(DurationFigure);

#[allow(dead_code)]
impl DurationFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            minutes: 0,
            look: Look::new(),
        }
    }

    pub fn minutes(mut self, minutes: u32) -> Self {
        self.minutes = minutes;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for DurationFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { minutes, look, .. } = self;

        let parts = duration_parts_of(minutes);
        let hours = f64::from(parts.hours);
        let rest = f64::from(parts.minutes);
        let text = format_duration(minutes);
        let looks = cn([
            Look::new()
                .flex()
                .items_baseline()
                .whitespace_nowrap()
                .tabular(),
            look,
        ]);
        div()
            .look(looks)
            .child(div().look(Look::new().sr_only()).child(text))
            .child(
                html::inline()
                    .look(Look::new())
                    .data("aria-hidden", true)
                    .child(MotionNumber::new().value(hours).suffix("h"))
                    .child(" ")
                    .child(
                        MotionNumber::new()
                            .value(rest)
                            .format(TWO_DIGITS)
                            .suffix("m"),
                    ),
            )
    }
}

use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

const THOUSANDS: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

pub struct TokenCount {
    key: Key,
    tokens: f64,
    look: Option<Look>,
}

component!(TokenCount);
ndekoui_gpui::default_new!(TokenCount);

#[allow(dead_code)]
impl TokenCount {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tokens: 0.0,
            look: None,
        }
    }

    pub fn tokens(mut self, tokens: f64) -> Self {
        self.tokens = tokens;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TokenCount {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tokens, look, .. } = self;

        let thousands = tokens / 1000.0;
        MotionNumber::new()
            .look(look.unwrap_or_default())
            .value(thousands)
            .format(THOUSANDS)
            .suffix("k")
    }
}

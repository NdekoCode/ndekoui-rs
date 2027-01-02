use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

const SMALL_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const LARGE_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

pub fn cost_format_of(usd: f64) -> NumberFormatOptions {
    if usd < 1.0 {
        return SMALL_COST;
    }
    LARGE_COST
}

pub struct CostFigure {
    key: Key,
    usd: f64,
    look: Option<Look>,
}

component!(CostFigure);
ndekoui_gpui::default_new!(CostFigure);

#[allow(dead_code)]
impl CostFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            usd: 0.0,
            look: None,
        }
    }

    pub fn usd(mut self, usd: f64) -> Self {
        self.usd = usd;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CostFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { usd, look, .. } = self;

        let format = cost_format_of(usd);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().tabular(), caller_looks]);
        MotionNumber::new().look(looks).value(usd).format(format)
    }
}

use ndekoui_gpui::motion::{SpringOptions, use_spring_value};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

fn formatter() -> NumberFormat {
    let options = NumberFormatOptions::default();
    let formatter = NumberFormat::new(NumberLocale::default(), &options);
    formatter.unwrap_or_else(|error| panic!("the default number format is invalid: {error}"))
}

fn rounded(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

pub struct AnimatedNumber {
    key: Key,
    value: f64,
    look: Look,
    spring_options: SpringOptions,
}

component!(AnimatedNumber);
ndekoui_gpui::default_new!(AnimatedNumber);

impl AnimatedNumber {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0.0,
            look: Look::new(),
            spring_options: SpringOptions::default(),
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn spring_options(mut self, spring_options: SpringOptions) -> Self {
        self.spring_options = spring_options;
        self
    }
}

impl RenderOnce for AnimatedNumber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let current = use_spring_value(
            window,
            cx,
            self.value,
            self.spring_options,
            should_reduce_motion,
        );
        let whole = rounded(current.get());
        let display = formatter().format(whole);
        let look = Look::new().tabular();
        div().look(cn([look, self.look])).child(display)
    }
}

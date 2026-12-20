use dioxus::prelude::*;
use ndekoui_dioxus::motion::{SpringOptions, use_spring_value};
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

fn formatter() -> NumberFormat {
    let options = NumberFormatOptions::default();
    let formatter = NumberFormat::new(NumberLocale::default(), &options);
    formatter.unwrap_or_else(|error| panic!("the default number format is invalid: {error}"))
}

/// `Math.round`: a half goes up.
fn rounded(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

/// A number that counts to each new value on a spring, in whole numbers.
/// Under reduced motion it shows the new value at once.
#[component]
pub fn AnimatedNumber(
    /// The number to show.
    value: f64,
    #[props(into)] class: Option<String>,
    /// The spring the number counts on: its duration, in seconds, and its
    /// bounce, or its physics.
    #[props(default)]
    spring_options: SpringOptions,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let current = use_spring_value(value, spring_options, reduce);
    let whole = rounded(current());
    let display = formatter().format(whole);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["tabular-nums", &caller_class]);

    rsx! {
        span { class: root_class, "{display}" }
    }
}

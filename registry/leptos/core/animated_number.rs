use leptos::prelude::*;
use ndekoui_leptos::motion::{SpringOptions, use_spring_value};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
    #[prop(into)]
    value: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The spring the number counts on: its duration, in seconds, and its
    /// bounce, or its physics.
    #[prop(optional)]
    spring_options: SpringOptions,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let current = use_spring_value(value, spring_options, should_reduce_motion);
    let whole = Memo::new(move |_| rounded(current.get()));
    let formatter = StoredValue::new(formatter());
    let display = move || formatter.with_value(|formatter| formatter.format(whole.get()));
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["tabular-nums", &caller_class])
    };

    view! { <span class=root_class>{display}</span> }
}

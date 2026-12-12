use leptos::prelude::*;
use ndekoui_leptos::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

const THOUSANDS: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

/// A count of tokens in thousands, "12.4k", whose digits roll as it
/// changes.
#[component]
pub fn TokenCount(
    #[prop(into)] tokens: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let thousands = Signal::derive(move || tokens.get() / 1000.0);
    view! { <MotionNumber value=thousands format=THOUSANDS suffix="k" class=class /> }
}

//! `app/docs/spinning-text/spinning-text-custom-transition.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, Transition};

use crate::components::core::spinning_text::SpinningText;

const TURN: Transition = Transition::tween(6.0, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

#[component]
pub fn SpinningTextCustomTransition() -> impl IntoView {
    view! {
        <SpinningText text=" •  • " radius=7.0 font_size=1.0 transition=TURN class="text-foreground font-mono" />
    }
}

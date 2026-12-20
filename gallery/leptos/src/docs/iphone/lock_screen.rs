//! The lock screen of the iPhone examples, as
//! `app/docs/iphone/lock-screen.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::cn;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockScreenTone {
    Light,
    Dark,
}

impl LockScreenTone {
    fn class(self) -> &'static str {
        match self {
            Self::Light => "text-white",
            Self::Dark => "text-black/75",
        }
    }
}

const SCREEN: &str =
    "flex flex-col items-center pt-[3cqw] transition-colors duration-200 select-none";

/// Sized in container units so the clock scales with the phone, which is a
/// size container.
#[component]
pub fn IphoneLockScreen(#[prop(into)] tone: Signal<LockScreenTone>) -> impl IntoView {
    let classes = move || {
        let tone_class = tone.get().class();
        cn(&[SCREEN, tone_class])
    };

    view! {
        <div class=classes>
            <span class="text-[4.6cqw] font-semibold">"Thursday 5 November"</span>
            <span class="text-[22cqw] leading-none font-semibold tabular-nums">"9:41"</span>
        </div>
    }
}

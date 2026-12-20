//! The lock screen of the Android examples, as
//! `app/docs/android/lock-screen.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
    "flex flex-col items-center gap-[3cqw] pt-[8cqw] transition-colors duration-200 select-none";

/// Sized in container units so the clock scales with the phone, which is a
/// size container.
#[component]
pub fn AndroidLockScreen(tone: LockScreenTone) -> Element {
    let classes = cn(&[SCREEN, tone.class()]);

    rsx! {
        div { class: classes,
            span { class: "flex flex-col items-center text-[27cqw] leading-[0.92] font-semibold tabular-nums",
                span { "09" }
                span { "41" }
            }
            span { class: "text-[4cqw] font-medium", "Thu 5 Nov" }
        }
    }
}

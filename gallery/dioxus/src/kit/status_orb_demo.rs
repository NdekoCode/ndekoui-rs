//! The status orb demo, as `app/kit/_demos/feedback-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const TONES: [StatusOrbTone; 5] = [
    StatusOrbTone::Success,
    StatusOrbTone::Error,
    StatusOrbTone::Warning,
    StatusOrbTone::Info,
    StatusOrbTone::Loading,
];

/// Five tones at both sizes.
#[component]
pub fn StatusOrbDemo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-6",
            div { class: "flex items-center gap-4",
                for tone in TONES {
                    StatusOrb { key: "{tone:?}", tone }
                }
            }
            div { class: "flex items-center gap-3",
                for tone in TONES {
                    StatusOrb { key: "{tone:?}", tone, size: StatusOrbSize::Sm }
                }
            }
        }
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        StatusOrbDemo {}
    }
}

use dioxus::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const TONES: [StatusOrbTone; 5] = [
    StatusOrbTone::Success,
    StatusOrbTone::Error,
    StatusOrbTone::Warning,
    StatusOrbTone::Info,
    StatusOrbTone::Loading,
];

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

pub fn render() -> Element {
    rsx! {
        StatusOrbDemo {}
    }
}

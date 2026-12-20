//! `app/docs/text-3d-flip/text-3d-flip-button.tsx` of ndekoui.

use crate::components::core::text_3d_flip::{
    Text3DFlip, Text3DFlipDirection, Text3DFlipStaggerFrom,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use dioxus::prelude::*;

#[component]
pub fn Text3DFlipButton() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-3",
            Button { size: ButtonSize::Lg,
                Text3DFlip {
                    text: "Book a walkthrough",
                    stagger_from: Text3DFlipStaggerFrom::Center,
                    stagger: 0.025,
                }
            }
            Button { size: ButtonSize::Lg, variant: ButtonVariant::Outline,
                Text3DFlip {
                    text: "Read the guide",
                    direction: Text3DFlipDirection::Right,
                    stagger: 0.02,
                }
            }
        }
    }
}

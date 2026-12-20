//! The finishes of ndekoui's iPhone page, as
//! `app/docs/iphone/iphone-finishes.tsx` draws them, side by side.

use dioxus::prelude::*;

use crate::components::core::iphone::{Iphone, IphoneFinish, IphoneStatusBar};

struct FinishOption {
    finish: IphoneFinish,
    label: &'static str,
    src: &'static str,
}

const FINISHES: [FinishOption; 3] = [
    FinishOption {
        finish: IphoneFinish::Natural,
        label: "Natural titanium",
        src: "/images/scenes/scene-03.svg",
    },
    FinishOption {
        finish: IphoneFinish::Black,
        label: "Black titanium",
        src: "/images/scenes/scene-04.svg",
    },
    FinishOption {
        finish: IphoneFinish::White,
        label: "White titanium",
        src: "/images/scenes/scene-06.svg",
    },
];

fn label_of(option: &FinishOption) -> String {
    let name = option.label.to_lowercase();
    format!("Phone in {name}")
}

#[component]
pub fn IphoneFinishes() -> Element {
    rsx! {
        div { class: "grid w-full max-w-2xl grid-cols-3 gap-4 px-4 py-10 sm:gap-8",
            for option in &FINISHES {
                div { key: "{option.label}", class: "flex flex-col items-center gap-3",
                    Iphone {
                        finish: option.finish,
                        image_src: option.src,
                        status_bar: IphoneStatusBar::Dark,
                        label: label_of(option),
                    }
                    span { class: "text-muted-foreground text-xs", {option.label} }
                }
            }
        }
    }
}

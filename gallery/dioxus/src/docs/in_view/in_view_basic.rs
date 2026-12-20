//! The paragraph of ndekoui's In View page, as
//! `app/docs/in-view/in-view-basic.tsx` draws it: a text that rises out of a
//! blur as it comes into view.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, InViewOptions, Target, Transition};

use crate::components::core::in_view::{InView, InViewVariants};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const RISE: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        y: Some(100.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
};

#[component]
pub fn InViewBasic() -> Element {
    let view_options = InViewOptions {
        margin: Some("0px 0px -200px 0px"),
        ..InViewOptions::default()
    };

    rsx! {
        div {
            class: "h-[350px] w-full overflow-auto",
            div {
                class: "text-muted-foreground py-12 text-center text-[13px]",
                "Scroll down"
            }
            div {
                class: "flex h-[500px] items-end justify-center px-4 pb-24",
                InView {
                    variants: RISE,
                    view_options,
                    transition: Transition::tween(0.3, EASE_OUT_STRONG),
                    div {
                        class: "max-w-96",
                        p {
                            class: "text-muted-foreground text-sm",
                            strong {
                                class: "text-foreground font-medium",
                                "Motion components for product teams."
                            }
                            " ndekoui ships the small movements that tell people the interface heard them: a press that gives, a label that becomes its next state, a panel that grows to fit. Copy a component and keep the code."
                        }
                    }
                }
            }
        }
    }
}

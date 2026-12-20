//! The three cards of ndekoui's In View page, as
//! `app/docs/in-view/in-view-basic-multiple.tsx` draws them: each one comes
//! into view in its own way.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, InViewOptions, Target, Transition};

use crate::components::core::in_view::{InView, InViewVariants};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const RISE: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        y: Some(30.0),
        scale: Some(0.95),
        blur: Some(4.0),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
};

const SLIDE: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        x: Some(100.0),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        x: Some(0.0),
        ..Target::NONE
    },
};

const SHRINK: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        scale: Some(1.5),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
};

#[component]
pub fn InViewBasicMultiple() -> Element {
    let transition = Transition::tween(0.3, EASE_OUT_STRONG);
    let view_options = InViewOptions {
        margin: Some("0px 0px -350px 0px"),
        ..InViewOptions::default()
    };

    rsx! {
        div {
            class: "h-[350px] w-full overflow-x-hidden overflow-y-auto",
            div {
                class: "text-muted-foreground mb-36 py-12 text-center text-[13px]",
                "Scroll down"
            }
            div {
                class: "flex h-[350px] items-end justify-center px-4 pb-24",
                InView {
                    variants: RISE,
                    transition,
                    view_options,
                    div {
                        class: "bg-foreground/[0.04] max-w-96 rounded-xl p-4",
                        p {
                            class: "text-muted-foreground text-[13px]",
                            strong {
                                class: "text-foreground font-medium",
                                "Athletics."
                            }
                            " Watch running, jumping and throwing events. Athletes compete in many different activities."
                        }
                    }
                }
            }
            div {
                class: "flex h-[350px] items-end justify-center px-4 pb-24",
                InView {
                    variants: SLIDE,
                    transition,
                    view_options,
                    div {
                        class: "bg-foreground max-w-96 rounded-xl p-4",
                        p {
                            class: "text-background/70 text-[13px]",
                            strong {
                                class: "text-background font-medium",
                                "Swimming."
                            }
                            " See swimmers race in water. They use different styles to swim fast and win medals."
                        }
                    }
                }
            }
            div {
                class: "flex h-[350px] items-end justify-center overflow-x-hidden px-4 pb-24",
                InView {
                    variants: SHRINK,
                    transition,
                    view_options,
                    div {
                        class: "bg-foreground/[0.04] max-w-96 rounded-xl p-4",
                        p {
                            class: "text-muted-foreground text-[13px]",
                            strong {
                                class: "text-foreground font-medium",
                                "Gymnastics."
                            }
                            " Gymnasts perform flips and jumps. They show strength and balance in their routines."
                        }
                    }
                }
            }
        }
    }
}

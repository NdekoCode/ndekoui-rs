//! A button that grows into a small form out of a blur.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, MorphOptions, Target, Transition, use_morph};

use crate::components::core::morphing_popover::{
    MorphingPopover, MorphingPopoverContent, MorphingPopoverTrigger, MorphingPopoverVariants,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

/// The label turns into the heading.
const LABEL: &str = "morphing-popover-custom-transition-variants-label";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const TRANSITION: Transition = Transition::tween(0.25, EASE_OUT_STRONG);

const BLURRED: Target = Target {
    opacity: Some(0.0),
    blur: Some(10.0),
    ..Target::NONE
};

const VARIANTS: MorphingPopoverVariants = MorphingPopoverVariants {
    initial: BLURRED,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLURRED,
};

#[component]
pub fn MorphingPopoverCustomTransitionVariants() -> Element {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::default());

    rsx! {
        MorphingPopover { variants: VARIANTS, transition: TRANSITION,
            MorphingPopoverTrigger {
                as_child: true,
                class: trigger_class,
                "data-slot": "button",
                TriggerLabel {}
            }
            MorphingPopoverContent { class: "w-80 p-4", Dimensions {} }
        }
    }
}

#[component]
fn TriggerLabel() -> Element {
    let label = use_morph(MorphOptions {
        keeps_size: true,
        ..MorphOptions::source(LABEL)
    });

    rsx! {
        span {
            "data-ndekoui-morph": label.mark(),
            onmounted: move |_| label.on_mounted(),
            class: "inline-block",
            "Open popover"
        }
    }
}

#[component]
fn Dimensions() -> Element {
    let heading = use_morph(MorphOptions {
        keeps_size: true,
        ..MorphOptions::layer(LABEL)
    });
    let take_focus = move |event: MountedEvent| async move {
        let _ = event.set_focus(true).await;
    };

    rsx! {
        div { class: "grid gap-4",
            div { class: "space-y-2",
                h4 {
                    "data-ndekoui-morph": heading.mark(),
                    onmounted: move |_| heading.on_mounted(),
                    class: "text-foreground text-sm leading-none font-medium",
                    "Dimensions"
                }
                p { class: "text-muted-foreground text-[13px]",
                    "Set the dimensions for the layer."
                }
            }
            div { class: "grid gap-2",
                div { class: "grid grid-cols-3 items-center gap-4",
                    Label { r#for: "width", "Width" }
                    Input {
                        id: "width",
                        default_value: "100%",
                        class: "col-span-2",
                        onmounted: take_focus,
                    }
                }
                div { class: "grid grid-cols-3 items-center gap-4",
                    Label { r#for: "maxWidth", "Max. width" }
                    Input { id: "maxWidth", default_value: "300px", class: "col-span-2" }
                }
                div { class: "grid grid-cols-3 items-center gap-4",
                    Label { r#for: "height", "Height" }
                    Input { id: "height", default_value: "25px", class: "col-span-2" }
                }
                div { class: "grid grid-cols-3 items-center gap-4",
                    Label { r#for: "maxHeight", "Max. height" }
                    Input { id: "maxHeight", default_value: "none", class: "col-span-2" }
                }
            }
        }
    }
}

//! A button that grows into a small form out of a blur.

use leptos::html::Input as InputTag;
use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, MorphOptions, Target, Transition, use_morph};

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
pub fn MorphingPopoverCustomTransitionVariants() -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::default());

    view! {
        <MorphingPopover variants=Signal::stored(VARIANTS) transition=Signal::stored(TRANSITION)>
            <MorphingPopoverTrigger as_child=true class=trigger_class attr:data-slot="button">
                <TriggerLabel />
            </MorphingPopoverTrigger>
            <MorphingPopoverContent class="w-80 p-4">
                <Dimensions />
            </MorphingPopoverContent>
        </MorphingPopover>
    }
}

#[component]
fn TriggerLabel() -> impl IntoView {
    let label = use_morph(MorphOptions {
        keeps_size: true,
        ..MorphOptions::source(LABEL)
    });

    view! { <span node_ref=label class="inline-block">"Open popover"</span> }
}

#[component]
fn Dimensions() -> impl IntoView {
    let heading = use_morph(MorphOptions {
        keeps_size: true,
        ..MorphOptions::layer(LABEL)
    });
    let width = NodeRef::<InputTag>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if let Some(width) = width.get() {
            let _ = width.focus();
        }
    });

    view! {
        <div class="grid gap-4">
            <div class="space-y-2">
                <h4 node_ref=heading class="text-foreground text-sm leading-none font-medium">
                    "Dimensions"
                </h4>
                <p class="text-muted-foreground text-[13px]">"Set the dimensions for the layer."</p>
            </div>
            <div class="grid gap-2">
                    <div class="grid grid-cols-3 items-center gap-4">
                        <Label attr:r#for="width">"Width"</Label>
                        <Input id="width" default_value="100%" class="col-span-2" node_ref=width />
                    </div>
                    <div class="grid grid-cols-3 items-center gap-4">
                        <Label attr:r#for="maxWidth">"Max. width"</Label>
                        <Input id="maxWidth" default_value="300px" class="col-span-2" />
                    </div>
                    <div class="grid grid-cols-3 items-center gap-4">
                        <Label attr:r#for="height">"Height"</Label>
                        <Input id="height" default_value="25px" class="col-span-2" />
                    </div>
                    <div class="grid grid-cols-3 items-center gap-4">
                        <Label attr:r#for="maxHeight">"Max. height"</Label>
                        <Input id="maxHeight" default_value="none" class="col-span-2" />
                    </div>
            </div>
        </div>
    }
}

//! A lamp's card that grows into its story.

use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;
use ndekoui_leptos::motion::{Target, Transition};

use crate::components::core::morphing_dialog::{
    MorphingDialog, MorphingDialogClose, MorphingDialogContainer, MorphingDialogContent,
    MorphingDialogDescription, MorphingDialogImage, MorphingDialogSubtitle, MorphingDialogTitle,
    MorphingDialogTrigger, MorphingDialogVariants,
};

const LAMP_ALT: &str =
    "The Halden desk lamp drawn in flat shapes: a round base, two arms and a cone shade.";

/// The lamp, as an encoded SVG.
const LAMP_IMAGE: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D'http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg'%20viewBox%3D'0%200%20540%20360'%3E%3Crect%20width%3D'540'%20height%3D'360'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.1'%2F%3E%3Crect%20x%3D'215'%20y%3D'292'%20width%3D'110'%20height%3D'14'%20rx%3D'7'%20fill%3D'hsl(239%2084%25%2067%25)'%2F%3E%3Cpath%20d%3D'M270%20292%20L222%20190%20L330%20112'%20fill%3D'none'%20stroke%3D'hsl(239%2084%25%2067%25)'%20stroke-width%3D'8'%20stroke-linecap%3D'round'%20stroke-linejoin%3D'round'%2F%3E%3Ccircle%20cx%3D'222'%20cy%3D'190'%20r%3D'10'%20fill%3D'hsl(239%2084%25%2067%25)'%2F%3E%3Cpath%20d%3D'M314%20108%20L346%20108%20L374%20172%20L286%20172%20Z'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.85'%2F%3E%3C%2Fsvg%3E";

const TRANSITION: Transition = Transition::spring(0.25, 0.05);

const BELOW: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.8),
    y: Some(100.0),
    ..Target::NONE
};

const TEXT_VARIANTS: MorphingDialogVariants = MorphingDialogVariants {
    initial: BELOW,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: BELOW,
    transition: None,
    delay: 0.0,
    exit_transition: None,
};

#[component]
pub fn MorphingDialogBasicOne() -> impl IntoView {
    view! {
        <MorphingDialog transition=Signal::stored(TRANSITION)>
            <MorphingDialogTrigger
                style="border-radius:14px"
                class="hairline-ring ring-border bg-card flex max-w-[270px] flex-col overflow-hidden shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <MorphingDialogImage src=LAMP_IMAGE alt=LAMP_ALT class="h-48 w-full object-cover" />
                <div class="flex grow flex-row items-end justify-between px-3 py-2">
                    <div class="text-left">
                        <MorphingDialogTitle class="text-foreground text-sm font-medium">
                            "Halden"
                        </MorphingDialogTitle>
                        <MorphingDialogSubtitle class="text-muted-foreground text-xs">
                            "Atelier Ombre"
                        </MorphingDialogSubtitle>
                    </div>
                    <span
                        aria-hidden="true"
                        class="bg-foreground/[0.05] text-muted-foreground ml-1 grid size-6 shrink-0 place-items-center rounded-md"
                    >
                        <PlusIcon class="size-3" />
                    </span>
                </div>
            </MorphingDialogTrigger>
            <MorphingDialogContainer>
                <MorphingDialogContent
                    style="border-radius:18px"
                    class="hairline-ring ring-border bg-card pointer-events-auto relative flex h-auto w-full flex-col overflow-hidden shadow-xl shadow-black/8 sm:w-[500px]"
                >
                    <MorphingDialogImage src=LAMP_IMAGE alt=LAMP_ALT class="h-full w-full" />
                    <div class="p-6">
                        <MorphingDialogTitle class="text-foreground text-lg font-semibold">
                            "Halden"
                        </MorphingDialogTitle>
                        <MorphingDialogSubtitle class="text-muted-foreground text-sm">
                            "Atelier Ombre"
                        </MorphingDialogSubtitle>
                        <MorphingDialogDescription
                            disable_layout_animation=true
                            variants=Signal::stored(TEXT_VARIANTS)
                        >
                            <p class="text-muted-foreground mt-2 text-sm">
                                "Halden is a desk lamp with two jointed arms and a cone shade that turns a full circle. It leans over a keyboard or folds flat against a shelf."
                            </p>
                            <p class="text-muted-foreground mt-2 text-sm">
                                "Atelier Ombre makes each one by hand in a small workshop in Lyon, from powder-coated steel and a solid oak base."
                            </p>
                            <a
                                class="text-primary-ink mt-2 inline-flex text-sm underline-offset-4 hover:underline"
                                href="#"
                            >
                                "Read the care guide"
                            </a>
                        </MorphingDialogDescription>
                    </div>
                    <MorphingDialogClose class="text-foreground" />
                </MorphingDialogContent>
            </MorphingDialogContainer>
        </MorphingDialog>
    }
}

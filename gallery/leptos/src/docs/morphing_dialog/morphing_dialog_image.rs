//! A poster that grows to fill the screen.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{CubicBezier, Target, Transition};

use crate::components::core::morphing_dialog::{
    MorphingDialog, MorphingDialogClose, MorphingDialogContainer, MorphingDialogContent,
    MorphingDialogImage, MorphingDialogTrigger, MorphingDialogVariants,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const EASE_IN_OUT_STRONG: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const TRANSITION: Transition = Transition::tween(0.3, EASE_IN_OUT_STRONG);

const POSTER_ALT: &str = "Poster for the Harbor Lane night market, drawn as a moon, a pier and three stalls in flat shapes.";

/// The poster, as an encoded SVG.
const POSTER_IMAGE: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D'http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg'%20width%3D'400'%20height%3D'500'%20viewBox%3D'0%200%20400%20500'%3E%3Crect%20width%3D'400'%20height%3D'500'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.12'%2F%3E%3Ccircle%20cx%3D'290'%20cy%3D'120'%20r%3D'56'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.9'%2F%3E%3Crect%20x%3D'0'%20y%3D'330'%20width%3D'400'%20height%3D'170'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.22'%2F%3E%3Crect%20x%3D'40'%20y%3D'300'%20width%3D'320'%20height%3D'16'%20rx%3D'8'%20fill%3D'hsl(239%2084%25%2067%25)'%2F%3E%3Crect%20x%3D'64'%20y%3D'250'%20width%3D'64'%20height%3D'50'%20rx%3D'6'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.6'%2F%3E%3Crect%20x%3D'168'%20y%3D'236'%20width%3D'64'%20height%3D'64'%20rx%3D'6'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.75'%2F%3E%3Crect%20x%3D'272'%20y%3D'256'%20width%3D'64'%20height%3D'44'%20rx%3D'6'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.6'%2F%3E%3Crect%20x%3D'40'%20y%3D'400'%20width%3D'180'%20height%3D'14'%20rx%3D'7'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.7'%2F%3E%3Crect%20x%3D'40'%20y%3D'428'%20width%3D'120'%20height%3D'10'%20rx%3D'5'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.45'%2F%3E%3C%2Fsvg%3E";

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// The button comes once the poster is in place, and goes at once.
const CLOSE_VARIANTS: MorphingDialogVariants = MorphingDialogVariants {
    initial: HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: HIDDEN,
    transition: Some(Transition::tween(
        0.1,
        CubicBezier::new(0.42, 0.0, 0.58, 1.0),
    )),
    delay: 0.3,
    exit_transition: Some(Transition::Instant),
};

#[component]
pub fn MorphingDialogBasicImage() -> impl IntoView {
    let close_button = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let close_class = StoredValue::new(cn(&[&close_button, "fixed top-6 right-6"]));

    view! {
        <MorphingDialog transition=Signal::stored(TRANSITION)>
            <MorphingDialogTrigger>
                <MorphingDialogImage src=POSTER_IMAGE alt=POSTER_ALT class="max-w-xs rounded-lg" />
            </MorphingDialogTrigger>
            <MorphingDialogContainer>
                <MorphingDialogContent class="relative">
                    <MorphingDialogImage
                        src=POSTER_IMAGE
                        alt=POSTER_ALT
                        class="h-auto w-full max-w-[90vw] rounded-lg object-cover lg:h-[90vh]"
                    />
                </MorphingDialogContent>
                <MorphingDialogClose
                    class=close_class.get_value()
                    variants=Signal::stored(CLOSE_VARIANTS)
                >
                    <XIcon />
                </MorphingDialogClose>
            </MorphingDialogContainer>
        </MorphingDialog>
    }
}

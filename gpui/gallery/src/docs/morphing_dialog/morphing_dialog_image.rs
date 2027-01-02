use std::sync::Arc;

use gpui::{Image, ImageFormat};
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{CubicBezier, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::morphing_dialog::{
    MorphingDialog, MorphingDialogClose, MorphingDialogContainer, MorphingDialogContent,
    MorphingDialogImage, MorphingDialogTrigger, MorphingDialogVariants,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const EASE_IN_OUT_STRONG: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const TRANSITION: Transition = Transition::tween(0.3, EASE_IN_OUT_STRONG);

const POSTER_ALT: &str = "Poster for the Harbor Lane night market, drawn as a moon, a pier and three stalls in flat shapes.";

const POSTER_RATIO: f32 = 400.0 / 500.0;

const POSTER_DRAWING: &str = r##"<svg xmlns='http://www.w3.org/2000/svg' width='400' height='500' viewBox='0 0 400 500'>
  <rect width='400' height='500' fill='#6467f2' fill-opacity='0.12'/>
  <circle cx='290' cy='120' r='56' fill='#6467f2' fill-opacity='0.9'/>
  <rect x='0' y='330' width='400' height='170' fill='#6467f2' fill-opacity='0.22'/>
  <rect x='40' y='300' width='320' height='16' rx='8' fill='#6467f2'/>
  <rect x='64' y='250' width='64' height='50' rx='6' fill='#6467f2' fill-opacity='0.6'/>
  <rect x='168' y='236' width='64' height='64' rx='6' fill='#6467f2' fill-opacity='0.75'/>
  <rect x='272' y='256' width='64' height='44' rx='6' fill='#6467f2' fill-opacity='0.6'/>
  <rect x='40' y='400' width='180' height='14' rx='7' fill='#6467f2' fill-opacity='0.7'/>
  <rect x='40' y='428' width='120' height='10' rx='5' fill='#6467f2' fill-opacity='0.45'/>
</svg>"##;

fn poster_image() -> Arc<Image> {
    let bytes = POSTER_DRAWING.as_bytes().to_vec();
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes))
}

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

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

pub struct MorphingDialogBasicImage {
    key: Key,
}

component!(MorphingDialogBasicImage);
ndekoui_gpui::default_new!(MorphingDialogBasicImage);

#[allow(dead_code)]
impl MorphingDialogBasicImage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MorphingDialogBasicImage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let close_button = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        let close_look = cn([close_button, Look::new().fixed().top_6().right_6()]);

        MorphingDialog::new()
            .transition(TRANSITION)
            .child(
                MorphingDialogTrigger::new().child(
                    MorphingDialogImage::new()
                        .look(
                            Look::new()
                                .w_80()
                                .max_w_full()
                                .aspect_ratio(POSTER_RATIO)
                                .rounded(theme().radius_lg),
                        )
                        .drawn(poster_image())
                        .alt(POSTER_ALT),
                ),
            )
            .child(
                MorphingDialogContainer::new()
                    .child(
                        MorphingDialogContent::new()
                            .look(Look::new().relative())
                            .child(
                                MorphingDialogImage::new()
                                    .look(
                                        Look::new()
                                            .w(px(400.0))
                                            .aspect_ratio(POSTER_RATIO)
                                            .max_w(vw(90.0))
                                            .rounded(theme().radius_lg)
                                            .object_fit(ObjectFit::Cover)
                                            .lg(|look| look.h(vh(90.0)).w(vh(90.0 * POSTER_RATIO))),
                                    )
                                    .drawn(poster_image())
                                    .alt(POSTER_ALT),
                            ),
                    )
                    .child(
                        MorphingDialogClose::new()
                            .look(close_look)
                            .variants(CLOSE_VARIANTS)
                            .child(XIcon::new()),
                    ),
            )
    }
}

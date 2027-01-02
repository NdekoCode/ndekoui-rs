use std::sync::Arc;

use gpui::{Image, ImageFormat};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::morphing_dialog::{
    MorphingDialog, MorphingDialogClose, MorphingDialogContainer, MorphingDialogContent,
    MorphingDialogDescription, MorphingDialogImage, MorphingDialogSubtitle, MorphingDialogTitle,
    MorphingDialogTrigger, MorphingDialogVariants,
};

const LAMP_ALT: &str =
    "The Halden desk lamp drawn in flat shapes: a round base, two arms and a cone shade.";

const LAMP_DRAWING: &str = r##"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 540 360'>
  <rect width='540' height='360' fill='#6467f2' fill-opacity='0.1'/>
  <rect x='215' y='292' width='110' height='14' rx='7' fill='#6467f2'/>
  <path d='M270 292 L222 190 L330 112' fill='none' stroke='#6467f2' stroke-width='8' stroke-linecap='round' stroke-linejoin='round'/>
  <circle cx='222' cy='190' r='10' fill='#6467f2'/>
  <path d='M314 108 L346 108 L374 172 L286 172 Z' fill='#6467f2' fill-opacity='0.85'/>
</svg>"##;

fn lamp_image() -> Arc<Image> {
    let bytes = LAMP_DRAWING.as_bytes().to_vec();
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes))
}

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

pub struct MorphingDialogBasicOne {
    key: Key,
}

component!(MorphingDialogBasicOne);
ndekoui_gpui::default_new!(MorphingDialogBasicOne);

#[allow(dead_code)]
impl MorphingDialogBasicOne {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MorphingDialogBasicOne {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        MorphingDialog::new()
            .transition(TRANSITION)
            .child(
                MorphingDialogTrigger::new()
                    .look(
                        cn([
                            Look::new().rounded(px(14.0)),
                            Look::new()
                                .ring(theme().hairline, theme().border)
                                .bg(theme().card)
                                .flex()
                                .max_w(px(270.0))
                                .flex_col()
                                .overflow_hidden()
                                .shadow_css(
                                    &[
                                        BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                            .blur_radius(px(2.0)),
                                    ],
                                ),
                        ]),
                    )
                    .child(
                        MorphingDialogImage::new()
                            .look(
                                Look::new().h_48().w_full().object_fit(ObjectFit::Cover),
                            )
                            .drawn(lamp_image())
                            .alt(LAMP_ALT),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_grow_1()
                                    .flex_row()
                                    .items_end()
                                    .justify_between()
                                    .px_3()
                                    .py_2(),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_left())
                                    .child(
                                        MorphingDialogTitle::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Halden"),
                                    )
                                    .child(
                                        MorphingDialogSubtitle::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Atelier Ombre"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.05))
                                            .text_color(theme().muted_foreground)
                                            .ml_1()
                                            .size_6()
                                            .flex_shrink_0()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    )
                                    .child(PlusIcon::new().look(Look::new().size_3())),
                            ),
                    ),
            )
            .child(
                MorphingDialogContainer::new()
                    .child(
                        MorphingDialogContent::new()
                            .look(
                                cn([
                                    Look::new().rounded(px(18.0)),
                                    Look::new()
                                        .ring(theme().hairline, theme().border)
                                        .bg(theme().card)
                                        .relative()
                                        .flex()
                                        .h_auto()
                                        .w_full()
                                        .flex_col()
                                        .overflow_hidden()
                                        .shadow_css(
                                            &[
                                                BoxShadow::new(px(0.0), px(20.0), black().opacity(0.08))
                                                    .blur_radius(px(25.0))
                                                    .spread_radius(px(-5.0)),
                                                BoxShadow::new(px(0.0), px(8.0), black().opacity(0.08))
                                                    .blur_radius(px(10.0))
                                                    .spread_radius(px(-6.0)),
                                            ],
                                        )
                                        .sm(|look| look.w(px(500.0))),
                                ]),
                            )
                            .child(
                                MorphingDialogImage::new()
                                    .look(Look::new().h_full().w_full())
                                    .drawn(lamp_image())
                                    .alt(LAMP_ALT),
                            )
                            .child(
                                div()
                                    .look(Look::new().p_6())
                                    .child(
                                        MorphingDialogTitle::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Halden"),
                                    )
                                    .child(
                                        MorphingDialogSubtitle::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child("Atelier Ombre"),
                                    )
                                    .child(
                                        MorphingDialogDescription::new()
                                            .disable_layout_animation(true)
                                            .variants(TEXT_VARIANTS)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .mt_2()
                                                            .text_sm()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .child(
                                                        "Halden is a desk lamp with two jointed arms and a cone shade that turns a full circle. It leans over a keyboard or folds flat against a shelf.",
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .mt_2()
                                                            .text_sm()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .child(
                                                        "Atelier Ombre makes each one by hand in a small workshop in Lyon, from powder-coated steel and a solid oak base.",
                                                    ),
                                            )
                                            .child(
                                                html::anchor()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().primary_ink)
                                                            .mt_2()
                                                            .flex()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .hover(|look| look.underline()),
                                                    )
                                                    .href("#")
                                                    .child("Read the care guide"),
                                            ),
                                    ),
                            )
                            .child(
                                MorphingDialogClose::new()
                                    .look(Look::new().text_color(theme().foreground)),
                            ),
                    ),
            )
    }
}

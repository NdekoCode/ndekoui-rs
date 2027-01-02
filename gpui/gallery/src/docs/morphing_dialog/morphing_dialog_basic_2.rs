use std::sync::Arc;

use gpui::{Image, ImageFormat};
use ndekoui_gpui::motion::{SpringOptions, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::morphing_dialog::{
    MorphingDialog, MorphingDialogClose, MorphingDialogContainer, MorphingDialogContent,
    MorphingDialogImage, MorphingDialogSubtitle, MorphingDialogTitle, MorphingDialogTrigger,
};
use crate::components::ui::scroll_area::ScrollArea;

const COVER_ALT: &str =
    "Cover of The Quiet Mile: a round sun above two title bars, in flat shapes.";

const COVER_DRAWING: &str = r##"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 300'>
  <rect width='200' height='300' fill='#6467f2' fill-opacity='0.14'/>
  <circle cx='100' cy='118' r='42' fill='#6467f2'/>
  <rect x='40' y='206' width='120' height='12' rx='6' fill='#6467f2' fill-opacity='0.8'/>
  <rect x='60' y='230' width='80' height='8' rx='4' fill='#6467f2' fill-opacity='0.5'/>
</svg>"##;

/// The top of the cover, as a square.
fn thumbnail_image() -> Arc<Image> {
    let drawing = COVER_DRAWING.replace("viewBox='0 0 200 300'", "viewBox='0 0 200 200'");
    Arc::new(Image::from_bytes(ImageFormat::Svg, drawing.into_bytes()))
}

fn cover_image() -> Arc<Image> {
    let bytes = COVER_DRAWING.as_bytes().to_vec();
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes))
}

const TRANSITION: Transition = Transition::Spring(SpringOptions::physical(200.0, 24.0, 1.0));

pub struct MorphingDialogBasicTwo {
    key: Key,
}

component!(MorphingDialogBasicTwo);
ndekoui_gpui::default_new!(MorphingDialogBasicTwo);

#[allow(dead_code)]
impl MorphingDialogBasicTwo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MorphingDialogBasicTwo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        MorphingDialog::new()
            .transition(TRANSITION)
            .child(
                MorphingDialogTrigger::new()
                    .look(cn([
                        Look::new().rounded(px(10.0)),
                        Look::new()
                            .ring(theme().hairline, theme().border)
                            .bg(theme().card)
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    ]))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_x_3().p_3())
                            .child(
                                MorphingDialogImage::new()
                                    .look(cn([
                                        Look::new().h_8().w_8().object_fit(ObjectFit::Cover),
                                        Look::new().rounded(px(6.0)),
                                    ]))
                                    .drawn(thumbnail_image())
                                    .alt(COVER_ALT),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_start()
                                            .justify_center()
                                            .gap_y_0(),
                                    )
                                    .child(
                                        MorphingDialogTitle::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_size(px(10.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .sm(|look| {
                                                        look.text_xs().line_height(rems(1.0))
                                                    }),
                                            )
                                            .child("The Quiet Mile"),
                                    )
                                    .child(
                                        MorphingDialogSubtitle::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(10.0))
                                                    .sm(|look| {
                                                        look.text_xs().line_height(rems(1.0))
                                                    }),
                                            )
                                            .child("Ama Mensah"),
                                    ),
                            ),
                    ),
            )
            .child(
                MorphingDialogContainer::new().child(
                    MorphingDialogContent::new()
                        .look(cn([
                            Look::new().rounded(px(18.0)),
                            Look::new()
                                .ring(theme().hairline, theme().border)
                                .bg(theme().card)
                                .relative()
                                .h_auto()
                                .w(px(500.0))
                                .max_w(vw(100.0))
                                .shadow_css(&[
                                    BoxShadow::new(px(0.0), px(20.0), black().opacity(0.08))
                                        .blur_radius(px(25.0))
                                        .spread_radius(px(-5.0)),
                                    BoxShadow::new(px(0.0), px(8.0), black().opacity(0.08))
                                        .blur_radius(px(10.0))
                                        .spread_radius(px(-6.0)),
                                ]),
                        ]))
                        .child(
                            ScrollArea::new()
                                .look(Look::new().h(vh(90.0)))
                                .child(Story::new()),
                        )
                        .child(
                            MorphingDialogClose::new()
                                .look(Look::new().text_color(theme().muted_foreground)),
                        ),
                ),
            )
    }
}

struct Story {
    key: Key,
}

component!(Story);

impl Story {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Story {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().p_6())
            .child(
                div()
                    .look(Look::new().flex().justify_center().py_10())
                    .child(
                        MorphingDialogImage::new()
                            .look(Look::new().h_auto().w(px(200.0)))
                            .drawn(cover_image())
                            .alt(COVER_ALT),
                    ),
            )
            .child(
                div()
                    .child(
                        MorphingDialogTitle::new()
                            .look(Look::new().text_color(theme().foreground))
                            .child("The Quiet Mile"),
                    )
                    .child(
                        MorphingDialogSubtitle::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_weight(FontWeight::LIGHT),
                            )
                            .child("Ama Mensah"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_4()
                                    .flex()
                                    .flex_col()
                                    .gap_y_3()
                                    .text_sm()
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .child(
                                        "Ama Mensah started running at thirty-four, the week she closed the bakery she had kept for nine years. She wanted one hour a day that belonged to nobody else, and a pair of shoes was the cheapest way to get it.",
                                    ),
                            )
                            .child(
                                div()
                                    .child(
                                        "The Quiet Mile follows the eighteen months between that first lap of the park and her first marathon in Accra. It is part training log, part notebook: the routes she kept, the injuries she ignored, the friends who joined her at six in the morning and the ones who stopped answering.",
                                    ),
                            )
                            .child(
                                div()
                                    .child(
                                        "It is a short, plain book about patience. Readers who have never run will find a story about starting over; runners will recognise every blister.",
                                    ),
                            ),
                    ),
            )
    }
}

use ndekoui_gpui::icons::FeatherIcon;
use ndekoui_gpui::motion::{CubicBezier, Target, Transition};
use ndekoui_gpui::paint::{path, vector};
use ndekoui_gpui::prelude::*;

use crate::components::core::cursor::{Cursor, CursorVariants};

const FADE_IN: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const SHRUNK: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.3),
    ..Target::NONE
};

const FULL: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const CURSOR_VARIANTS: CursorVariants = CursorVariants {
    initial: SHRUNK,
    animate: FULL,
    exit: SHRUNK,
};

fn mouse_icon() -> AnyElement {
    let theme = theme();
    let arrow = Look::new()
        .fill(theme.primary)
        .stroke(theme.primary_foreground)
        .stroke_width(px(2.0));
    let arrow = path("M21.993 14.425 2.549 2.935l4.444 23.108 4.653-10.002z")
        .look(arrow)
        .attribute("stroke-linecap", "square");
    // The web draws the arrow at its own size in a box of 24 px, which cuts it.
    let drawing = vector(26.0, 31.0)
        .look(Look::new().w(px(26.0)).h(px(31.0)).flex_none())
        .shape(arrow);
    div()
        .look(Look::new().size_6().overflow_hidden())
        .child(drawing)
        .into_any_element()
}

pub struct Cursor2 {
    key: Key,
}

component!(Cursor2);
ndekoui_gpui::default_new!(Cursor2);

#[allow(dead_code)]
impl Cursor2 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Cursor2 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(Look::new().py_12()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().card)
                        .ring(theme().hairline, theme().border)
                        .overflow_hidden()
                        .rounded(theme().radius_xl)
                        .p_2()
                        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                            .blur_radius(px(2.0))]),
                )
                .child(
                    Cursor::new()
                        .look(Look::new().top_4().left_12())
                        .attach_to_parent(true)
                        .variants(CURSOR_VARIANTS)
                        .transition(FADE_IN)
                        .child(
                            div().child(mouse_icon()).child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().primary)
                                            .text_color(theme().primary_foreground)
                                            .mt_1()
                                            .ml_4()
                                            .rounded(theme().radius_md)
                                            .px_2()
                                            .py_0p5()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap(),
                                    )
                                    .child("Ama Mensah"),
                            ),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().success.opacity(0.1))
                                .flex()
                                .h_40()
                                .w_32()
                                .flex_col()
                                .justify_between()
                                .rounded(theme().radius_lg)
                                .p_3(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .gem_plate(theme().success)
                                        .size_8()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_md),
                                )
                                .child(FeatherIcon::new().look(Look::new().size_4())),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Herb garden"),
                        ),
                ),
        )
    }
}

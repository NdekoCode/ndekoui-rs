use ndekoui_gpui::icons::CompassIcon;
use ndekoui_gpui::motion::{Length, SpringOptions, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::cursor::{Cursor, CursorVariants};

const OPEN_SPRING: Transition = Transition::spring(0.3, 0.1);

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.01),
    ..SpringOptions::NONE
};

const CLOSED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    scale: Some(0.3),
    ..Target::NONE
};

const OPEN: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const CURSOR_VARIANTS: CursorVariants = CursorVariants {
    initial: CLOSED,
    animate: OPEN,
    exit: CLOSED,
};

pub struct Cursor3 {
    key: Key,
}

component!(Cursor3);
ndekoui_gpui::default_new!(Cursor3);

#[allow(dead_code)]
impl Cursor3 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Cursor3 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().child(
            div()
                .look(
                    Look::new()
                        .relative()
                        .text_color(theme().foreground)
                        .p_4()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(
                    Cursor::new()
                        .look(Look::new().overflow_hidden())
                        .attach_to_parent(true)
                        .variants(CURSOR_VARIANTS)
                        .transition(OPEN_SPRING)
                        .spring_config(FOLLOW_SPRING)
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().info.opacity(0.1))
                                        .flex()
                                        .size_40()
                                        .flex_col()
                                        .justify_between()
                                        .rounded(theme().radius_lg)
                                        .p_3(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .gem_plate(theme().info)
                                                .size_8()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme().radius_md),
                                        )
                                        .child(CompassIcon::new().look(Look::new().size_4())),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().foreground)
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Vell Point"),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child("Lighthouse trail, 6 km"),
                                        ),
                                ),
                        ),
                )
                .child(div().child("Lighthouse at Vell Point")),
        )
    }
}

use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

pub struct Button23 {
    key: Key,
}

component!(Button23);
ndekoui_gpui::default_new!(Button23);

#[allow(dead_code)]
impl Button23 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button23 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let aria_label = menu_label_of(is_open());
        let toggle_menu = {
            let is_open = is_open.clone();
            move |_| is_open.toggle()
        };
        Button::new()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .on_click(toggle_menu)
            .aria_expanded(is_open())
            .aria_label(aria_label)
            .child(
                paint::vector(24.0, 24.0)
                    .look(cn([
                        Look::new().stroke_width(px(1.75)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                        Look::new().h(px(16.0)),
                        Look::new().w(px(16.0)),
                    ]))
                    .data("aria-hidden", true)
                    .shape(
                        paint::path("M4 12L20 12")
                            .look(
                                Look::new()
                                    .origin(0.5, 0.5)
                                    .translate_y(px(-7.0))
                                    .transition(Moves::MOVE, 300, Curve::OutStrong)
                                    .group_data("button", "aria-expanded", |look| {
                                        look.translate(px(0.0), px(0.0)).rotate(315.0)
                                    }),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path("M4 12H20")
                            .look(
                                Look::new()
                                    .origin(0.5, 0.5)
                                    .transition(Moves::MOVE, 300, Curve::OutStrong)
                                    .group_data("button", "aria-expanded", |look| {
                                        look.rotate(45.0)
                                    }),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path("M4 12H20")
                            .look(
                                Look::new()
                                    .origin(0.5, 0.5)
                                    .translate_y(px(7.0))
                                    .transition(Moves::MOVE, 300, Curve::OutStrong)
                                    .group_data("button", "aria-expanded", |look| {
                                        look.translate_y(px(0.0)).rotate(135.0)
                                    }),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    ),
            )
    }
}

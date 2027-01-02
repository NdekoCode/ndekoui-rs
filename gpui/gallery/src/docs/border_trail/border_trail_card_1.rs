use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::border_trail::BorderTrail;

const SKELETON_WIDTHS: [fn() -> Look; 5] = [
    || Look::new().w_4(),
    || Look::new().w_10(),
    || Look::new().w_12(),
    || Look::new().w_12(),
    || Look::new().w_12(),
];

fn trail_style_look() -> Look {
    Look::new().shadow_css(&[
        BoxShadow::new(px(0.0), px(0.0), theme().foreground.opacity(0.1))
            .blur_radius(px(32.0))
            .spread_radius(px(12.0)),
    ])
}

fn line_of(width: Look) -> AnyElement {
    let line_look = cn([
        Look::new()
            .bg(theme().foreground.opacity(0.15))
            .h_1()
            .rounded_full(),
        width,
    ]);
    div().look(line_look).into_any_element()
}

pub struct BorderTrailCard1 {
    key: Key,
}

component!(BorderTrailCard1);
ndekoui_gpui::default_new!(BorderTrailCard1);

#[allow(dead_code)]
impl BorderTrailCard1 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BorderTrailCard1 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .flex()
                    .h(px(200.0))
                    .w(px(300.0))
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_xl)
                    .px_5()
                    .py_2()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                BorderTrail::new()
                    .look(cn([
                        Look::new().bg(theme().foreground.opacity(0.4)),
                        trail_style_look(),
                    ]))
                    .size(100.0),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_full()
                            .animate(Animation::Pulse)
                            .flex_col()
                            .items_start()
                            .justify_center()
                            .gap_y_2(),
                    )
                    .role(Role::Status)
                    .aria_label("Loading the weekly report")
                    .children(SKELETON_WIDTHS.into_iter().map(|item| line_of(item()))),
            )
    }
}

use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::border_trail::BorderTrail;

pub struct BorderTrailTextarea {
    key: Key,
}

component!(BorderTrailTextarea);
ndekoui_gpui::default_new!(BorderTrailTextarea);

#[allow(dead_code)]
impl BorderTrailTextarea {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BorderTrailTextarea {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .text_color(theme().foreground)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .h(px(160.0))
                    .w(px(260.0))
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05))
                        .blur_radius(px(2.0))]),
            )
            .child(
                html::textarea()
                    .look(
                        Look::new()
                            .h_full()
                            .w_full()
                            .rounded(theme().radius_xl)
                            .bg(transparent_black())
                            .px_4()
                            .py_3()
                            .text_size(px(13.0))
                            .placeholder(|look| look.text_color(theme().muted_foreground)),
                    )
                    .aria_label("Reply")
                    .placeholder("Reply to Léa about the launch date"),
            )
            .child(
                BorderTrail::new()
                    .look(Look::new().gradient(
                        270.0,
                        &[
                            (theme().foreground.opacity(0.0), 0.0),
                            (theme().foreground.opacity(0.6), 0.5),
                            (theme().foreground.opacity(0.0), 1.0),
                        ],
                    ))
                    .size(120.0),
            )
    }
}

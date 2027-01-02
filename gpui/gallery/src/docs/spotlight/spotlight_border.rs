use ndekoui_gpui::paint::RadialGradient;
use ndekoui_gpui::prelude::*;

use crate::components::core::spotlight::Spotlight;

fn light() -> RadialGradient {
    let color = theme().foreground;
    RadialGradient::new([
        (color.opacity(0.6), 0.0),
        (color.opacity(0.4), 0.5),
        (color.opacity(0.2), 1.0),
    ])
}

pub struct SpotlightBorder {
    key: Key,
}

component!(SpotlightBorder);
ndekoui_gpui::default_new!(SpotlightBorder);

#[allow(dead_code)]
impl SpotlightBorder {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpotlightBorder {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.1))
                    .relative()
                    .aspect_ratio(16.0 / 9.0)
                    .h(px(200.0))
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .p_px(),
            )
            .child(
                Spotlight::new()
                    .look(Look::new().radial(light()).blur(px(64.0)))
                    .size(124.0),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().card)
                        .relative()
                        .h_full()
                        .w_full()
                        .rounded(theme().radius_xl),
                ),
            )
    }
}

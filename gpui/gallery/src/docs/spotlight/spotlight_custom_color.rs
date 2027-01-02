use ndekoui_gpui::paint::{Picture, RadialGradient, hex, picture};
use ndekoui_gpui::prelude::*;

use crate::components::core::spotlight::Spotlight;

fn light() -> RadialGradient {
    let color = theme().info;
    RadialGradient::new([
        (color.opacity(1.0), 0.0),
        (color.opacity(0.6), 0.5),
        (color.opacity(0.2), 1.0),
    ])
}

fn grid() -> Picture {
    picture(|size, _| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let card = hex(theme().card);
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><defs><pattern id="grid" width="8" height="8" patternUnits="userSpaceOnUse"><path d="M0 4H4M4 4V0M4 4H8M4 4V8" fill="none" stroke="{card}" stroke-opacity="0.3"/><rect x="3" y="3" width="2" height="2" fill="{card}" fill-opacity="0.25"/></pattern></defs><rect width="{width}" height="{height}" fill="url(#grid)"/></svg>"#
        )
    })
}

pub struct SpotlightCustomColor {
    key: Key,
}

component!(SpotlightCustomColor);
ndekoui_gpui::default_new!(SpotlightCustomColor);

#[allow(dead_code)]
impl SpotlightCustomColor {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpotlightCustomColor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .bg(theme().card)
                    .relative()
                    .aspect_ratio(16.0 / 9.0)
                    .h(px(200.0))
                    .rounded(theme().radius_xl),
            )
            .child(
                Spotlight::new()
                    .look(Look::new().radial(light()).blur(px(24.0)))
                    .size(64.0),
            )
            .child(div().look(Look::new().absolute().inset_0()).child(grid()))
    }
}

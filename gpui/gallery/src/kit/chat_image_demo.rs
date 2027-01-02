use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_image::Image;

const ILLUSTRATION_BASE64: &str = "PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnIHdpZHRoPSczMjAnIGhlaWdodD0nMzIwJyB2aWV3Qm94PScwIDAgMzIwIDMyMCc+PHJlY3Qgd2lkdGg9JzMyMCcgaGVpZ2h0PSczMjAnIGZpbGw9J3JnYig5OSwxMDIsMjQxKScgZmlsbC1vcGFjaXR5PScwLjEnLz48Y2lyY2xlIGN4PScyMjQnIGN5PScxMDQnIHI9JzQwJyBmaWxsPSdyZ2IoOTksMTAyLDI0MSknIGZpbGwtb3BhY2l0eT0nMC4zNScvPjxwYXRoIGQ9J00wIDIzNiBDNzAgMTcwIDE0MCAxNzAgMjEwIDIyNiBMMzIwIDE5NiBMMzIwIDMyMCBMMCAzMjAgWicgZmlsbD0ncmdiKDk5LDEwMiwyNDEpJyBmaWxsLW9wYWNpdHk9JzAuNDUnLz48cGF0aCBkPSdNMCAyNzYgQzkwIDIyNiAxOTAgMjM2IDMyMCAyNjQgTDMyMCAzMjAgTDAgMzIwIFonIGZpbGw9J3JnYig5OSwxMDIsMjQxKScgZmlsbC1vcGFjaXR5PScwLjg1Jy8+PC9zdmc+";

pub struct ImageDemo {
    key: Key,
}

component!(ImageDemo);
ndekoui_gpui::default_new!(ImageDemo);

#[allow(dead_code)]
impl ImageDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().grid().w_full().max_w_80().grid_cols(2).gap_3())
            .child(
                Image::new()
                    .look(Look::new().aspect_square().w_full())
                    .base64(ILLUSTRATION_BASE64)
                    .media_type("image/svg+xml")
                    .alt("Generated illustration of two hills under a pale sun"),
            )
            .child(
                Image::new()
                    .look(Look::new().w_full())
                    .alt("A second illustration, still generating"),
            )
    }
}

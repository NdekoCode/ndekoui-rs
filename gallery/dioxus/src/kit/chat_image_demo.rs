use dioxus::prelude::*;

use crate::components::ui::chat_image::Image;

const ILLUSTRATION_BASE64: &str = "PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnIHdpZHRoPSczMjAnIGhlaWdodD0nMzIwJyB2aWV3Qm94PScwIDAgMzIwIDMyMCc+PHJlY3Qgd2lkdGg9JzMyMCcgaGVpZ2h0PSczMjAnIGZpbGw9J3JnYig5OSwxMDIsMjQxKScgZmlsbC1vcGFjaXR5PScwLjEnLz48Y2lyY2xlIGN4PScyMjQnIGN5PScxMDQnIHI9JzQwJyBmaWxsPSdyZ2IoOTksMTAyLDI0MSknIGZpbGwtb3BhY2l0eT0nMC4zNScvPjxwYXRoIGQ9J00wIDIzNiBDNzAgMTcwIDE0MCAxNzAgMjEwIDIyNiBMMzIwIDE5NiBMMzIwIDMyMCBMMCAzMjAgWicgZmlsbD0ncmdiKDk5LDEwMiwyNDEpJyBmaWxsLW9wYWNpdHk9JzAuNDUnLz48cGF0aCBkPSdNMCAyNzYgQzkwIDIyNiAxOTAgMjM2IDMyMCAyNjQgTDMyMCAzMjAgTDAgMzIwIFonIGZpbGw9J3JnYig5OSwxMDIsMjQxKScgZmlsbC1vcGFjaXR5PScwLjg1Jy8+PC9zdmc+";

#[component]
pub fn ImageDemo() -> Element {
    rsx! {
        div { class: "grid w-full max-w-xs grid-cols-2 gap-3",
            Image {
                base64: ILLUSTRATION_BASE64,
                media_type: "image/svg+xml",
                alt: "Generated illustration of two hills under a pale sun",
                class: "aspect-square w-full",
            }
            Image {
                alt: "A second illustration, still generating",
                class: "w-full",
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        ImageDemo {}
    }
}

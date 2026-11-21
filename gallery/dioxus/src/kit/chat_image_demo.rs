//! The demo of `chat-image`, as `app/kit/_demos/chat-demos.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::chat_image::Image;

/// The demo's illustration, an SVG encoded as base64, as ndekoui's demo
/// encodes it:
///
/// ```text
/// <svg xmlns='http://www.w3.org/2000/svg' width='320' height='320' viewBox='0 0 320 320'>
/// <rect width='320' height='320' fill='rgb(99,102,241)' fill-opacity='0.1'/>
/// <circle cx='224' cy='104' r='40' fill='rgb(99,102,241)' fill-opacity='0.35'/>
/// <path d='M0 236 C70 170 140 170 210 226 L320 196 L320 320 L0 320 Z' fill='rgb(99,102,241)' fill-opacity='0.45'/>
/// <path d='M0 276 C90 226 190 236 320 264 L320 320 L0 320 Z' fill='rgb(99,102,241)' fill-opacity='0.85'/>
/// </svg>
/// ```
///
/// The lines join with nothing between them.
const ILLUSTRATION_BASE64: &str = "PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnIHdpZHRoPSczMjAnIGhlaWdodD0nMzIwJyB2aWV3Qm94PScwIDAgMzIwIDMyMCc+PHJlY3Qgd2lkdGg9JzMyMCcgaGVpZ2h0PSczMjAnIGZpbGw9J3JnYig5OSwxMDIsMjQxKScgZmlsbC1vcGFjaXR5PScwLjEnLz48Y2lyY2xlIGN4PScyMjQnIGN5PScxMDQnIHI9JzQwJyBmaWxsPSdyZ2IoOTksMTAyLDI0MSknIGZpbGwtb3BhY2l0eT0nMC4zNScvPjxwYXRoIGQ9J00wIDIzNiBDNzAgMTcwIDE0MCAxNzAgMjEwIDIyNiBMMzIwIDE5NiBMMzIwIDMyMCBMMCAzMjAgWicgZmlsbD0ncmdiKDk5LDEwMiwyNDEpJyBmaWxsLW9wYWNpdHk9JzAuNDUnLz48cGF0aCBkPSdNMCAyNzYgQzkwIDIyNiAxOTAgMjM2IDMyMCAyNjQgTDMyMCAzMjAgTDAgMzIwIFonIGZpbGw9J3JnYig5OSwxMDIsMjQxKScgZmlsbC1vcGFjaXR5PScwLjg1Jy8+PC9zdmc+";

/// A generated illustration next to one still generating.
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

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        ImageDemo {}
    }
}

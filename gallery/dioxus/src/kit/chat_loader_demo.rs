//! The demo of `chat-loader`, as `app/kit/_demos/chat-demos.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::chat_loader::{Loader, LoaderVariant};

/// Each look of the loader, with what screen readers hear.
#[component]
pub fn LoaderDemo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-6",
            div { class: "flex items-center gap-6",
                Loader { variant: LoaderVariant::Spinner, text: "Loading" }
                Loader { variant: LoaderVariant::Dots, text: "Waiting for a reply" }
                Loader { variant: LoaderVariant::Pulse, text: "Connecting" }
                Loader { variant: LoaderVariant::Bars, text: "Listening" }
            }
            Loader { variant: LoaderVariant::Text, text: "Thinking" }
        }
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        LoaderDemo {}
    }
}

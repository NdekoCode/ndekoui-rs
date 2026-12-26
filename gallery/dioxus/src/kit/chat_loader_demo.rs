use dioxus::prelude::*;

use crate::components::ui::chat_loader::{Loader, LoaderVariant};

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

pub fn render() -> Element {
    rsx! {
        LoaderDemo {}
    }
}

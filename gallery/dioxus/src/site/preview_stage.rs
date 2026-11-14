//! The stage an item stands on, as `app/_site/preview-stage.tsx` sets it: the
//! item is centred, and the stage scrolls sideways when the item is wider.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const STAGE: &str = "relative flex min-w-0 flex-col overflow-x-auto";

const CONTENT: &str = "flex w-full justify-center-safe";

#[component]
pub fn PreviewStage(#[props(into)] class: String, children: Element) -> Element {
    let stage_class = cn(&[STAGE, "justify-center", &class]);
    rsx! {
        div { class: "{stage_class}",
            div { class: CONTENT, {children} }
        }
    }
}

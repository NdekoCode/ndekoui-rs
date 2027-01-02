use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::framework_switch::{DRAWN_WITH, FrameworkMark, FrameworkSupport, use_chosen_framework};
use super::frameworks::Framework;
use super::preview::{Preview, list_note_of, preview_of};

const NOTE: &str = "text-muted-foreground";

pub fn use_preview(item_name: &str) -> Preview {
    let chosen = use_chosen_framework();
    preview_of(chosen(), DRAWN_WITH, item_name)
}

#[component]
pub fn PreviewNote(note: Option<String>, class: &'static str) -> Element {
    let Some(note) = note else {
        return rsx! {};
    };
    rsx! {
        p { class: cn(&[NOTE, class]), "{note}" }
    }
}

#[component]
pub fn ListSupport() -> Element {
    let chosen = use_chosen_framework();
    let Some(note) = list_note_of(chosen(), DRAWN_WITH) else {
        return rsx! {
            FrameworkSupport {}
        };
    };
    rsx! {
        p { class: "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
            FrameworkMark { framework: Framework::Gpui }
            "{note}"
        }
    }
}

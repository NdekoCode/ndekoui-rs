use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::framework_switch::{DRAWN_WITH, FrameworkMark, FrameworkSupport, use_chosen_framework};
use super::frameworks::Framework;
use super::preview::{Preview, list_note_of, preview_of};

const NOTE: &str = "text-muted-foreground";

pub fn use_preview(item_name: &'static str) -> Memo<Preview> {
    let chosen = use_chosen_framework();
    Memo::new(move |_| preview_of(chosen.get(), DRAWN_WITH, item_name))
}

#[component]
pub fn PreviewNote(preview: Memo<Preview>, class: &'static str) -> impl IntoView {
    move || {
        let note = preview.get().note()?;
        Some(view! { <p class=cn(&[NOTE, class])>{note}</p> })
    }
}

#[component]
pub fn ListSupport() -> impl IntoView {
    let chosen = use_chosen_framework();
    move || match list_note_of(chosen.get(), DRAWN_WITH) {
        Some(note) => view! {
            <p class="text-muted-foreground flex items-center gap-1.5 text-xs font-medium">
                <FrameworkMark framework=Framework::Gpui />
                {note}
            </p>
        }
        .into_any(),
        None => view! { <FrameworkSupport /> }.into_any(),
    }
}

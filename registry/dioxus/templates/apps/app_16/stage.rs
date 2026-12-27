use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookmarkIcon, DiceIcon, RedoIcon, UndoIcon};

use crate::components::ui::avatar_art::{ArtOptions, AvatarArt};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Studio, greeting_of, keep_label_of};

const LAYER: &str = "col-start-1 row-start-1 size-full transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 motion-reduce:transition-none";

fn kept_ink_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "text-primary-ink";
    }
    ""
}

#[component]
fn InUse(art: ArtOptions) -> Element {
    let greeting = greeting_of(&art.seed);
    rsx! {
        div { class: "hidden items-center gap-6 @3xl:flex",
            AvatarArt { options: art.clone(), class: "size-14" }
            AvatarArt { options: art.clone(), class: "size-9" }
            AvatarArt { options: art.clone(), class: "size-6" }
            div { class: "flex items-end gap-2",
                AvatarArt { options: art, class: "size-7" }
                p { class: "bg-card hairline-ring ring-border max-w-48 truncate rounded-xl px-3 py-1.5 text-[13px]", "{greeting}" }
            }
        }
    }
}

#[component]
pub fn Stage(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let art = studio.read().art();
    let can_undo = studio.read().can_undo();
    let can_redo = studio.read().can_redo();
    let is_kept = studio.read().is_kept();
    let label = format!("Avatar of {}", art.seed);
    rsx! {
        section { "aria-label": "Preview", class: "flex min-h-0 flex-1 flex-col items-center justify-center gap-4 p-3 @3xl:gap-8 @3xl:p-6",
            div { class: "grid size-40 shrink-0 @sm:size-48 @3xl:size-72",
                AvatarArt { options: art.clone(), label, class: LAYER }
            }
            div { role: "toolbar", aria_label: "Avatar", class: "bg-card hairline-ring ring-border flex items-center gap-0.5 rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    disabled: !can_undo,
                    aria_label: "Undo",
                    onclick: move |_| studio.write().undo(),
                    UndoIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    disabled: !can_redo,
                    aria_label: "Redo",
                    onclick: move |_| studio.write().redo(),
                    RedoIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "aria-keyshortcuts": "R",
                    onclick: move |_| studio.write().roll(),
                    DiceIcon {}
                    "Surprise me"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: is_kept,
                    "aria-keyshortcuts": "S",
                    onclick: move |_| studio.write().keep(),
                    BookmarkIcon { class: cn(&["size-4", kept_ink_of(is_kept)]) }
                    "{keep_label_of(is_kept)}"
                }
            }
            InUse { art }
        }
    }
}

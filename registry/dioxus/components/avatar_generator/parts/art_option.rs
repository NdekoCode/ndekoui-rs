use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar_art::{ArtOptions, AvatarArt};

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const ENTER: &str = "transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 motion-reduce:transition-opacity motion-reduce:starting:scale-100";

const OPTION: &str = "group focus-visible:ring-ring/30 flex cursor-pointer flex-col items-center gap-1.5 rounded-lg p-1.5 text-xs outline-none transition-[background-color,scale] duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] active:scale-[0.97] aria-pressed:bg-primary/10 aria-pressed:text-primary-ink motion-reduce:active:scale-100";

#[component]
pub fn ArtOption(
    options: ArtOptions,
    #[props(into)] label: String,
    is_selected: bool,
    on_pick: EventHandler<()>,
    #[props(default = true)] shows_label: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    rsx! {
        button {
            r#type: "button",
            aria_pressed: "{is_selected}",
            aria_label: "{label}",
            class: OPTION,
            onclick: move |_| on_pick.call(()),
            AvatarArt { options, class: cn(&["size-12", &caller_classes]) }
            if shows_label {
                span { class: "max-w-full truncate", "{label}" }
            }
        }
    }
}

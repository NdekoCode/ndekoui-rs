use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::HeartIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::Track;
use super::store::{Store, act};

const SWAP: &str =
    "grid size-4 place-items-center [&>span]:col-start-1 [&>span]:row-start-1 [&_svg]:size-full";

const GLYPH: &str = "flex size-full transition-[opacity,scale,filter] duration-150 ease-(--ease-out-strong) motion-reduce:transition-opacity";

fn glyph_look_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "scale-[0.6] opacity-0 blur-[2px]"
}

#[component]
pub fn GlyphSwap(
    is_on: bool,
    on: Element,
    off: Element,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    rsx! {
        span { "aria-hidden": "true", class: cn(&[SWAP, &caller_classes]),
            span { class: cn(&[GLYPH, glyph_look_of(is_on)]), {on} }
            span { class: cn(&[GLYPH, glyph_look_of(!is_on)]), {off} }
        }
    }
}

fn like_label_of(is_liked: bool, title: &str) -> String {
    if is_liked {
        return format!("Remove {title} from liked songs");
    }
    format!("Add {title} to liked songs")
}

#[component]
pub fn LikeButton(
    store: Store,
    track: &'static Track,
    #[props(into)] class: Option<String>,
) -> Element {
    let is_liked = store.read().is_liked(track.id);
    let caller_classes = class.unwrap_or_default();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class: cn(&["text-muted-foreground aria-pressed:text-primary-ink rounded-full", &caller_classes]),
            aria_label: like_label_of(is_liked, track.title),
            aria_pressed: "{is_liked}",
            onclick: move |_| act(store, |player| player.toggle_like(track.id)),
            GlyphSwap {
                is_on: is_liked,
                on: rsx! {
                    HeartIcon { fill: "currentColor" }
                },
                off: rsx! {
                    HeartIcon {}
                },
            }
        }
    }
}

#[component]
pub fn EmptyNote(title: &'static str, line: &'static str, icon: Element) -> Element {
    rsx! {
        div { class: "flex flex-col items-center justify-center gap-1 px-6 py-14 text-center",
            span { class: "keycap-3d text-muted-foreground mb-2 grid size-9 place-items-center rounded-lg",
                {icon}
            }
            p { class: "text-sm font-medium", "{title}" }
            p { class: "text-muted-foreground max-w-xs text-[13px]", "{line}" }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;

use crate::components::ui::avatar_art::AvatarArt;

use super::model::{Keepsake, Studio};

const PICTURE: &str = "focus-visible:ring-ring/25 block cursor-pointer rounded-full outline-none transition-[scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:transition-none";

const REMOVE: &str = "bg-card hairline-ring ring-border text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 absolute -top-1 -right-1 inline-flex size-5 cursor-pointer items-center justify-center rounded-full outline-none transition-[opacity,color] duration-150 group-focus-within:opacity-100 group-hover:opacity-100 focus-visible:ring-[3px] pointer-fine:opacity-0 [&_svg]:size-3";

#[component]
fn Kept(kept: Keepsake, studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let id = kept.id;
    let name = kept.art.seed.clone();
    rsx! {
        li { class: "group relative shrink-0 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-90 starting:opacity-0 motion-reduce:transition-none",
            button {
                r#type: "button",
                aria_label: "Go back to {name}",
                class: PICTURE,
                onclick: move |_| studio.write().take(id),
                AvatarArt { options: kept.art, class: "size-12" }
            }
            button {
                r#type: "button",
                aria_label: "Remove {name} from the shelf",
                class: REMOVE,
                onclick: move |_| studio.write().drop_kept(id),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn Shelf(studio: Signal<Studio>) -> Element {
    let shelf = studio.read().shelf.clone();
    let is_empty = shelf.is_empty();
    rsx! {
        section { "aria-label": "Shelf", class: "flex shrink-0 items-center gap-4 px-4 py-3",
            h2 { class: "text-muted-foreground shrink-0 text-xs font-medium", "Shelf" }
            if is_empty {
                p { class: "text-muted-foreground flex h-14 items-center text-[13px]", "Keep a drawing to find it here." }
            } else {
                ul { class: "flex min-w-0 flex-1 gap-3 overflow-x-auto p-1.5",
                    for kept in shelf {
                        Kept { key: "{kept.id}", kept, studio }
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookmarkIcon, CopyPlusIcon, PenIcon, Trash2Icon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Shot, alt_of, ratio_class_of, ratio_label_of};
use super::panel::ENTER;
use super::picture::Picture;

const PANEL: &str = "bg-card hairline-ring ring-border flex min-w-0 flex-col gap-4 rounded-xl p-4";

fn keep_label_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "Kept";
    }
    "Keep picture"
}

fn keep_variant_of(is_kept: bool) -> ButtonVariant {
    if is_kept {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Outline
}

fn picture_class_of(ratio: &str) -> String {
    cn(&["w-full rounded-lg", ratio_class_of(ratio)])
}

#[component]
pub fn Detail(
    shot: Shot,
    is_busy: bool,
    on_keep: EventHandler<()>,
    on_vary: EventHandler<()>,
    on_reuse: EventHandler<()>,
    on_remove: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        section { "aria-label": "Picture", class: cn(&[PANEL, ENTER]),
            div { class: "flex items-center justify-between gap-2",
                h2 { class: "text-[13px] font-medium", "Picture {shot.id + 1}" }
                Button {
                    size: ButtonSize::IconSm,
                    variant: ButtonVariant::Ghost,
                    aria_label: "Close the picture",
                    onclick: move |_| on_close.call(()),
                    XIcon {}
                }
            }
            Picture { seed: shot.seed, label: alt_of(&shot), class: picture_class_of(&shot.ratio) }
            p { class: "text-[13px] text-pretty", "{shot.prompt}" }
            dl { class: "grid grid-cols-[4rem_minmax(0,1fr)] gap-y-1 text-xs",
                dt { class: "text-muted-foreground", "Style" }
                dd { "{shot.style}" }
                dt { class: "text-muted-foreground", "Shape" }
                dd { {ratio_label_of(&shot.ratio)} }
                dt { class: "text-muted-foreground", "Seed" }
                dd { class: "tabular-nums", "{shot.seed}" }
            }
            div { class: "grid grid-cols-2 gap-1.5",
                Button {
                    variant: keep_variant_of(shot.is_kept),
                    aria_pressed: "{shot.is_kept}",
                    onclick: move |_| on_keep.call(()),
                    BookmarkIcon {}
                    {keep_label_of(shot.is_kept)}
                }
                Button { variant: ButtonVariant::Outline, disabled: is_busy, onclick: move |_| on_vary.call(()),
                    CopyPlusIcon {}
                    "Draw variations"
                }
                Button { variant: ButtonVariant::Ghost, onclick: move |_| on_reuse.call(()),
                    PenIcon {}
                    "Reuse the text"
                }
                Button { variant: ButtonVariant::Ghost, onclick: move |_| on_remove.call(()),
                    Trash2Icon {}
                    "Remove"
                }
            }
        }
    }
}

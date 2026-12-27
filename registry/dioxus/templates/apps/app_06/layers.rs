use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EyeIcon, EyeOffIcon, IconProps, LockIcon, UnlockIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Shape, Tool};
use super::store::{Store, act};
use super::tool_dock::icon_of;

const ROW: &str = "group/layer hover:bg-foreground/[0.04] data-chosen:bg-primary/10 data-chosen:text-primary-ink flex h-8 items-center rounded-md pe-0.5 transition-colors duration-150";

const PICK: &str = "focus-visible:ring-ring/40 flex h-full min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] outline-none focus-visible:ring-[3px] [&>svg]:size-3.5 [&>svg]:shrink-0 [&>svg]:opacity-70";

const MARK: &str = "text-muted-foreground size-7 opacity-0 group-hover/layer:opacity-100 focus-visible:opacity-100 aria-pressed:opacity-100 pointer-coarse:opacity-100";

fn name_look_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "text-muted-foreground truncate";
    }
    "truncate"
}

#[component]
fn LayerRow(store: Store, shape: Shape, is_chosen: bool) -> Element {
    let id = shape.id;
    let icon = icon_of(Tool::Draw(shape.kind));
    let pick = move |event: MouseEvent| {
        let adds = event.modifiers().shift();
        act(store, |studio| studio.select(id, adds));
    };
    rsx! {
        li { class: ROW, "data-chosen": is_chosen.then_some("true"),
            button {
                r#type: "button",
                class: PICK,
                aria_pressed: "{is_chosen}",
                onclick: pick,
                {icon(IconProps::default())}
                span { class: name_look_of(shape.is_hidden), "{shape.name}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: MARK,
                aria_label: "Lock {shape.name}",
                aria_pressed: "{shape.is_locked}",
                onclick: move |_| act(store, |studio| studio.toggle_locked(id)),
                if shape.is_locked {
                    LockIcon {}
                } else {
                    UnlockIcon {}
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: MARK,
                aria_label: "Hide {shape.name}",
                aria_pressed: "{shape.is_hidden}",
                onclick: move |_| act(store, |studio| studio.toggle_hidden(id)),
                if shape.is_hidden {
                    EyeOffIcon {}
                } else {
                    EyeIcon {}
                }
            }
        }
    }
}

#[component]
pub fn Layers(store: Store) -> Element {
    let studio = store.read();
    let shapes: Vec<Shape> = studio.shapes.iter().rev().cloned().collect();
    let count = count_of(shapes.len(), "layer", None);
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-2",
            div { class: "flex h-8 shrink-0 items-center justify-between px-2",
                h2 { class: "text-[13px] font-medium", "Layers" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
            }
            if shapes.is_empty() {
                p { class: "text-muted-foreground px-2 text-[13px] text-balance", "The page is empty. Pick a shape below and draw on it." }
            } else {
                ul { class: "flex min-h-0 flex-1 flex-col gap-px overflow-y-auto",
                    for shape in shapes {
                        LayerRow {
                            key: "{shape.id}",
                            store,
                            is_chosen: studio.is_selected(shape.id),
                            shape,
                        }
                    }
                }
            }
        }
    }
}

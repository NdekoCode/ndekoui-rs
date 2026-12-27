use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowDownIcon, ArrowUpIcon, MousePointerClickIcon, Trash2Icon};
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::field::Field;
use crate::components::ui::label::Label;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{Sidebar, SidebarContent, SidebarHeader, SidebarSide};
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::model::{ALIGNS, Editor, Layer, SCALES, align_named, scale_named};

fn scale_segments() -> Vec<Segment> {
    let scales = SCALES.iter();
    let segments = scales.map(|scale| Segment::new(scale.label(), scale.label()));
    segments.collect()
}

fn align_segments() -> Vec<Segment> {
    let aligns = ALIGNS.iter();
    let segments = aligns.map(|align| Segment::new(align.label(), align.label()));
    segments.collect()
}

#[component]
fn LayerForm(layer: Layer, editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let id = layer.id;
    let switch_id = use_id();
    let words_id = use_id();
    rsx! {
        div { class: "flex flex-col gap-5 px-4 pb-4",
            Field { class: "gap-0",
                Label { r#for: "{words_id}", class: "mb-1.5", "Words on screen" }
                Textarea {
                    value: layer.text,
                    id: "{words_id}",
                    rows: "3",
                    on_value_change: move |text: String| editor.write().change_text(text),
                }
            }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-[13px] font-medium", "Size" }
                Segments {
                    label: "Size",
                    value: layer.scale.label(),
                    segments: scale_segments(),
                    on_value_change: move |label: String| editor.write().change_scale(scale_named(&label)),
                }
            }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-[13px] font-medium", "Alignment" }
                Segments {
                    label: "Alignment",
                    value: layer.align.label(),
                    segments: align_segments(),
                    on_value_change: move |label: String| editor.write().change_align(align_named(&label)),
                }
            }
            div { class: "flex items-center justify-between gap-3",
                label { r#for: "{switch_id}", class: "text-[13px] font-medium", "Shown on screen" }
                Switch {
                    id: "{switch_id}",
                    checked: layer.is_visible,
                    on_checked_change: move |_: bool| editor.write().toggle_visible(id),
                }
            }
            div { class: "flex items-center gap-1",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    disabled: !editor.read().can_move_up(),
                    aria_label: "Move the layer up",
                    onclick: move |_| editor.write().move_up(),
                    ArrowUpIcon {}
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    disabled: !editor.read().can_move_down(),
                    aria_label: "Move the layer down",
                    onclick: move |_| editor.write().move_down(),
                    ArrowDownIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "text-destructive-ink ml-auto",
                    onclick: move |_| editor.write().remove(),
                    Trash2Icon {}
                    "Remove layer"
                }
            }
        }
    }
}

#[component]
pub fn Inspector(editor: Signal<Editor>) -> Element {
    let layer = editor.read().layer();
    rsx! {
        Sidebar { side: SidebarSide::Right, label: "Inspector", width: "17rem",
            SidebarHeader {
                p { class: "flex h-8 items-center px-2 text-sm font-semibold", "Inspector" }
            }
            SidebarContent {
                if let Some(layer) = layer {
                    LayerForm { layer, editor }
                } else {
                    EmptyState {
                        icon: rsx! {
                            MousePointerClickIcon {}
                        },
                        title: "No layer selected",
                        description: "Pick a layer on the screen to change it here.",
                    }
                }
            }
        }
    }
}

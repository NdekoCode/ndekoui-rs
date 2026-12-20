use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, HandIcon, ListChecksIcon, ZapIcon};
use ndekoui_dioxus::position::Side;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{MODELS, MODES, ModeId, ModelId, mode_of, model_of};

/// Both controls are drawn as key caps, the material of a key.
const KEY: &str = "keycap-3d text-foreground h-7 gap-1.5 rounded-md px-2 text-xs";

fn key_class() -> String {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    cn(&[&button, KEY])
}

fn model_names() -> Vec<String> {
    let names = MODELS.iter().map(|model| model.name.to_string());
    names.collect()
}

fn mode_labels() -> Vec<String> {
    let labels = MODES.iter().map(|mode| mode.label.to_string());
    labels.collect()
}

fn mode_icon_of(id: ModeId, class: &'static str) -> Element {
    match id {
        ModeId::Ask => rsx! {
            HandIcon { class }
        },
        ModeId::Plan => rsx! {
            ListChecksIcon { class }
        },
        ModeId::Act => rsx! {
            ZapIcon { class }
        },
    }
}

fn model_id_of_key(key: &str) -> Option<ModelId> {
    let found = MODELS.iter().find(|candidate| candidate.key == key);
    found.map(|model| model.id)
}

fn mode_id_of_key(key: &str) -> Option<ModeId> {
    let found = MODES.iter().find(|candidate| candidate.key == key);
    found.map(|mode| mode.id)
}

/// The menu belongs to a person. The demonstration changes the value, and
/// the key rolls to its new name.
#[component]
pub fn ModelKey(value: ModelId, on_value_change: EventHandler<ModelId>) -> Element {
    let model = model_of(value);
    let aria_label = format!("Model: {}", model.name);
    let brand_key = format!("{:?}", model.brand);
    let change = move |next: String| {
        if let Some(id) = model_id_of_key(&next) {
            on_value_change.call(id);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: key_class(), aria_label,
                Swap { swap_key: brand_key,
                    BrandTile { brand: model.brand, size: BrandTileSize::Sm }
                }
                WordRoll { text: model.name, labels: model_names() }
                ChevronDownIcon { class: "size-3.5 opacity-60" }
            }
            DropdownMenuContent { side: Side::Top, class: "w-56",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Model" }
                    DropdownMenuRadioGroup { value: model.key, on_value_change: change,
                        for option in MODELS {
                            DropdownMenuRadioItem {
                                key: "{option.key}",
                                value: option.key,
                                close_on_click: true,
                                BrandTile {
                                    brand: option.brand,
                                    size: BrandTileSize::Sm,
                                }
                                "{option.name}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// How far the agent may go on its own, picked from a menu above its key.
#[component]
pub fn ModeKey(value: ModeId, on_value_change: EventHandler<ModeId>) -> Element {
    let mode = mode_of(value);
    let aria_label = format!("Mode: {}", mode.label);
    let change = move |next: String| {
        if let Some(id) = mode_id_of_key(&next) {
            on_value_change.call(id);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: key_class(), aria_label,
                Swap { swap_key: mode.key, {mode_icon_of(value, "size-3.5")} }
                WordRoll { text: mode.label, labels: mode_labels() }
                ChevronDownIcon { class: "size-3.5 opacity-60" }
            }
            DropdownMenuContent { side: Side::Top, class: "w-72",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "How the agent works" }
                    DropdownMenuRadioGroup { value: mode.key, on_value_change: change,
                        for option in MODES {
                            DropdownMenuRadioItem {
                                key: "{option.key}",
                                value: option.key,
                                close_on_click: true,
                                class: "h-auto items-start py-1.5",
                                {mode_icon_of(option.id, "mt-0.5")}
                                span { class: "flex min-w-0 flex-col",
                                    span { "{option.label}" }
                                    span { class: "text-muted-foreground text-xs", "{option.hint}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

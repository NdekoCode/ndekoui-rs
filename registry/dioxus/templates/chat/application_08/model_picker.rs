use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::position::{Align, Side};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{MODELS, ModelId, model_of};

fn trigger_class() -> String {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    cn(&[&button, "text-foreground gap-1.5 px-2"])
}

fn model_names() -> Vec<String> {
    let names = MODELS.iter().map(|model| model.name.to_string());
    names.collect()
}

fn model_id_of_key(key: &str) -> Option<ModelId> {
    let found = MODELS.iter().find(|candidate| candidate.key == key);
    found.map(|model| model.id)
}

/// The menu belongs to a person. The demonstration changes the value, and
/// the name rolls to the new one.
#[component]
pub fn ModelPicker(value: ModelId, on_value_change: EventHandler<ModelId>) -> Element {
    let model = model_of(value);
    let aria_label = format!("Model: {}", model.name);
    let brand_key = model.brand.brand().slug;
    let change = move |next: String| {
        if let Some(id) = model_id_of_key(&next) {
            on_value_change.call(id);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class(), aria_label,
                Swap { swap_key: brand_key,
                    BrandTile { brand: model.brand, size: BrandTileSize::Sm }
                }
                span { class: "sr-only @lg:not-sr-only",
                    WordRoll { text: model.name, labels: model_names() }
                }
                ChevronDownIcon { class: "size-3.5 opacity-60" }
            }
            DropdownMenuContent { side: Side::Bottom, align: Align::End, class: "w-56",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Model for the next message" }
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

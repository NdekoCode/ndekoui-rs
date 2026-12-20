use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::position::{Align, Side};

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
pub fn ModelPicker(
    #[prop(into)] value: Signal<ModelId>,
    on_value_change: Callback<ModelId>,
) -> impl IntoView {
    let model = Memo::new(move |_| model_of(value.get()));
    let name = Signal::derive(move || model.get().name.to_string());
    let aria_label = move || format!("Model: {}", name.get());
    let brand_key = Signal::derive(move || model.get().brand.brand().slug.to_string());
    let model_value = Signal::derive(move || model.get().key.to_string());
    let tile = move || {
        let brand = model.get().brand;
        view! { <BrandTile brand=brand size=BrandTileSize::Sm /> }
    };
    let change = Callback::new(move |next: String| {
        if let Some(id) = model_id_of_key(&next) {
            on_value_change.run(id);
        }
    });
    let model_items = move || {
        MODELS
            .iter()
            .map(|option| {
                view! {
                    <DropdownMenuRadioItem value=option.key close_on_click=true>
                        <BrandTile brand=option.brand size=BrandTileSize::Sm />
                        {option.name}
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class() attr:aria-label=aria_label>
                <Swap swap_key=brand_key>{tile}</Swap>
                <span class="sr-only @lg:not-sr-only">
                    <WordRoll text=name labels=model_names() />
                </span>
                <ChevronDownIcon class="size-3.5 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Bottom align=Align::End class="w-56">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Model for the next message"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=model_value on_value_change=change>
                        {model_items}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

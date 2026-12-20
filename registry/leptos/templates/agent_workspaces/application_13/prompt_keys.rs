use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, HandIcon, ListChecksIcon, ZapIcon};
use ndekoui_leptos::position::Side;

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

fn mode_icon_of(id: ModeId, class: &'static str) -> AnyView {
    match id {
        ModeId::Ask => view! { <HandIcon class=class /> }.into_any(),
        ModeId::Plan => view! { <ListChecksIcon class=class /> }.into_any(),
        ModeId::Act => view! { <ZapIcon class=class /> }.into_any(),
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
pub fn ModelKey(
    #[prop(into)] value: Signal<ModelId>,
    on_value_change: Callback<ModelId>,
) -> impl IntoView {
    let model = Memo::new(move |_| model_of(value.get()));
    let name = Signal::derive(move || model.get().name.to_string());
    let aria_label = move || format!("Model: {}", name.get());
    let brand_key = Signal::derive(move || format!("{:?}", model.get().brand));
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
            <DropdownMenuTrigger class=key_class() attr:aria-label=aria_label>
                <Swap swap_key=brand_key>{tile}</Swap>
                <WordRoll text=name labels=model_names() />
                <ChevronDownIcon class="size-3.5 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-56">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Model"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=model_value on_value_change=change>
                        {model_items}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

/// How far the agent may go on its own, picked from a menu above its key.
#[component]
pub fn ModeKey(
    #[prop(into)] value: Signal<ModeId>,
    on_value_change: Callback<ModeId>,
) -> impl IntoView {
    let mode = Memo::new(move |_| mode_of(value.get()));
    let label = Signal::derive(move || mode.get().label.to_string());
    let aria_label = move || format!("Mode: {}", label.get());
    let mode_value = Signal::derive(move || mode.get().key.to_string());
    let icon = move || mode_icon_of(value.get(), "size-3.5");
    let change = Callback::new(move |next: String| {
        if let Some(id) = mode_id_of_key(&next) {
            on_value_change.run(id);
        }
    });
    let mode_items = move || {
        MODES
            .iter()
            .map(|option| {
                view! {
                    <DropdownMenuRadioItem
                        value=option.key
                        close_on_click=true
                        class="h-auto items-start py-1.5"
                    >
                        {mode_icon_of(option.id, "mt-0.5")}
                        <span class="flex min-w-0 flex-col">
                            <span>{option.label}</span>
                            <span class="text-muted-foreground text-xs">{option.hint}</span>
                        </span>
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=key_class() attr:aria-label=aria_label>
                <Swap swap_key=mode_value>{icon}</Swap>
                <WordRoll text=label labels=mode_labels() />
                <ChevronDownIcon class="size-3.5 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-72">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"How the agent works"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=mode_value on_value_change=change>
                        {mode_items}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

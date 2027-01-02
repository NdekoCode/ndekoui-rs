use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::position::{Align, Side};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{MODELS, ModelId, model_of};

fn trigger_look() -> Look {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    cn([
        button,
        Look::new().text_color(theme().foreground).gap_1p5().px_2(),
    ])
}

fn model_names() -> Vec<String> {
    let names = MODELS.iter().map(|model| model.name.to_string());
    names.collect()
}

fn model_id_of_key(key: &str) -> Option<ModelId> {
    let found = MODELS.iter().find(|candidate| candidate.key == key);
    found.map(|model| model.id)
}

pub struct ModelPicker {
    key: Key,
    value: ModelId,
    on_value_change: EventHandler<ModelId>,
}

component!(ModelPicker);

#[allow(dead_code)]
impl ModelPicker {
    #[track_caller]
    pub fn new(value: ModelId) -> Self {
        Self {
            key: Key::here(),
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(ModelId) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ModelPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            ..
        } = self;

        let model = model_of(value);
        let aria_label = format!("Model: {}", model.name);
        let brand_key = model.brand.brand().slug;
        let change = move |next: String| {
            if let Some(id) = model_id_of_key(&next) {
                on_value_change.call(id);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look())
                    .aria_label(aria_label)
                    .child(Swap::new().swap_key(brand_key).content({
                        let model = model.clone();
                        move || BrandTile::new().brand(model.brand).size(BrandTileSize::Sm)
                    }))
                    .child(
                        div()
                            .look(Look::new().sr_only().at_container(px(512.0), |look| {
                                look.relative()
                                    .w_auto()
                                    .h_auto()
                                    .overflow_visible()
                                    .visible()
                            }))
                            .child(WordRoll::new().text(model.name).labels(model_names())),
                    )
                    .child(ChevronDownIcon::new().look(Look::new().size_3p5().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .side(Side::Bottom)
                    .align(Align::End)
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuGroupLabel::new().child("Model for the next message"),
                            )
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(model.key)
                                    .on_value_change(change)
                                    .children(MODELS.into_iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option.key)
                                            .value(option.key)
                                            .close_on_click(true)
                                            .child(
                                                BrandTile::new()
                                                    .brand(option.brand)
                                                    .size(BrandTileSize::Sm),
                                            )
                                            .child(option.name)
                                    })),
                            ),
                    ),
            )
    }
}

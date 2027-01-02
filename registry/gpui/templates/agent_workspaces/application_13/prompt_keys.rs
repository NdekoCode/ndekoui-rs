use ndekoui_gpui::icons::{ChevronDownIcon, HandIcon, ListChecksIcon, ZapIcon};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{MODELS, MODES, ModeId, ModelId, mode_of, model_of};

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().foreground)
        .h_7()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
}

fn key_look() -> Look {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    cn([button, keycap_look()])
}

fn model_names() -> Vec<String> {
    let names = MODELS.iter().map(|model| model.name.to_string());
    names.collect()
}

fn mode_labels() -> Vec<String> {
    let labels = MODES.iter().map(|mode| mode.label.to_string());
    labels.collect()
}

fn mode_icon_of(id: ModeId, look: Look) -> AnyElement {
    match id {
        ModeId::Ask => HandIcon::new().look(look).into_any_element(),
        ModeId::Plan => ListChecksIcon::new().look(look).into_any_element(),
        ModeId::Act => ZapIcon::new().look(look).into_any_element(),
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

pub struct ModelKey {
    key: Key,
    value: ModelId,
    on_value_change: EventHandler<ModelId>,
}

component!(ModelKey);

#[allow(dead_code)]
impl ModelKey {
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

impl RenderOnce for ModelKey {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            ..
        } = self;

        let model = model_of(value);
        let aria_label = format!("Model: {}", model.name);
        let brand_key = format!("{:?}", model.brand);
        let change = move |next: String| {
            if let Some(id) = model_id_of_key(&next) {
                on_value_change.call(id);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(key_look())
                    .aria_label(aria_label)
                    .child(Swap::new().swap_key(brand_key).content(move || {
                        BrandTile::new().brand(model.brand).size(BrandTileSize::Sm)
                    }))
                    .child(WordRoll::new().text(model.name).labels(model_names()))
                    .child(ChevronDownIcon::new().look(Look::new().size_3p5().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Model"))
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

pub struct ModeKey {
    key: Key,
    value: ModeId,
    on_value_change: EventHandler<ModeId>,
}

component!(ModeKey);

#[allow(dead_code)]
impl ModeKey {
    #[track_caller]
    pub fn new(value: ModeId) -> Self {
        Self {
            key: Key::here(),
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(ModeId) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ModeKey {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            ..
        } = self;

        let mode = mode_of(value);
        let aria_label = format!("Mode: {}", mode.label);
        let change = move |next: String| {
            if let Some(id) = mode_id_of_key(&next) {
                on_value_change.call(id);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(key_look())
                    .aria_label(aria_label)
                    .child(
                        Swap::new()
                            .swap_key(mode.key)
                            .content(move || mode_icon_of(value, Look::new().size_3p5())),
                    )
                    .child(WordRoll::new().text(mode.label).labels(mode_labels()))
                    .child(ChevronDownIcon::new().look(Look::new().size_3p5().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_72())
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("How the agent works"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(mode.key)
                                    .on_value_change(change)
                                    .children(MODES.into_iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option.key)
                                            .look(Look::new().h_auto().items_start().py_1p5())
                                            .value(option.key)
                                            .close_on_click(true)
                                            .child(mode_icon_of(option.id, Look::new().mt_0p5()))
                                            .child(
                                                div()
                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                    .child(div().child(option.label))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(option.hint),
                                                    ),
                                            )
                                    })),
                            ),
                    ),
            )
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::label::label_recipe;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

use super::data::{Choice, MODELS, PEOPLE, model_of, person_of};
use super::model::{ModelId, PersonId};

pub fn group_look() -> Look {
    Look::new().flex().flex_col().gap_4()
}

pub fn field_look() -> Look {
    Look::new().flex().flex_col().gap_1p5()
}

pub fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

pub fn items_of<Value: AsRef<str>>(choices: &[Choice<Value>]) -> Vec<ItemLabel> {
    choices
        .iter()
        .map(|choice| ItemLabel::new(choice.value.as_ref(), choice.label))
        .collect()
}

pub fn choice_of<Value: AsRef<str> + Copy>(choices: &[Choice<Value>], key: &str) -> Option<Value> {
    let found = choices.iter().find(|choice| choice.value.as_ref() == key);
    found.map(|choice| choice.value)
}

pub struct ChoiceSelect {
    key: Key,
    label: String,
    value: String,
    choices: Vec<ItemLabel>,
    on_change: EventHandler<String>,
}

component!(ChoiceSelect);

#[allow(dead_code)]
impl ChoiceSelect {
    #[track_caller]
    pub fn new(choices: Vec<ItemLabel>) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            choices,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ChoiceSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            choices,
            on_change,
            ..
        } = self;

        let known = choices.clone();
        let change = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            let is_known = known.iter().any(|choice| choice.value == next);
            if is_known {
                on_change.call(next);
            }
        };
        div()
            .look(field_look())
            .child(div().look(label_recipe()).child(label))
            .child(
                Select::new()
                    .items(choices.clone())
                    .value(Some(value))
                    .on_value_change(change)
                    .child(SelectTrigger::new().child(SelectValue::new()))
                    .child(
                        SelectContent::new().children(choices.into_iter().map(|choice| {
                            SelectItem::new()
                                .key(choice.value.clone())
                                .value(choice.value.clone())
                                .child(choice.label.clone())
                        })),
                    ),
            )
    }
}

fn model_items() -> Vec<ItemLabel> {
    MODELS
        .iter()
        .map(|model| ItemLabel::new(model.id.as_ref(), model.name))
        .collect()
}

fn model_id_of(key: &str) -> Option<ModelId> {
    let found = MODELS.iter().find(|candidate| candidate.id.as_ref() == key);
    found.map(|model| model.id)
}

pub struct ModelSelect {
    key: Key,
    value: ModelId,
    on_change: EventHandler<ModelId>,
}

component!(ModelSelect);

#[allow(dead_code)]
impl ModelSelect {
    #[track_caller]
    pub fn new(value: ModelId) -> Self {
        Self {
            key: Key::here(),
            value,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(ModelId) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ModelSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, on_change, ..
        } = self;

        let model = model_of(value);
        let selected = value.as_ref().to_string();
        let change = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            let Some(model_id) = model_id_of(&next) else {
                return;
            };
            on_change.call(model_id);
        };
        div()
            .look(field_look())
            .child(div().look(label_recipe()).child("Model"))
            .child(
                Select::new()
                    .items(model_items())
                    .value(Some(selected))
                    .on_value_change(change)
                    .child(
                        SelectTrigger::new().child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().items_center().gap_2())
                                .child(BrandTile::new().brand(model.brand).size(BrandTileSize::Sm))
                                .child(SelectValue::new()),
                        ),
                    )
                    .child(SelectContent::new().children(MODELS.iter().map(|option| {
                        SelectItem::new()
                            .key(option.id.as_ref().to_string())
                            .value(option.id.as_ref().to_string())
                            .child(BrandTile::new().brand(option.brand).size(BrandTileSize::Sm))
                            .child(option.name)
                    }))),
            )
    }
}

pub struct SwitchRow {
    key: Key,
    label: String,
    hint: String,
    is_on: bool,
    on_change: EventHandler<bool>,
}

component!(SwitchRow);
ndekoui_gpui::default_new!(SwitchRow);

#[allow(dead_code)]
impl SwitchRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            hint: String::new(),
            is_on: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for SwitchRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            hint,
            is_on,
            on_change,
            ..
        } = self;

        div()
            .look(Look::new().flex().items_start().gap_3())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(label),
                    )
                    .child(div().look(hint_look()).child(hint)),
            )
            .child(
                Switch::new()
                    .look(Look::new().mt_0p5())
                    .checked(is_on)
                    .on_checked_change(move |next: bool| on_change.call(next)),
            )
    }
}

fn person_items() -> Vec<ItemLabel> {
    PEOPLE
        .iter()
        .map(|person| ItemLabel::new(person.id.as_ref(), person.name))
        .collect()
}

fn person_id_of(key: &str) -> Option<PersonId> {
    let found = PEOPLE.iter().find(|person| person.id.as_ref() == key);
    found.map(|person| person.id)
}

pub struct ApproverSelect {
    key: Key,
    value: PersonId,
    on_change: EventHandler<PersonId>,
}

component!(ApproverSelect);

#[allow(dead_code)]
impl ApproverSelect {
    #[track_caller]
    pub fn new(value: PersonId) -> Self {
        Self {
            key: Key::here(),
            value,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(PersonId) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ApproverSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, on_change, ..
        } = self;

        let approver = person_of(value);
        let selected = value.as_ref().to_string();
        let change = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            let Some(approver_id) = person_id_of(&next) else {
                return;
            };
            on_change.call(approver_id);
        };
        div()
            .look(field_look())
            .child(div().look(label_recipe()).child("Who is asked"))
            .child(
                Select::new()
                    .items(person_items())
                    .value(Some(selected))
                    .on_value_change(change)
                    .child(
                        SelectTrigger::new().child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().items_center().gap_2())
                                .child(Avatar::new().look(Look::new().size_4()).seed(approver.name))
                                .child(SelectValue::new()),
                        ),
                    )
                    .child(SelectContent::new().children(PEOPLE.iter().map(|person| {
                        SelectItem::new()
                            .key(person.id.as_ref().to_string())
                            .value(person.id.as_ref().to_string())
                            .child(Avatar::new().look(Look::new().size_4()).seed(person.name))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate())
                                    .child(person.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(person.role),
                            )
                    }))),
            )
    }
}

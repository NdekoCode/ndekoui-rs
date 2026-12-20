use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::label::LABEL_RECIPE;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

use super::data::{Choice, MODELS, PEOPLE, model_of, person_of};
use super::model::{ModelId, PersonId};

pub const GROUP: &str = "flex flex-col gap-4";

pub const FIELD: &str = "flex flex-col gap-1.5";

pub const HINT: &str = "text-muted-foreground text-xs";

/// The entries of a select, its values as ndekoui writes them.
pub fn items_of<Value: AsRef<str>>(choices: &[Choice<Value>]) -> Vec<ItemLabel> {
    choices
        .iter()
        .map(|choice| ItemLabel::new(choice.value.as_ref(), choice.label))
        .collect()
}

/// The choice whose value a select names, or None for anything else.
pub fn choice_of<Value: AsRef<str> + Copy>(choices: &[Choice<Value>], key: &str) -> Option<Value> {
    let found = choices.iter().find(|choice| choice.value.as_ref() == key);
    found.map(|choice| choice.value)
}

/// A select of a few choices under its label. `value` and the values of `choices` are the words
/// ndekoui writes; the caller turns the picked one back into its own value.
#[component]
pub fn ChoiceSelect(
    #[props(into)] label: String,
    #[props(into)] value: String,
    choices: Vec<ItemLabel>,
    on_change: EventHandler<String>,
) -> Element {
    let label_id = use_id();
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
    rsx! {
        div { class: FIELD,
            span { id: "{label_id}", class: LABEL_RECIPE, "{label}" }
            Select {
                items: choices.clone(),
                value: Some(value),
                on_value_change: change,
                SelectTrigger { aria_labelledby: label_id.clone(), SelectValue {} }
                SelectContent {
                    for choice in choices {
                        SelectItem {
                            key: "{choice.value}",
                            value: choice.value.clone(),
                            "{choice.label}"
                        }
                    }
                }
            }
        }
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

/// A model is named with the mark of its maker, in the field and in its list.
#[component]
pub fn ModelSelect(value: ModelId, on_change: EventHandler<ModelId>) -> Element {
    let label_id = use_id();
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
    rsx! {
        div { class: FIELD,
            span { id: "{label_id}", class: LABEL_RECIPE, "Model" }
            Select {
                items: model_items(),
                value: Some(selected),
                on_value_change: change,
                SelectTrigger { aria_labelledby: label_id.clone(),
                    span { class: "flex min-w-0 flex-1 items-center gap-2",
                        BrandTile { brand: model.brand, size: BrandTileSize::Sm }
                        SelectValue {}
                    }
                }
                SelectContent {
                    for option in MODELS.iter() {
                        SelectItem {
                            key: "{option.id.as_ref()}",
                            value: option.id.as_ref(),
                            BrandTile { brand: option.brand, size: BrandTileSize::Sm }
                            "{option.name}"
                        }
                    }
                }
            }
        }
    }
}

/// A setting that is on or off, with what it does under its name.
#[component]
pub fn SwitchRow(
    #[props(into)] label: String,
    #[props(into)] hint: String,
    is_on: bool,
    on_change: EventHandler<bool>,
) -> Element {
    let label_id = use_id();
    let hint_id = use_id();
    rsx! {
        div { class: "flex items-start gap-3",
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                span {
                    id: "{label_id}",
                    class: "text-[13px] leading-5 font-medium",
                    "{label}"
                }
                span { id: "{hint_id}", class: HINT, "{hint}" }
            }
            Switch {
                checked: is_on,
                on_checked_change: move |next: bool| on_change.call(next),
                aria_labelledby: label_id.clone(),
                aria_describedby: hint_id.clone(),
                class: "mt-0.5",
            }
        }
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

/// The person a step asks, with their picture in the field and their role in the list.
#[component]
pub fn ApproverSelect(value: PersonId, on_change: EventHandler<PersonId>) -> Element {
    let label_id = use_id();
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
    rsx! {
        div { class: FIELD,
            span { id: "{label_id}", class: LABEL_RECIPE, "Who is asked" }
            Select {
                items: person_items(),
                value: Some(selected),
                on_value_change: change,
                SelectTrigger { aria_labelledby: label_id.clone(),
                    span { class: "flex min-w-0 flex-1 items-center gap-2",
                        Avatar { seed: approver.name, class: "size-4" }
                        SelectValue {}
                    }
                }
                SelectContent {
                    for person in PEOPLE.iter() {
                        SelectItem {
                            key: "{person.id.as_ref()}",
                            value: person.id.as_ref(),
                            Avatar { seed: person.name, class: "size-4" }
                            span { class: "min-w-0 truncate", "{person.name}" }
                            span { class: "text-muted-foreground text-xs", "{person.role}" }
                        }
                    }
                }
            }
        }
    }
}

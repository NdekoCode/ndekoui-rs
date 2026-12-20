use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::label::LABEL_RECIPE;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

use super::data::{Choice, MODELS, Model, PEOPLE, Person, model_of, person_of};
use super::model::{ModelId, PersonId};

pub const GROUP: &str = "flex flex-col gap-4";

pub const FIELD: &str = "flex flex-col gap-1.5";

pub const HINT: &str = "text-muted-foreground text-xs";

fn item_label_of<Value: AsRef<str>>(choice: &Choice<Value>) -> ItemLabel {
    let value = choice.value.as_ref().to_string();
    ItemLabel::new(value, choice.label)
}

/// A select of plain choices, labelled by the line above it.
#[component]
pub fn ChoiceSelect<Value>(
    label: &'static str,
    #[prop(into)] value: Signal<Value>,
    choices: Vec<Choice<Value>>,
    on_change: Callback<Value>,
) -> impl IntoView
where
    Value: AsRef<str> + Clone + Send + Sync + 'static,
{
    let label_id = use_id();
    let items: Vec<ItemLabel> = choices.iter().map(item_label_of).collect();
    let choices = StoredValue::new(choices);
    let chosen = Signal::derive(move || value.with(|value| Some(value.as_ref().to_string())));
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = choices.with_value(|choices| {
            let found = choices.iter().find(|choice| choice.value.as_ref() == next);
            found.map(|choice| choice.value.clone())
        });
        if let Some(found) = found {
            on_change.run(found);
        }
    };
    let options = move || {
        choices.with_value(|choices| {
            let options = choices.iter().map(|choice| {
                let key = choice.value.as_ref().to_string();
                let label = choice.label;
                view! { <SelectItem value=key>{label}</SelectItem> }
            });
            options.collect_view()
        })
    };
    view! {
        <div class=FIELD>
            <span id=label_id.clone() class=LABEL_RECIPE>
                {label}
            </span>
            <Select items=items value=chosen on_value_change=change>
                <SelectTrigger attr:aria-labelledby=label_id.clone()>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{options}</SelectContent>
            </Select>
        </div>
    }
}

fn model_label_of(model: &Model) -> ItemLabel {
    ItemLabel::new(model.id.as_ref().to_string(), model.name)
}

fn model_item_of(model: &'static Model) -> impl IntoView + use<> {
    view! {
        <SelectItem value=model.id.as_ref().to_string()>
            <BrandTile brand=model.brand size=BrandTileSize::Sm />
            {model.name}
        </SelectItem>
    }
}

/// A model is named with the mark of its maker, in the field and in its list.
#[component]
pub fn ModelSelect(
    #[prop(into)] value: Signal<ModelId>,
    on_change: Callback<ModelId>,
) -> impl IntoView {
    let label_id = use_id();
    let items: Vec<ItemLabel> = MODELS.iter().map(model_label_of).collect();
    let brand = Signal::derive(move || model_of(value.get()).brand);
    let chosen = Signal::derive(move || Some(value.get().as_ref().to_string()));
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = MODELS
            .iter()
            .find(|candidate| candidate.id.as_ref() == next);
        if let Some(model) = found {
            on_change.run(model.id);
        }
    };
    let options = move || MODELS.iter().map(model_item_of).collect_view();
    view! {
        <div class=FIELD>
            <span id=label_id.clone() class=LABEL_RECIPE>
                "Model"
            </span>
            <Select items=items value=chosen on_value_change=change>
                <SelectTrigger attr:aria-labelledby=label_id.clone()>
                    <span class="flex min-w-0 flex-1 items-center gap-2">
                        <BrandTile brand=brand size=BrandTileSize::Sm />
                        <SelectValue />
                    </span>
                </SelectTrigger>
                <SelectContent>{options}</SelectContent>
            </Select>
        </div>
    }
}

/// A setting that is on or off, with a line that says what it changes.
#[component]
pub fn SwitchRow(
    label: &'static str,
    hint: &'static str,
    #[prop(into)] is_on: Signal<bool>,
    on_change: Callback<bool>,
) -> impl IntoView {
    let label_id = use_id();
    let hint_id = use_id();
    view! {
        <div class="flex items-start gap-3">
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <span id=label_id.clone() class="text-[13px] leading-5 font-medium">
                    {label}
                </span>
                <span id=hint_id.clone() class=HINT>
                    {hint}
                </span>
            </div>
            <Switch
                checked=is_on
                on_checked_change=on_change
                attr:aria-labelledby=label_id
                attr:aria-describedby=hint_id
                class="mt-0.5"
            />
        </div>
    }
}

fn person_label_of(person: &Person) -> ItemLabel {
    ItemLabel::new(person.id.as_ref().to_string(), person.name)
}

fn person_item_of(person: &'static Person) -> impl IntoView + use<> {
    view! {
        <SelectItem value=person.id.as_ref().to_string()>
            <Avatar seed=person.name class="size-4" />
            <span class="min-w-0 truncate">{person.name}</span>
            <span class="text-muted-foreground text-xs">{person.role}</span>
        </SelectItem>
    }
}

/// The person a step asks before it goes on, named with their role.
#[component]
pub fn ApproverSelect(
    #[prop(into)] value: Signal<PersonId>,
    on_change: Callback<PersonId>,
) -> impl IntoView {
    let label_id = use_id();
    let items: Vec<ItemLabel> = PEOPLE.iter().map(person_label_of).collect();
    let approver_name = Signal::derive(move || person_of(value.get()).name.to_string());
    let chosen = Signal::derive(move || Some(value.get().as_ref().to_string()));
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = PEOPLE.iter().find(|person| person.id.as_ref() == next);
        if let Some(person) = found {
            on_change.run(person.id);
        }
    };
    let options = move || PEOPLE.iter().map(person_item_of).collect_view();
    view! {
        <div class=FIELD>
            <span id=label_id.clone() class=LABEL_RECIPE>
                "Who is asked"
            </span>
            <Select items=items value=chosen on_value_change=change>
                <SelectTrigger attr:aria-labelledby=label_id.clone()>
                    <span class="flex min-w-0 flex-1 items-center gap-2">
                        <Avatar seed=approver_name class="size-4" />
                        <SelectValue />
                    </span>
                </SelectTrigger>
                <SelectContent>{options}</SelectContent>
            </Select>
        </div>
    }
}

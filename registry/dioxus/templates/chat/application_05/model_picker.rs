use dioxus::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::data::{MODELS, Model, ModelValue, model_value_of};

fn item_label_of(model: &Model) -> ItemLabel {
    ItemLabel::new(model.value.as_str(), model.label)
}

fn item_labels() -> Vec<ItemLabel> {
    MODELS.iter().map(item_label_of).collect()
}

/// The select that picks the model a prompt goes to, each option with its
/// hint.
#[component]
pub fn ModelPicker(
    value: ModelValue,
    on_change: EventHandler<ModelValue>,
    disabled: bool,
) -> Element {
    let selected = Some(value.as_str().to_string());
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let Some(model) = model_value_of(&next) else {
            return;
        };
        on_change.call(model);
    };
    rsx! {
        Select {
            items: item_labels(),
            value: selected,
            on_value_change: change,
            disabled,
            SelectTrigger {
                size: ControlSize::Sm,
                aria_label: "Model",
                class: "w-auto min-w-32",
                SelectValue {}
            }
            SelectContent { class: "min-w-64",
                for model in MODELS.iter() {
                    SelectItem { key: "{model.label}", value: model.value.as_str(),
                        span { class: "shrink-0", "{model.label}" }
                        span { class: "text-muted-foreground truncate text-xs", "{model.hint}" }
                    }
                }
            }
        }
    }
}

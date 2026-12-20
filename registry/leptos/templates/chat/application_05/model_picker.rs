use leptos::prelude::*;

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
    #[prop(into)] value: Signal<ModelValue>,
    on_change: Callback<ModelValue>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let selected = Signal::derive(move || {
        let current = value.get();
        Some(current.as_str().to_string())
    });
    let change = Callback::new(move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let Some(model) = model_value_of(&next) else {
            return;
        };
        on_change.run(model);
    });
    let options = move || {
        MODELS
            .iter()
            .map(|model| {
                view! {
                    <SelectItem value=model.value.as_str()>
                        <span class="shrink-0">{model.label}</span>
                        <span class="text-muted-foreground truncate text-xs">{model.hint}</span>
                    </SelectItem>
                }
            })
            .collect_view()
    };
    view! {
        <Select items=item_labels() value=selected on_value_change=change disabled=disabled>
            <SelectTrigger size=ControlSize::Sm attr:aria-label="Model" class="w-auto min-w-32">
                <SelectValue />
            </SelectTrigger>
            <SelectContent class="min-w-64">{options}</SelectContent>
        </Select>
    }
}

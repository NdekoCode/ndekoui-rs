use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronsUpDownIcon;
use ndekoui_dioxus::select::{
    SelectTrigger as SelectTriggerPrimitive, SelectValue as SelectValuePrimitive,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::select::{ItemLabel, Select, SelectContent, SelectItem};

use super::morphing_label::MorphingLabel;

/// One choice of a ghost select.
#[derive(PartialEq)]
pub struct GhostSelectOption {
    pub value: &'static str,
    pub label: &'static str,
}

fn item_label_of(item: &GhostSelectOption) -> ItemLabel {
    ItemLabel::new(item.value, item.label)
}

/// The label of the choice that holds `value`, or the value itself.
fn label_of(items: &[GhostSelectOption], value: &str) -> String {
    let selected = items.iter().find(|item| item.value == value);
    let Some(item) = selected else {
        return value.to_string();
    };
    item.label.to_string()
}

/// A select drawn as a ghost button, its label morphing to the chosen
/// value.
#[component]
pub fn GhostSelect(
    items: &'static [GhostSelectOption],
    default_value: &'static str,
    label: &'static str,
    icon: Option<Element>,
    #[props(into)] class: Option<String>,
    #[props(into)] value_class: Option<String>,
) -> Element {
    let item_labels = items.iter().map(item_label_of);
    let item_labels = item_labels.collect::<Vec<_>>();
    let render_value = move |value: String| {
        let text = label_of(items, &value);
        rsx! {
            MorphingLabel { value, "{text}" }
        }
    };
    let caller_classes = class.unwrap_or_default();
    let button_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
    let trigger_classes = cn(&[
        &button_classes,
        "text-foreground gap-1.5 px-2",
        &caller_classes,
    ]);
    let caller_value_classes = value_class.unwrap_or_default();
    let value_classes = cn(&["flex", &caller_value_classes]);
    rsx! {
        Select { items: item_labels, label_view: render_value, default_value,
            SelectTriggerPrimitive {
                class: trigger_classes,
                aria_label: label,
                "data-slot": "button",
                {icon}
                SelectValuePrimitive { class: value_classes }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5" }
            }
            SelectContent {
                for item in items.iter() {
                    SelectItem { key: "{item.value}", value: item.value, "{item.label}" }
                }
            }
        }
    }
}

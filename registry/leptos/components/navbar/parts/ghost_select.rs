use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronsUpDownIcon;
use ndekoui_leptos::select::{
    SelectTrigger as SelectTriggerPrimitive, SelectValue as SelectValuePrimitive,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::select::{ItemLabel, Select, SelectContent, SelectItem};

use super::morphing_label::MorphingLabel;

/// One choice of a ghost select.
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

fn option_of(item: &'static GhostSelectOption) -> impl IntoView + use<> {
    view! { <SelectItem value=item.value>{item.label}</SelectItem> }
}

/// A select drawn as a ghost button, its label morphing to the chosen
/// value.
#[component]
pub fn GhostSelect(
    items: &'static [GhostSelectOption],
    default_value: &'static str,
    label: &'static str,
    #[prop(optional, into)] icon: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] value_class: MaybeProp<String>,
) -> impl IntoView {
    let item_labels = items.iter().map(item_label_of);
    let item_labels = item_labels.collect::<Vec<_>>();
    let render_value = Callback::new(move |value: String| {
        let text = label_of(items, &value);
        view! { <MorphingLabel value=value>{text.clone()}</MorphingLabel> }.into_any()
    });
    let trigger_classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        let button_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
        cn(&[
            &button_classes,
            "text-foreground gap-1.5 px-2",
            &caller_classes,
        ])
    });
    let value_classes = Signal::derive(move || {
        let caller_class = value_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["flex", &caller_classes])
    });
    let icon = StoredValue::new(icon);
    let icon_view = move || icon.with_value(|icon| icon.as_ref().map(ViewFn::run));
    let options = move || {
        let options = items.iter().map(option_of);
        options.collect_view()
    };
    view! {
        <Select items=item_labels label_view=render_value default_value=default_value>
            <SelectTriggerPrimitive
                class=trigger_classes
                attr:aria-label=label
                attr:data-slot="button"
            >
                {icon_view}
                <SelectValuePrimitive class=value_classes />
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5" />
            </SelectTriggerPrimitive>
            <SelectContent>{options}</SelectContent>
        </Select>
    }
}

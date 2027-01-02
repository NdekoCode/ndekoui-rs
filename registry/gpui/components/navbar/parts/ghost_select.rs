use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::select::{
    SelectTrigger as SelectTriggerPrimitive, SelectValue as SelectValuePrimitive,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::select::{ItemLabel, Select, SelectContent, SelectItem};

use super::morphing_label::MorphingLabel;

#[derive(PartialEq, Clone)]
pub struct GhostSelectOption {
    pub value: &'static str,
    pub label: &'static str,
}

fn item_label_of(item: &GhostSelectOption) -> ItemLabel {
    ItemLabel::new(item.value, item.label)
}

fn label_of(items: &[GhostSelectOption], value: &str) -> String {
    let selected = items.iter().find(|item| item.value == value);
    let Some(item) = selected else {
        return value.to_string();
    };
    item.label.to_string()
}

pub struct GhostSelect {
    key: Key,
    items: &'static [GhostSelectOption],
    default_value: &'static str,
    label: &'static str,
    icon: Option<AnyElement>,
    look: Option<Look>,
    value_look: Option<Look>,
}

component!(GhostSelect);

#[allow(dead_code)]
impl GhostSelect {
    #[track_caller]
    pub fn new(items: &'static [GhostSelectOption]) -> Self {
        Self {
            key: Key::here(),
            items,
            default_value: "",
            label: "",
            icon: None,
            look: None,
            value_look: None,
        }
    }

    pub fn default_value(mut self, default_value: &'static str) -> Self {
        self.default_value = default_value;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn value_look(mut self, value_look: Look) -> Self {
        self.value_look = Some(value_look);
        self
    }
}

impl RenderOnce for GhostSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            items,
            default_value,
            label,
            icon,
            look,
            value_look,
            ..
        } = self;

        let item_labels = items.iter().map(item_label_of);
        let item_labels = item_labels.collect::<Vec<_>>();
        let render_value = {
            let items = items;
            move |value: String| {
                let text = label_of(items, &value);
                MorphingLabel::new()
                    .value(value)
                    .content(move || text.clone())
                    .into_any_element()
            }
        };
        let caller_looks = look.unwrap_or_default();
        let button_looks = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
        let trigger_looks = cn([
            button_looks,
            Look::new().text_color(theme().foreground).gap_1p5().px_2(),
            caller_looks,
        ]);
        let caller_value_looks = value_look.unwrap_or_default();
        let value_looks = cn([Look::new().flex(), caller_value_looks]);
        Select::new()
            .items(item_labels)
            .label_view(Callback::new(render_value))
            .default_value(default_value)
            .child(
                SelectTriggerPrimitive::new()
                    .look(trigger_looks)
                    .aria_label(label)
                    .data("slot=button", true)
                    .children(icon)
                    .child(SelectValuePrimitive::new().look(value_looks))
                    .child(
                        ChevronsUpDownIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
                    ),
            )
            .child(SelectContent::new().children(items.iter().map(|item| {
                SelectItem::new()
                    .key(item.value)
                    .value(item.value)
                    .child(item.label)
            })))
    }
}

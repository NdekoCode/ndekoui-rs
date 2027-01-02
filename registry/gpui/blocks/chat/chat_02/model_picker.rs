use ndekoui_gpui::prelude::*;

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

pub struct ModelPicker {
    key: Key,
    value: ModelValue,
    on_change: EventHandler<ModelValue>,
    disabled: bool,
}

component!(ModelPicker);

#[allow(dead_code)]
impl ModelPicker {
    #[track_caller]
    pub fn new(value: ModelValue) -> Self {
        Self {
            key: Key::here(),
            value,
            on_change: Callback::new(|_| {}),
            disabled: false,
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(ModelValue) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for ModelPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_change,
            disabled,
            ..
        } = self;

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
        Select::new()
            .items(item_labels())
            .value(selected)
            .on_value_change(change)
            .disabled(disabled)
            .child(
                SelectTrigger::new()
                    .look(Look::new().w_auto().min_w_32())
                    .size(ControlSize::Sm)
                    .aria_label("Model")
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new()
                    .look(Look::new().min_w_64())
                    .children(MODELS.iter().map(|model| {
                        SelectItem::new()
                            .key(model.label)
                            .value(model.value.as_str())
                            .child(div().look(Look::new().flex_shrink_0()).child(model.label))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(model.hint),
                            )
                    })),
            )
    }
}

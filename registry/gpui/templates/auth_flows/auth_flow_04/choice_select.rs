use ndekoui_gpui::prelude::*;

use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

fn labels_of(options: &'static [&'static str]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.to_string(), *option));
    labels.collect()
}

pub struct ChoiceSelect {
    key: Key,
    label: String,
    options: &'static [&'static str],
    value: String,
    on_change: EventHandler<String>,
    is_locked: bool,
    look: Option<Look>,
}

component!(ChoiceSelect);

#[allow(dead_code)]
impl ChoiceSelect {
    #[track_caller]
    pub fn new(options: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            options,
            value: String::new(),
            on_change: Callback::new(|_| {}),
            is_locked: false,
            look: None,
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

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ChoiceSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            options,
            value,
            on_change,
            is_locked,
            look,
            ..
        } = self;

        let extra = look.unwrap_or_default();
        let looks = cn([Look::new().w_full(), extra]);
        let change = move |next: Option<String>| {
            if let Some(next) = next {
                on_change.call(next);
            }
        };
        Select::new()
            .items(labels_of(options))
            .value(Some(value))
            .on_value_change(change)
            .child(
                SelectTrigger::new()
                    .look(looks)
                    .aria_label(label)
                    .disabled(is_locked)
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new().children(
                    options
                        .iter()
                        .copied()
                        .map(|option| SelectItem::new().key(option).value(option).child(option)),
                ),
            )
    }
}

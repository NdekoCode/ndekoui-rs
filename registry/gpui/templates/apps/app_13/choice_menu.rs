use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub label: String,
}

impl Choice {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
        }
    }
}

fn label_of(choices: &[Choice], value: &str) -> String {
    let found = choices.iter().find(|choice| choice.id == value);
    found.map_or_else(String::new, |choice| choice.label.clone())
}

pub struct ChoiceMenu {
    key: Key,
    label: String,
    value: String,
    choices: Vec<Choice>,
    on_change: EventHandler<String>,
    look: Option<Look>,
}

component!(ChoiceMenu);

#[allow(dead_code)]
impl ChoiceMenu {
    #[track_caller]
    pub fn new(choices: Vec<Choice>) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            choices,
            on_change: Callback::new(|_| {}),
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

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ChoiceMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            choices,
            on_change,
            look,
            ..
        } = self;

        let current = label_of(&choices, &value);
        let own_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let extra = look.unwrap_or_default();
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([
                        own_look,
                        Look::new().min_w_0().justify_between(),
                        extra,
                    ]))
                    .aria_label(format!("{label}: {current}"))
                    .child(div().look(Look::new().truncate()).child(current))
                    .child(
                        ChevronDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().max_h_72().w(rems(13.0)).overflow_y_scroll())
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(value)
                            .on_value_change(move |id: String| on_change.call(id))
                            .children(choices.into_iter().map(|choice| {
                                DropdownMenuRadioItem::new()
                                    .key(choice.id.clone())
                                    .value(choice.id.clone())
                                    .close_on_click(true)
                                    .child(choice.label.clone())
                            })),
                    ),
            )
    }
}

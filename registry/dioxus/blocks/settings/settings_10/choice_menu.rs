use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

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

#[component]
pub fn ChoiceMenu(
    #[props(into)] label: String,
    #[props(into)] value: String,
    choices: Vec<Choice>,
    on_change: EventHandler<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let current = label_of(&choices, &value);
    let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let extra = class.unwrap_or_default();
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: cn(&[&look, "min-w-0 justify-between", &extra]),
                aria_label: "{label}: {current}",
                span { class: "truncate", "{current}" }
                ChevronDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { class: "max-h-72 w-52 overflow-y-auto",
                DropdownMenuRadioGroup {
                    value,
                    on_value_change: move |id: String| on_change.call(id),
                    for choice in choices {
                        DropdownMenuRadioItem {
                            key: "{choice.id}",
                            value: choice.id.clone(),
                            close_on_click: true,
                            "{choice.label}"
                        }
                    }
                }
            }
        }
    }
}

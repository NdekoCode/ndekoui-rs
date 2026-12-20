use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BotMessageSquareIcon, MessageCircleDashedIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger,
    SelectValue,
};

use self::parts::morphing_label::MorphingLabel;
use self::parts::user_menu::UserMenu;

struct Model {
    value: &'static str,
    label: &'static str,
    description: &'static str,
}

const MODELS: [Model; 4] = [
    Model {
        value: "orion-alpha-45",
        label: "Orion-Alpha 4.5",
        description: "Balanced performance and creativity",
    },
    Model {
        value: "orion-code-4",
        label: "Orion-Code 4",
        description: "Optimized for code generation and understanding",
    },
    Model {
        value: "nova-chat-4",
        label: "Nova-Chat 4",
        description: "Excels at natural, engaging conversations",
    },
    Model {
        value: "galaxy-max-4",
        label: "Galaxy-Max 4",
        description: "Most powerful model for complex tasks",
    },
];

/// The label the trigger shows for one row's value.
fn model_item_label(row: &Model) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `MODELS`.
fn models_item_labels() -> Vec<ItemLabel> {
    MODELS.iter().map(model_item_label).collect()
}

/// The label of the model that holds `value`, or the value itself.
fn model_label_of(value: &str) -> String {
    let found = MODELS.iter().find(|option| option.value == value);
    let Some(model) = found else {
        return value.to_string();
    };
    model.label.to_string()
}

/// The chosen model's label, which morphs as the choice changes.
fn render_model(value: String) -> Element {
    let label = model_label_of(&value);
    rsx! {
        MorphingLabel { value, "{label}" }
    }
}

/// A model select whose label morphs to the chosen model, a temporary chat
/// button and the account.
#[component]
pub fn Navbar15() -> Element {
    let items = models_item_labels();
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                Select {
                    items,
                    label_view: render_model,
                    default_value: "orion-alpha-45",
                    SelectTrigger { aria_label: "Select AI model", class: "w-fit",
                        BotMessageSquareIcon { class: "text-muted-foreground" }
                        SelectValue { class: "flex" }
                    }
                    SelectContent {
                        SelectGroup {
                            SelectLabel { "Models" }
                            for model in MODELS.iter() {
                                SelectItem {
                                    key: "{model.value}",
                                    value: "{model.value}",
                                    class: "h-auto py-1.5",
                                    span { class: "flex flex-col gap-0.5",
                                        span { "{model.label}" }
                                        span { class: "text-muted-foreground text-xs",
                                            "{model.description}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "flex items-center justify-end gap-2",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Start a temporary chat",
                        class: "text-muted-foreground",
                        MessageCircleDashedIcon {
                        }
                    }
                    UserMenu {
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

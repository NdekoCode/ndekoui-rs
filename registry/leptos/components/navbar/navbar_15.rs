use leptos::prelude::*;
use ndekoui_leptos::icons::{BotMessageSquareIcon, MessageCircleDashedIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger,
    SelectValue,
};

use super::parts::morphing_label::MorphingLabel;
use super::parts::user_menu::UserMenu;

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
fn render_model(value: String) -> AnyView {
    let label = model_label_of(&value);
    view! { <MorphingLabel value=value>{label.clone()}</MorphingLabel> }.into_any()
}

fn model_of(model: &'static Model) -> impl IntoView + use<> {
    let value = model.value;
    let text = model.label;
    let text_2 = model.description;
    view! {
        <SelectItem value=value class="h-auto py-1.5">
            <span class="flex flex-col gap-0.5">
                <span>{text}</span>
                <span class="text-muted-foreground text-xs">{text_2}</span>
            </span>
        </SelectItem>
    }
}

/// A model select whose label morphs to the chosen model, a temporary chat
/// button and the account.
#[component]
pub fn Navbar15() -> impl IntoView {
    let models = move || {
        let models = MODELS.iter().map(model_of);
        models.collect_view()
    };
    let items = models_item_labels();
    let label_view = Callback::new(render_model);
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <Select items=items label_view=label_view default_value="orion-alpha-45">
                    <SelectTrigger attr:aria-label="Select AI model" class="w-fit">
                        <BotMessageSquareIcon class="text-muted-foreground" />
                        <SelectValue class="flex" />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectGroup>
                            <SelectLabel>"Models"</SelectLabel>
                            {models}
                        </SelectGroup>
                    </SelectContent>
                </Select>
                <div class="flex items-center justify-end gap-2">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Start a temporary chat"
                        class="text-muted-foreground"
                    >
                        <MessageCircleDashedIcon />
                    </Button>
                    <UserMenu />
                </div>
            </div>
        </header>
    }
}

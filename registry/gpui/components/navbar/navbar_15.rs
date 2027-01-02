use ndekoui_gpui::icons::{BotMessageSquareIcon, MessageCircleDashedIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger,
    SelectValue,
};

use super::parts::morphing_label::MorphingLabel;
use super::parts::user_menu::UserMenu;

#[derive(Clone)]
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

fn model_item_label(row: &Model) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn models_item_labels() -> Vec<ItemLabel> {
    MODELS.iter().map(model_item_label).collect()
}

fn model_label_of(value: &str) -> String {
    let found = MODELS.iter().find(|option| option.value == value);
    let Some(model) = found else {
        return value.to_string();
    };
    model.label.to_string()
}

fn render_model(value: String) -> AnyElement {
    let label = model_label_of(&value);
    MorphingLabel::new()
        .value(value)
        .content(move || label.clone())
        .into_any_element()
}

pub struct Navbar15 {
    key: Key,
}

component!(Navbar15);
ndekoui_gpui::default_new!(Navbar15);

#[allow(dead_code)]
impl Navbar15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar15 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = models_item_labels();
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        Select::new()
                            .items(items)
                            .label_view(Callback::new(render_model))
                            .default_value("orion-alpha-45")
                            .child(
                                SelectTrigger::new()
                                    .look(Look::new().w_fit())
                                    .aria_label("Select AI model")
                                    .child(
                                        BotMessageSquareIcon::new()
                                            .look(Look::new().text_color(theme().muted_foreground)),
                                    )
                                    .child(SelectValue::new().look(Look::new().flex())),
                            )
                            .child(
                                SelectContent::new().child(
                                    SelectGroup::new()
                                        .child(SelectLabel::new().child("Models"))
                                        .children(MODELS.iter().map(|model| {
                                            SelectItem::new()
                                                .key(model.value)
                                                .look(Look::new().h_auto().py_1p5())
                                                .value(model.value)
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().flex().flex_col().gap_0p5(),
                                                        )
                                                        .child(div().child(model.label))
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child(model.description),
                                                        ),
                                                )
                                        })),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_end().gap_2())
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Start a temporary chat")
                                    .child(MessageCircleDashedIcon::new()),
                            )
                            .child(UserMenu::new()),
                    ),
            )
    }
}

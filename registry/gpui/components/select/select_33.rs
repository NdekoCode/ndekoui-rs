use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Language {
    value: &'static str,
    label: &'static str,
}

const LANGUAGES: [Language; 3] = [
    Language {
        value: "javascript",
        label: "JavaScript",
    },
    Language {
        value: "python",
        label: "Python",
    },
    Language {
        value: "bash",
        label: "Bash",
    },
];

fn language_item_label(row: &Language) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn languages_item_labels() -> Vec<ItemLabel> {
    LANGUAGES.iter().map(language_item_label).collect()
}

pub struct Select33 {
    key: Key,
}

component!(Select33);
ndekoui_gpui::default_new!(Select33);

#[allow(dead_code)]
impl Select33 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select33 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = languages_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Code sample"))
            .child(
                Select::new()
                    .items(items)
                    .default_value("javascript")
                    .child(
                        SelectTrigger::new().child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().items_center().gap_1())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0(),
                                        )
                                        .child("Language:"),
                                )
                                .child(SelectValue::new().placeholder("Pick a language")),
                        ),
                    )
                    .child(
                        SelectContent::new().children(LANGUAGES.iter().map(|language| {
                            SelectItem::new()
                                .key(language.value)
                                .value(language.value)
                                .child(language.label)
                        })),
                    ),
            )
    }
}

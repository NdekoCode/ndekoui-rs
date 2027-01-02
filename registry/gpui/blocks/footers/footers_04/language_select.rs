use ndekoui_gpui::icons::GlobeIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::data::{LANGUAGES, Language};

fn language_item_label(row: &Language) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn languages_item_labels() -> Vec<ItemLabel> {
    LANGUAGES.iter().map(language_item_label).collect()
}

pub struct LanguageSelect {
    key: Key,
}

component!(LanguageSelect);
ndekoui_gpui::default_new!(LanguageSelect);

#[allow(dead_code)]
impl LanguageSelect {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LanguageSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = languages_item_labels();
        Select::new()
            .items(items)
            .default_value("en")
            .child(
                SelectTrigger::new()
                    .look(Look::new().w(rems(9.0)))
                    .size(ControlSize::Sm)
                    .aria_label("Language")
                    .child(
                        GlobeIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
                    )
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new().children(LANGUAGES.iter().map(|language| {
                    SelectItem::new()
                        .key(language.value)
                        .value(language.value)
                        .child(language.label)
                })),
            )
    }
}

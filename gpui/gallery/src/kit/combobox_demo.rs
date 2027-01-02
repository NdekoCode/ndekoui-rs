use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{
    Combobox, ComboboxChip, ComboboxChipRemove, ComboboxChips, ComboboxContent, ComboboxEmpty,
    ComboboxInput, ComboboxInputGroup, ComboboxItem, ComboboxList, ComboboxSelectTrigger,
    ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

const PROJECTS: [(&str, &str); 6] = [
    ("website", "Website redesign"),
    ("mobile", "Mobile app"),
    ("brand", "Brand refresh"),
    ("billing", "Billing migration"),
    ("help", "Help center"),
    ("onboarding", "Onboarding flow"),
];

const LABELS: [(&str, &str); 6] = [
    ("design", "Design"),
    ("bug", "Bug"),
    ("docs", "Docs"),
    ("research", "Research"),
    ("performance", "Performance"),
    ("accessibility", "Accessibility"),
];

const INITIAL_LABELS: [&str; 2] = ["design", "docs"];

fn search_row_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .flex()
        .h_10()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_3()
}

fn item_labels(entries: &[(&str, &str)]) -> Vec<ItemLabel> {
    let labels = entries
        .iter()
        .map(|(value, label)| ItemLabel::new(*value, *label));
    labels.collect()
}

fn label_of(value: &str) -> String {
    let found = LABELS.iter().find(|(candidate, _)| *candidate == value);
    let label = found.map(|(_, label)| *label);
    label.unwrap_or(value).to_string()
}

fn labels_placeholder_of(chosen: &[String]) -> &'static str {
    if chosen.is_empty() {
        return "Add labels";
    }
    ""
}

fn draw_item(item: ItemLabel) -> AnyElement {
    ComboboxItem::new()
        .value(item.value.clone())
        .child(item.label.clone())
        .into_any_element()
}

fn draw_chips(chosen: Vec<String>) -> AnyElement {
    let chips: Vec<AnyElement> = chosen.iter().map(|value| draw_chip(value)).collect();
    Roots::from(chips).into_any_element()
}

fn draw_chip(value: &str) -> AnyElement {
    let label = label_of(value);
    let remove_label = format!("Remove {label}");
    let chip_label = label.clone();
    ComboboxChip::new()
        .aria_label(chip_label)
        .child(label)
        .child(ComboboxChipRemove::new().aria_label(remove_label))
        .into_any_element()
}

pub struct ComboboxDemo {
    key: Key,
}

component!(ComboboxDemo);
ndekoui_gpui::default_new!(ComboboxDemo);

#[allow(dead_code)]
impl ComboboxDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ComboboxDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial: Vec<String> = INITIAL_LABELS.iter().map(ToString::to_string).collect();
        let starting = initial.clone();
        let chosen_labels = use_signal(window, cx, move || starting);
        let on_labels_change = move |values: Vec<String>| chosen_labels.set(values);
        let labels_placeholder = labels_placeholder_of(&chosen_labels.read());
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_5())
            .child(
                Field::new()
                    .child(FieldLabel::new().child("Project"))
                    .child(
                        Combobox::new()
                            .items(item_labels(&PROJECTS))
                            .child(ComboboxSelectTrigger::new().placeholder("Pick a project"))
                            .child(
                                ComboboxContent::new()
                                    .look(Look::new().flex().flex_col().p_0())
                                    .child(
                                        div()
                                            .look(search_row_look())
                                            .child(
                                                SearchIcon::new().look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_4()
                                                        .flex_shrink_0(),
                                                ),
                                            )
                                            .child(
                                                ComboboxInput::new()
                                                    .look(Look::new().h_full().px_0())
                                                    .aria_label("Search projects")
                                                    .placeholder("Search projects"),
                                            ),
                                    )
                                    .child(
                                        ComboboxEmpty::new()
                                            .child("No project matches your search."),
                                    )
                                    .child(
                                        ComboboxList::new()
                                            .look(
                                                Look::new()
                                                    .max_h_64()
                                                    .overflow_y_scroll()
                                                    .p_1()
                                                    .empty(|look| look.hidden()),
                                            )
                                            .each(Callback::new(draw_item)),
                                    ),
                            ),
                    ),
            )
            .child(
                Field::new().child(FieldLabel::new().child("Labels")).child(
                    Combobox::new()
                        .items(item_labels(&LABELS))
                        .multiple(true)
                        .default_value(initial)
                        .on_value_change(on_labels_change)
                        .child(
                            ComboboxInputGroup::new().child(
                                ComboboxChips::new()
                                    .child(ComboboxValue::new().render(draw_chips))
                                    .child(ComboboxInput::new().placeholder(labels_placeholder)),
                            ),
                        )
                        .child(
                            ComboboxContent::new()
                                .child(ComboboxEmpty::new().child("No label matches your search."))
                                .child(
                                    ComboboxList::new()
                                        .look(Look::new().empty(|look| look.hidden()))
                                        .each(Callback::new(draw_item)),
                                ),
                        ),
                ),
            )
    }
}

//! The combobox's demo, as `app/kit/_demos/forms-live.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::combobox::{
    Combobox, ComboboxChip, ComboboxChipRemove, ComboboxChips, ComboboxContent, ComboboxEmpty,
    ComboboxInput, ComboboxInputGroup, ComboboxItem, ComboboxList, ComboboxSelectTrigger,
    ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

/// The projects the first combobox offers, as value and label.
const PROJECTS: [(&str, &str); 6] = [
    ("website", "Website redesign"),
    ("mobile", "Mobile app"),
    ("brand", "Brand refresh"),
    ("billing", "Billing migration"),
    ("help", "Help center"),
    ("onboarding", "Onboarding flow"),
];

/// The labels the second combobox offers, as value and label.
const LABELS: [(&str, &str); 6] = [
    ("design", "Design"),
    ("bug", "Bug"),
    ("docs", "Docs"),
    ("research", "Research"),
    ("performance", "Performance"),
    ("accessibility", "Accessibility"),
];

/// The labels chosen at first: Design and Docs.
const INITIAL_LABELS: [&str; 2] = ["design", "docs"];

const SEARCH_ROW: &str = "hairline-b border-border flex h-10 shrink-0 items-center gap-2 px-3";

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

/// The input's placeholder: none once a label is chosen.
fn labels_placeholder_of(chosen: &[String]) -> &'static str {
    if chosen.is_empty() {
        return "Add labels";
    }
    ""
}

fn draw_item(item: ItemLabel) -> Element {
    rsx! {
        ComboboxItem { value: item.value, {item.label} }
    }
}

fn draw_chips(chosen: Vec<String>) -> Element {
    rsx! {
        for value in chosen {
            {draw_chip(&value)}
        }
    }
}

fn draw_chip(value: &str) -> Element {
    let label = label_of(value);
    let remove_label = format!("Remove {label}");
    let chip_label = label.clone();
    rsx! {
        ComboboxChip { "aria-label": chip_label,
            {label}
            ComboboxChipRemove { "aria-label": remove_label }
        }
    }
}

/// A combobox that picks one project from a search in its popup, and one
/// that picks several labels drawn as chips.
#[component]
pub fn ComboboxDemo() -> Element {
    let initial: Vec<String> = INITIAL_LABELS.iter().map(ToString::to_string).collect();
    let starting = initial.clone();
    let mut chosen_labels = use_signal(move || starting);
    let on_labels_change = move |values: Vec<String>| chosen_labels.set(values);
    let labels_placeholder = labels_placeholder_of(&chosen_labels.read());
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-5",
            Field {
                FieldLabel { "Project" }
                Combobox { items: item_labels(&PROJECTS),
                    ComboboxSelectTrigger { placeholder: "Pick a project" }
                    ComboboxContent { class: "flex flex-col p-0",
                        div { class: SEARCH_ROW,
                            SearchIcon { class: "text-muted-foreground size-4 shrink-0" }
                            ComboboxInput {
                                class: "h-full px-0",
                                "aria-label": "Search projects",
                                "placeholder": "Search projects",
                            }
                        }
                        ComboboxEmpty { "No project matches your search." }
                        ComboboxList {
                            class: "max-h-64 overflow-y-auto p-1 empty:hidden",
                            each: draw_item,
                        }
                    }
                }
            }
            Field {
                FieldLabel { "Labels" }
                Combobox {
                    items: item_labels(&LABELS),
                    multiple: true,
                    default_value: initial,
                    on_value_change: on_labels_change,
                    ComboboxInputGroup {
                        ComboboxChips {
                            ComboboxValue { render: draw_chips }
                            ComboboxInput { "placeholder": labels_placeholder }
                        }
                    }
                    ComboboxContent {
                        ComboboxEmpty { "No label matches your search." }
                        ComboboxList { class: "empty:hidden", each: draw_item }
                    }
                }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        ComboboxDemo {}
    }
}

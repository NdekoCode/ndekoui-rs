use dioxus::prelude::*;
use ndekoui_dioxus::icons::HistoryIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{ALL_AREAS, AREA_FILTERS, log_count_of, shown_log};
use super::panel::{PanelRow, RowPanel, SearchBox};
use super::parts::focus_title;

#[component]
pub fn AuditPage(console: Console) -> Element {
    let mut text = use_signal(String::new);
    let mut area = use_signal(|| ALL_AREAS.to_string());
    let shown = shown_log(&console.log.read(), &text.read(), &area.read());
    rsx! {
        div { class: "flex flex-wrap gap-2",
            SearchBox { label: "Search events", value: text }
            div { class: "w-40 shrink-0",
                ChoiceSelect {
                    label: "Filter by area",
                    options: &AREA_FILTERS,
                    value: area(),
                    on_change: move |next: String| area.set(next),
                }
            }
        }
        p { aria_live: "polite", class: "text-muted-foreground text-xs tabular-nums", {log_count_of(shown.len())} }
        if shown.is_empty() {
            EmptyState {
                title: "No event matches",
                description: "Try another word or area.",
                icon: rsx! {
                    HistoryIcon {}
                },
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        text.set(String::new());
                        area.set(ALL_AREAS.to_string());
                        focus_title();
                    },
                    "Clear the filters"
                }
            }
        } else {
            RowPanel { label: "Events",
                for line in shown {
                    PanelRow {
                        key: "{line.id}",
                        lead: rsx! {
                            Avatar { seed: line.who.clone(), class: "size-9" }
                        },
                        title: line.text.clone(),
                        line: "{line.who}, {line.when}",
                        Badge { variant: BadgeVariant::Secondary, "{line.area}" }
                    }
                }
            }
        }
    }
}

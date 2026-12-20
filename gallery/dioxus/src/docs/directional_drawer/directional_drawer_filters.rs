//! The filters of an issue board in a drawer on the right.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::FilterIcon;

use crate::components::core::directional_drawer::{
    DirectionalDrawer, DirectionalDrawerClose, DirectionalDrawerContent,
    DirectionalDrawerDescription, DirectionalDrawerFooter, DirectionalDrawerHeader,
    DirectionalDrawerTitle, DirectionalDrawerTrigger, DrawerSide,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Status {
    id: &'static str,
    name: &'static str,
    count: u32,
}

const STATUSES: [Status; 4] = [
    Status {
        id: "backlog",
        name: "Backlog",
        count: 18,
    },
    Status {
        id: "progress",
        name: "In progress",
        count: 7,
    },
    Status {
        id: "review",
        name: "In review",
        count: 1,
    },
    Status {
        id: "done",
        name: "Done",
        count: 42,
    },
];

fn issues_label(count: u32) -> String {
    if count == 1 {
        return "Show 1 issue".to_string();
    }
    format!("Show {count} issues")
}

/// The issues of the chosen statuses.
fn total_of(selected: &[&str]) -> u32 {
    let shown = STATUSES
        .iter()
        .filter(|status| selected.contains(&status.id));
    shown.map(|status| status.count).sum()
}

#[component]
pub fn DirectionalDrawerFilters() -> Element {
    let mut selected = use_signal(|| vec!["progress", "review"]);
    let label = issues_label(total_of(&selected.read()));
    let mut set_status = move |id: &'static str, is_checked: bool| {
        let mut selected = selected.write();
        selected.retain(|known| *known != id);
        if is_checked {
            selected.push(id);
        }
    };
    rsx! {
        DirectionalDrawer {
            DirectionalDrawerTrigger { class: button_variants(ButtonVariant::Outline, ButtonSize::default()),
                FilterIcon {}
                "Filters"
            }
            DirectionalDrawerContent { side: DrawerSide::Right,
                DirectionalDrawerHeader {
                    DirectionalDrawerTitle { "Filters" }
                    DirectionalDrawerDescription { "Choose which issues the board shows" }
                }
                fieldset { class: "flex flex-col gap-3",
                    legend { class: "text-muted-foreground mb-2 text-xs", "Status" }
                    for status in STATUSES {
                        div { key: "{status.id}", class: "flex items-center gap-2.5",
                            Checkbox {
                                id: "status-{status.id}",
                                checked: selected.read().contains(&status.id),
                                on_checked_change: move |checked| set_status(status.id, checked),
                            }
                            Label { r#for: "status-{status.id}", class: "flex-1", {status.name} }
                            span { class: "text-muted-foreground text-xs tabular-nums", "{status.count}" }
                        }
                    }
                }
                DirectionalDrawerFooter {
                    DirectionalDrawerClose { class: button_variants(ButtonVariant::default(), ButtonSize::default()),
                        {label}
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| selected.set(Vec::new()),
                        "Clear filters"
                    }
                }
            }
        }
    }
}

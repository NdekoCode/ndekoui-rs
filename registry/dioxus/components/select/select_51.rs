use dioxus::prelude::*;
use ndekoui_dioxus::aria_list_box::{
    Header, ListBox, ListBoxItem, ListBoxSection, SelectionMode, Separator,
};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::recipes::{CONTROL_RECIPE, MENU_ITEM, MENU_LABEL, MENU_SEPARATOR};
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;

struct Filling {
    id: &'static str,
    label: &'static str,
}

struct Section {
    name: &'static str,
    items: &'static [Filling],
}

static SECTIONS: [Section; 3] = [
    Section {
        name: "Veggies",
        items: &[
            Filling {
                id: "lettuce",
                label: "Lettuce",
            },
            Filling {
                id: "tomato",
                label: "Tomato",
            },
            Filling {
                id: "onion",
                label: "Onion",
            },
        ],
    },
    Section {
        name: "Protein",
        items: &[
            Filling {
                id: "ham",
                label: "Ham",
            },
            Filling {
                id: "tuna",
                label: "Tuna",
            },
            Filling {
                id: "tofu",
                label: "Tofu",
            },
        ],
    },
    Section {
        name: "Condiments",
        items: &[
            Filling {
                id: "mayonnaise",
                label: "Mayonnaise",
            },
            Filling {
                id: "mustard",
                label: "Mustard",
            },
            Filling {
                id: "ranch",
                label: "Ranch",
            },
        ],
    },
];

const LIST_BOX_LOOK: &str = "flex max-h-72 min-h-20 flex-col overflow-y-auto p-1 outline-none";

const LIST_BOX_FOCUS: &str = "has-[[data-focus-visible]]:border-foreground/30 has-[[data-focus-visible]]:ring-ring/25 has-[[data-focus-visible]]:ring-[3px]";

const OPTION_LOOK: &str =
    "cursor-pointer pr-8 data-focused:bg-foreground/5 data-hovered:bg-foreground/5";

const MARK: &str =
    "absolute right-1.5 transition-[scale,opacity] duration-150 ease-(--ease-out-strong)";

fn mark_state_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "scale-100 opacity-100";
    }
    "scale-75 opacity-0 duration-100"
}

fn mark_class_of(is_selected: bool) -> String {
    let state = mark_state_of(is_selected);
    cn(&[MARK, state])
}

/// A list box of sandwich fillings in three sections, any number selected.
#[component]
pub fn Select51() -> Element {
    let label_id = use_id();
    let list_box = cn(&[CONTROL_RECIPE, LIST_BOX_LOOK, LIST_BOX_FOCUS]);
    let option = cn(&[MENU_ITEM, OPTION_LOOK]);
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { id: "{label_id}", "Sandwich fillings" }
            ListBox {
                aria_labelledby: label_id.clone(),
                selection_mode: SelectionMode::Multiple,
                default_selected_keys: vec!["lettuce", "tuna"],
                class: list_box,
                for (index, section) in SECTIONS.iter().enumerate() {
                    if index > 0 {
                        Separator { class: MENU_SEPARATOR }
                    }
                    ListBoxSection { class: "flex flex-col gap-0.5",
                        Header { class: MENU_LABEL, "{section.name}" }
                        for item in section.items.iter() {
                            ListBoxItem {
                                id: item.id,
                                text_value: item.label,
                                class: option.clone(),
                                render: move |is_selected: bool| rsx! {
                                    {item.label}
                                    SelectedMark { class: mark_class_of(is_selected) }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

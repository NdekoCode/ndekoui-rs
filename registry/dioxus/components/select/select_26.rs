use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator,
    SelectTrigger, SelectValue,
};

struct Technology {
    value: &'static str,
    label: &'static str,
}

struct Group {
    label: &'static str,
    items: &'static [Technology],
}

const GROUPS: &[Group] = &[
    Group {
        label: "Frontend",
        items: &[
            Technology {
                value: "react",
                label: "React",
            },
            Technology {
                value: "vue",
                label: "Vue",
            },
            Technology {
                value: "angular",
                label: "Angular",
            },
        ],
    },
    Group {
        label: "Backend",
        items: &[
            Technology {
                value: "nodejs",
                label: "Node.js",
            },
            Technology {
                value: "python",
                label: "Python",
            },
            Technology {
                value: "java",
                label: "Java",
            },
        ],
    },
];

/// The label the trigger shows for one row's value.
fn technology_item_label(row: &Technology) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of every group.
fn groups_item_labels() -> Vec<ItemLabel> {
    let rows = GROUPS.iter().flat_map(|group| group.items.iter());
    rows.map(technology_item_label).collect()
}

/// A select whose groups of options are split by a line.
#[component]
pub fn Select26() -> Element {
    let items = groups_item_labels();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Technology" }
            Select { items, default_value: "react",
                SelectTrigger {
                    SelectValue { placeholder: "Pick a technology" }
                }
                SelectContent {
                    for (index, group) in GROUPS.iter().enumerate() {
                        Fragment { key: "{group.label}",
                            if index > 0 {
                                SelectSeparator {}
                            }
                            SelectGroup {
                                SelectLabel { "{group.label}" }
                                for technology in group.items.iter() {
                                    SelectItem {
                                        key: "{technology.value}",
                                        value: "{technology.value}",
                                        "{technology.label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

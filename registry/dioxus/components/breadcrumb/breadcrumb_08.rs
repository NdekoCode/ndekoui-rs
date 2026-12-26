use dioxus::prelude::*;
use ndekoui_dioxus::icons::DatabaseIcon;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbSeparator,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Database {
    value: &'static str,
    label: &'static str,
}

const DATABASES: [Database; 3] = [
    Database {
        value: "orion",
        label: "Orion",
    },
    Database {
        value: "sigma",
        label: "Sigma",
    },
    Database {
        value: "dorado",
        label: "Dorado",
    },
];

fn database_item_label(row: &Database) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn databases_item_labels() -> Vec<ItemLabel> {
    DATABASES.iter().map(database_item_label).collect()
}

#[component]
pub fn Breadcrumb08() -> Element {
    let items = databases_item_labels();
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", "Databases" }
                }
                BreadcrumbSeparator {
                }
                BreadcrumbItem {
                    Select { items, default_value: "orion",
                        SelectTrigger {
                            aria_label: "Select database",
                            class: "w-fit min-w-36",
                            DatabaseIcon { class: "text-muted-foreground" }
                            SelectValue {
                            }
                        }
                        SelectContent {
                            for database in DATABASES.iter() {
                                SelectItem {
                                    key: "{database.value}",
                                    value: "{database.value}",
                                    "{database.label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

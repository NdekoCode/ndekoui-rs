use leptos::prelude::*;
use ndekoui_leptos::icons::DatabaseIcon;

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

/// The label the trigger shows for one row's value.
fn database_item_label(row: &Database) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `DATABASES`.
fn databases_item_labels() -> Vec<ItemLabel> {
    DATABASES.iter().map(database_item_label).collect()
}

fn database_of(database: &'static Database) -> impl IntoView + use<> {
    let value = database.value;
    let text = database.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

/// The last step is a select that switches between databases.
#[component]
pub fn Breadcrumb08() -> impl IntoView {
    let databases = move || {
        let databases = DATABASES.iter().map(database_of);
        databases.collect_view()
    };
    let items = databases_item_labels();
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#">"Databases"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <Select items=items default_value="orion">
                        <SelectTrigger attr:aria-label="Select database" class="w-fit min-w-36">
                            <DatabaseIcon class="text-muted-foreground" />
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>{databases}</SelectContent>
                    </Select>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

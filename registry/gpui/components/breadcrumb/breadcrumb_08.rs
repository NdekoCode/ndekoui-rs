use ndekoui_gpui::icons::DatabaseIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbSeparator,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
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

pub struct Breadcrumb08 {
    key: Key,
}

component!(Breadcrumb08);
ndekoui_gpui::default_new!(Breadcrumb08);

#[allow(dead_code)]
impl Breadcrumb08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Breadcrumb08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = databases_item_labels();
        Breadcrumb::new().child(
            BreadcrumbList::new()
                .child(
                    BreadcrumbItem::new().child(BreadcrumbLink::new().href("#").child("Databases")),
                )
                .child(BreadcrumbSeparator::new())
                .child(
                    BreadcrumbItem::new().child(
                        Select::new()
                            .items(items)
                            .default_value("orion")
                            .child(
                                SelectTrigger::new()
                                    .look(Look::new().w_fit().min_w(rems(9.0)))
                                    .aria_label("Select database")
                                    .child(
                                        DatabaseIcon::new()
                                            .look(Look::new().text_color(theme().muted_foreground)),
                                    )
                                    .child(SelectValue::new()),
                            )
                            .child(SelectContent::new().children(DATABASES.iter().map(
                                |database| {
                                    SelectItem::new()
                                        .key(database.value)
                                        .value(database.value)
                                        .child(database.label)
                                },
                            ))),
                    ),
                ),
        )
    }
}

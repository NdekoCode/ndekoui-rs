use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct DataRow {
    pub id: String,
    pub label: String,
    pub cells: Vec<String>,
}

#[component]
pub fn DataTable(
    #[props(into)] caption: String,
    columns: Vec<String>,
    rows: Vec<DataRow>,
) -> Element {
    rsx! {
        div { class: "sr-only",
            table {
                caption { "{caption}" }
                thead {
                    tr {
                        for column in columns {
                            th { key: "{column}", scope: "col", "{column}" }
                        }
                    }
                }
                tbody {
                    for row in rows {
                        tr { key: "{row.id}",
                            th { scope: "row", "{row.label}" }
                            for (index, cell) in row.cells.iter().enumerate() {
                                td { key: "{index}", "{cell}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

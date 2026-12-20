use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct DataRow {
    pub id: String,
    /// The heading of the row: a day, a category, a step.
    pub label: String,
    pub cells: Vec<String>,
}

/// The numbers a chart draws, as a table for screen readers. It is taken out of the flow, so the
/// piece it sits in has to be positioned.
#[component]
pub fn DataTable(
    #[props(into)] caption: String,
    /// The heading of the label column first, then one per cell.
    columns: Vec<String>,
    rows: Vec<DataRow>,
) -> Element {
    rsx! {
        table { class: "sr-only",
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

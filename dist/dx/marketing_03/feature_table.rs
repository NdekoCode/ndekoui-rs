use dioxus::prelude::*;

use super::data::FEATURE_GROUPS;

/// The grouped table of everything the plan includes.
#[component]
pub fn FeatureTable() -> Element {
    rsx! {
        table { class: "w-full text-[13px]",
            caption { class: "sr-only", "What the Studio plan includes" }
            thead {
                tr { class: "hairline-b border-border text-muted-foreground text-xs",
                    th { scope: "col", class: "pb-3 text-left font-medium", "Feature" }
                    th { scope: "col", class: "pb-3 text-right font-medium", "In the Studio plan" }
                }
            }
            for group in FEATURE_GROUPS.iter() {
                tbody { key: "{group.title}",
                    tr {
                        th {
                            scope: "rowgroup",
                            colspan: "2",
                            class: "pt-7 pb-2 text-left text-sm font-medium",
                            "{group.title}"
                        }
                    }
                    for row in group.rows.iter() {
                        tr {
                            key: "{row.feature}",
                            class: "hairline-b border-border",
                            th {
                                scope: "row",
                                class: "py-3 pe-4 text-left font-normal",
                                "{row.feature}"
                            }
                            td { class: "text-muted-foreground py-3 text-right", "{row.value}" }
                        }
                    }
                }
            }
        }
    }
}

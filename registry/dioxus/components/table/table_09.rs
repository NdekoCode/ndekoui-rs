use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableRow};

const ROW: &str = "*:border-border [&>:not(:last-child)]:hairline-r hover:bg-transparent";

const KEY_CELL: &str =
    "bg-foreground/[0.025] text-foreground h-auto w-32 py-2 text-[13px] font-medium";

fn currency(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

/// Field names on the left and one record's values on the right.
#[component]
pub fn Table09() -> Element {
    let text = currency(1000.0);
    rsx! {
        div { class: "bg-card hairline-ring ring-border mx-auto w-full max-w-lg overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            Table {
                TableBody {
                    TableRow { class: ROW,
                        TableHead { "scope": "row", class: KEY_CELL, "Name" }
                        TableCell { class: "py-2", "Kenji Watanabe" }
                    }
                    TableRow { class: ROW,
                        TableHead { "scope": "row", class: KEY_CELL, "Email" }
                        TableCell { class: "py-2", "kenji.watanabe@example.com" }
                    }
                    TableRow { class: ROW,
                        TableHead { "scope": "row", class: KEY_CELL, "Location" }
                        TableCell { class: "py-2", "Osaka, Japan" }
                    }
                    TableRow { class: ROW,
                        TableHead { "scope": "row", class: KEY_CELL, "Status" }
                        TableCell { class: "py-2",
                            Badge { variant: BadgeVariant::Success, "Active" }
                        }
                    }
                    TableRow { class: ROW,
                        TableHead { "scope": "row", class: KEY_CELL, "Balance" }
                        TableCell { class: "py-2 tabular-nums", {text} }
                    }
                }
            }
        }
    }
}

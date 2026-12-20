//! The invoice of ndekoui's Lens page, as
//! `app/docs/lens/lens-fine-print.tsx` draws it: the lens stays on it.

use dioxus::prelude::*;

use crate::components::core::lens::{Lens, LensPosition};

struct Line {
    label: &'static str,
    amount: &'static str,
}

const LINES: [Line; 4] = [
    Line {
        label: "Workspace seats, 12 at $8",
        amount: "$96.00",
    },
    Line {
        label: "Extra storage, 200 GB",
        amount: "$14.00",
    },
    Line {
        label: "Annual discount, 10%",
        amount: "-$11.00",
    },
    Line {
        label: "Tax, 16%",
        amount: "$15.84",
    },
];

const FIRST_POSITION: LensPosition = LensPosition { x: 250.0, y: 92.0 };

fn line_row_of(line: Line) -> Element {
    rsx! {
        li { class: "text-muted-foreground flex justify-between gap-4 text-[9px] tabular-nums",
            span {
                {line.label}
            }
            span { class: "text-foreground",
                {line.amount}
            }
        }
    }
}

#[component]
pub fn LensFinePrint() -> Element {
    rsx! {
        div { class: "w-full max-w-sm p-4",
            Lens {
                zoom: 2.2,
                size: 140.0,
                always_visible: true,
                default_position: FIRST_POSITION,
                label: "Magnifier over the lines of an invoice",
                class: "bg-card hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div { class: "p-4",
                    div { class: "flex items-baseline justify-between",
                        h3 { class: "text-sm font-medium", "Invoice 2026-114" }
                        span { class: "text-muted-foreground text-[9px]", "Illustrative" }
                    }
                    ul { class: "mt-3 flex flex-col gap-1.5",
                        for item in LINES {
                            {line_row_of(item)}
                        }
                    }
                    div { class: "mt-3 flex justify-between text-[11px] font-medium tabular-nums",
                        span { "Total due" }
                        span { "$114.84" }
                    }
                }
            }
        }
    }
}

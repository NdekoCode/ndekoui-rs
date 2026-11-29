use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::input::Input as InputPrimitive;

use crate::components::ui::field::{Field, FieldLabel};

const GROUP: &str = "w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 flex h-8 items-stretch overflow-hidden focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const BARE_INPUT: &str =
    "placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent px-2.5 outline-none";

const SEPARATOR: &str = "bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0";

/// A price with an inline currency sign and a segment for its code.
#[component]
pub fn Input16() -> Element {
    let class = cn(&[BARE_INPUT, "ps-6 tabular-nums"]);
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Price" }
            div { class: GROUP,
                span { class: "relative flex min-w-0 flex-1",
                    span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 select-none",
                        "€"
                    }
                    InputPrimitive {
                        class,
                        placeholder: "0.00",
                        inputmode: "decimal",
                    }
                }
                span { class: SEPARATOR, aria_hidden: "true" }
                span { class: "text-muted-foreground flex items-center px-2.5 select-none",
                    "EUR"
                }
            }
        }
    }
}

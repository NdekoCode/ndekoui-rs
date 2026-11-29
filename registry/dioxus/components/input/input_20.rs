use dioxus::prelude::*;
use ndekoui_dioxus::icons::DownloadIcon;
use ndekoui_dioxus::input::Input as InputPrimitive;

use crate::components::ui::field::{Field, FieldLabel};

const GROUP: &str = "w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 flex h-8 items-stretch overflow-hidden focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const BARE_INPUT: &str =
    "placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent px-2.5 outline-none";

const SEGMENT_BUTTON: &str = "text-muted-foreground hover:bg-foreground/[0.03] hover:text-foreground focus-visible:bg-foreground/5 focus-visible:text-foreground flex w-8 shrink-0 cursor-pointer items-center justify-center outline-none transition-colors disabled:pointer-events-none disabled:opacity-50";

const SEPARATOR: &str = "bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0";

/// A download button in its own segment after an invoice number.
#[component]
pub fn Input20() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Invoice number" }
            div { class: GROUP,
                InputPrimitive { class: BARE_INPUT, placeholder: "INV-2041" }
                span { class: SEPARATOR, aria_hidden: "true" }
                button {
                    r#type: "button",
                    class: SEGMENT_BUTTON,
                    aria_label: "Download invoice",
                    DownloadIcon { class: "size-4" }
                }
            }
        }
    }
}

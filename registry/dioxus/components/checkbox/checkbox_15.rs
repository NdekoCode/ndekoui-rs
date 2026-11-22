use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const CHOICE_CARD: &str = concat!(
    "relative flex w-full items-start gap-2 rounded-xl bg-card p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

#[component]
fn MastercardMark() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            class: "keycap-3d text-foreground inline-flex h-6 w-8 shrink-0 items-center justify-center rounded-sm",
            svg {
                width: "20",
                height: "12.5",
                "viewBox": "0 0 24 15",
                "fill": "currentColor",
                circle {
                    "cx": "7.5",
                    "cy": "7.5",
                    "r": "7.5",
                    "fill-opacity": "0.85",
                }
                circle {
                    "cx": "16.5",
                    "cy": "7.5",
                    "r": "7.5",
                    "fill-opacity": "0.45",
                }
            }
        }
    }
}

/// A checkbox card for a saved card, led by its brand mark.
#[component]
pub fn Checkbox15() -> Element {
    let id = use_id();
    let description_id = format!("{id}-description");
    rsx! {
        div { class: CHOICE_CARD,
            Checkbox {
                id: "{id}",
                aria_describedby: "{description_id}",
                class: "order-1 after:absolute after:inset-0",
            }
            div { class: "flex grow items-start gap-3",
                MastercardMark {
                }
                div { class: "grid gap-1.5",
                    Label { r#for: "{id}",
                        "Mastercard ending in 8821"
                        {" "}
                        span { class: "text-muted-foreground text-xs leading-[inherit] font-normal",
                            "(Expires 09/28)"
                        }
                    }
                    p {
                        id: "{description_id}",
                        class: "text-muted-foreground text-xs",
                        "Save this card for your next orders."
                    }
                }
            }
        }
    }
}

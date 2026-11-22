use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const CHOICE_CARD: &str = concat!(
    "relative flex w-full items-start gap-2 rounded-xl bg-card p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

#[component]
fn SupabaseMark() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            class: "keycap-3d text-foreground inline-flex size-8 shrink-0 items-center justify-center rounded-lg",
            svg {
                width: "18",
                height: "18",
                "viewBox": "6 6 20 20",
                "fill": "currentColor",
                path {
                    "fill-opacity": "0.55",
                    "d": "M17.63 25.52c-.506.637-1.533.287-1.545-.526l-.178-11.903h8.003c1.45 0 2.259 1.674 1.357 2.81l-7.637 9.618Z",
                }
                path { "d": "M14.375 6.367c.506-.638 1.532-.289 1.544.525l.078 11.903H8.094c-1.45 0-2.258-1.674-1.357-2.81l7.638-9.618Z" }
            }
        }
    }
}

/// A checkbox card for an integration, led by its logo on a key cap.
#[component]
pub fn Checkbox16() -> Element {
    let id = use_id();
    let description_id = format!("{id}-description");
    rsx! {
        div { class: CHOICE_CARD,
            Checkbox {
                id: "{id}",
                aria_describedby: "{description_id}",
                class: "order-1 after:absolute after:inset-0",
            }
            div { class: "flex grow items-center gap-3",
                SupabaseMark {
                }
                div { class: "grid gap-1.5",
                    Label { r#for: "{id}",
                        "Supabase"
                        {" "}
                        span { class: "text-muted-foreground text-xs leading-[inherit] font-normal",
                            "(Database)"
                        }
                    }
                    p {
                        id: "{description_id}",
                        class: "text-muted-foreground text-xs",
                        "Add Postgres, auth and storage to the new project."
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BrushIcon, EraserIcon, Icon, IconProps, ScissorsIcon, SwatchBookIcon};
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Tool {
    value: &'static str,
    label: &'static str,
    icon: Icon,
}

const TOOLS: &[Tool] = &[
    Tool {
        value: "palette",
        label: "Palette",
        icon: SwatchBookIcon,
    },
    Tool {
        value: "brush",
        label: "Brush",
        icon: BrushIcon,
    },
    Tool {
        value: "eraser",
        label: "Eraser",
        icon: EraserIcon,
    },
    Tool {
        value: "cut",
        label: "Cut",
        icon: ScissorsIcon,
    },
];

const CHOICE_CARD: &str = concat!(
    "relative flex flex-col gap-4 rounded-xl bg-card p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

/// A two-column grid of tool tiles where one is picked.
#[component]
pub fn Radio11() -> Element {
    let id = use_id();
    rsx! {
        RadioGroup {
            default_value: "palette",
            aria_label: "Tool",
            class: "w-full grid-cols-2",
            {
                TOOLS
                    .iter()
                    .map(|tool| {
                        let item_id = format!("{id}-{}", tool.value);
                        rsx! {
                            div { key: "{tool.value}", class: CHOICE_CARD,
                                div { class: "flex justify-between gap-2",
                                    RadioGroupItem {
                                        value: "{tool.value}",
                                        id: "{item_id}",
                                        class: "order-1 after:absolute after:inset-0",
                                    }
                                    {
                                        (tool
                                            .icon)(IconProps {
                                            class: Some("text-muted-foreground size-4".to_string()),
                                            ..Default::default()
                                        })
                                    }
                                }
                                Label { r#for: "{item_id}", "{tool.label}" }
                            }
                        }
                    })
            }
        }
    }
}

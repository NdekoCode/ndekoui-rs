use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BrushIcon, EraserIcon, Icon, IconProps, ScissorsIcon, SwatchBookIcon};
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Tool {
    value: &'static str,
    label: &'static str,
    icon: Icon,
    default_checked: Option<bool>,
}

const TOOLS: &[Tool] = &[
    Tool {
        value: "palette",
        label: "Palette",
        icon: SwatchBookIcon,
        default_checked: Some(true),
    },
    Tool {
        value: "brush",
        label: "Brush",
        icon: BrushIcon,
        default_checked: None,
    },
    Tool {
        value: "eraser",
        label: "Eraser",
        icon: EraserIcon,
        default_checked: None,
    },
    Tool {
        value: "cut",
        label: "Cut",
        icon: ScissorsIcon,
        default_checked: None,
    },
];

const CHOICE_CARD: &str = concat!(
    "relative flex flex-col gap-4 rounded-xl bg-card p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

/// A two-column grid of tool tiles that can each be checked.
#[component]
pub fn Checkbox17() -> Element {
    let id = use_id();
    rsx! {
        div {
            role: "group",
            aria_label: "Tools",
            class: "grid w-full grid-cols-2 gap-3",
            {
                TOOLS
                    .iter()
                    .map(|tool| {
                        let item_id = format!("{id}-{}", tool.value);
                        rsx! {
                            div { key: "{tool.value}", class: CHOICE_CARD,
                                div { class: "flex justify-between gap-2",
                                    Checkbox {
                                        id: "{item_id}",
                                        value: "{tool.value}",
                                        default_checked: tool.default_checked.unwrap_or_default(),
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

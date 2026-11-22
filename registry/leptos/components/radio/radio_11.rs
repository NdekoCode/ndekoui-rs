use leptos::prelude::*;
use ndekoui_leptos::icons::{BrushIcon, EraserIcon, Icon, IconProps, ScissorsIcon, SwatchBookIcon};
use ndekoui_leptos::use_id;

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

fn tool_of(tool: &'static Tool, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", tool.value);
    let value = tool.value;
    let glyph = (tool.icon)(
        IconProps::builder()
            .class("text-muted-foreground size-4")
            .build(),
    );
    let text = tool.label;
    view! {
        <div class=CHOICE_CARD>
            <div class="flex justify-between gap-2">
                <RadioGroupItem
                    value=value
                    id=item_id.clone()
                    class="order-1 after:absolute after:inset-0"
                />
                {glyph}
            </div>
            <Label attr:r#for=item_id.clone()>{text}</Label>
        </div>
    }
}

/// A two-column grid of tool tiles where one is picked.
#[component]
pub fn Radio11() -> impl IntoView {
    let id = use_id();
    let tools = {
        let id = id.clone();
        move || {
            let tools = TOOLS.iter().map(|entry| tool_of(entry, id.clone()));
            tools.collect_view()
        }
    };
    view! {
        <RadioGroup default_value="palette" attr:aria-label="Tool" class="w-full grid-cols-2">
            {tools}
        </RadioGroup>
    }
}

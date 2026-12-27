use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleIcon, Icon, IconProps, MousePointerIcon, SquareIcon, TriangleIcon, TypeIcon, ZoomInIcon,
    ZoomOutIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Kind, Tool};
use super::store::{Store, act};

const DOCK: &str = "pointer-events-auto bg-popover hairline-ring ring-border flex items-center gap-0.5 rounded-full p-1 shadow-lg shadow-black/8";

const TOOL: &str =
    "text-muted-foreground aria-pressed:bg-primary/10 aria-pressed:text-primary-ink rounded-full";

const TOOLS: [(Tool, &str, &str); 5] = [
    (Tool::Select, "Select", "V"),
    (Tool::Draw(Kind::Rectangle), "Rectangle", "R"),
    (Tool::Draw(Kind::Ellipse), "Ellipse", "O"),
    (Tool::Draw(Kind::Triangle), "Triangle", "G"),
    (Tool::Draw(Kind::Text), "Text", "T"),
];

pub fn icon_of(tool: Tool) -> Icon {
    match tool {
        Tool::Select => MousePointerIcon,
        Tool::Draw(Kind::Rectangle) => SquareIcon,
        Tool::Draw(Kind::Ellipse) => CircleIcon,
        Tool::Draw(Kind::Triangle) => TriangleIcon,
        Tool::Draw(Kind::Text) => TypeIcon,
    }
}

#[component]
pub fn ToolDock(store: Store) -> Element {
    let studio = store.read();
    let percent = (studio.zoom * 100.0).round();
    rsx! {
        div { class: "pointer-events-none absolute inset-x-0 bottom-3 z-10 flex flex-wrap justify-center gap-2 px-3",
            div { role: "toolbar", aria_label: "Tools", class: DOCK,
                for (tool, name, key) in TOOLS {
                    Button {
                        key: "{name}",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        class: TOOL,
                        title: "{name} ({key})",
                        aria_label: name,
                        aria_keyshortcuts: key,
                        aria_pressed: "{studio.tool == tool}",
                        onclick: move |_| act(store, |studio| studio.tool = tool),
                        {(icon_of(tool))(IconProps::default())}
                    }
                }
            }
            div { role: "group", aria_label: "Zoom", class: DOCK,
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    class: TOOL,
                    aria_label: "Zoom out",
                    onclick: move |_| act(store, |studio| studio.zoom_by(false)),
                    ZoomOutIcon {}
                }
                button {
                    r#type: "button",
                    title: "Fit the page",
                    aria_label: "{percent} percent. Fit the page",
                    class: "hover:bg-foreground/[0.05] focus-visible:ring-ring/40 h-9 w-14 cursor-pointer rounded-full text-[13px] tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px]",
                    onclick: move |_| act(store, |studio| studio.is_fitted = true),
                    "{percent}%"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    class: TOOL,
                    aria_label: "Zoom in",
                    onclick: move |_| act(store, |studio| studio.zoom_by(true)),
                    ZoomInIcon {}
                }
            }
        }
    }
}

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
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

fn tool_button(store: Store, tool: Tool, name: &'static str, key: &'static str) -> impl IntoView {
    let icon = icon_of(tool);
    let is_chosen = move || store.with(|studio| studio.tool == tool).to_string();
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=TOOL
            attr:title=format!("{name} ({key})")
            attr:aria-label=name
            attr:aria-keyshortcuts=key
            attr:aria-pressed=is_chosen
            on_click=move |_: ev::MouseEvent| act(store, |studio| studio.tool = tool)
        >
            {icon(IconProps::builder().build())}
        </Button>
    }
}

#[component]
pub fn ToolDock(store: Store) -> impl IntoView {
    let percent = Memo::new(move |_| {
        let zoom = store.with(|studio| studio.zoom);
        (zoom * 100.0).round()
    });
    let tools = TOOLS.into_iter();
    let tools = tools.map(|(tool, name, key)| tool_button(store, tool, name, key));
    let tools = tools.collect_view();
    view! {
        <div class="pointer-events-none absolute inset-x-0 bottom-3 z-10 flex flex-wrap justify-center gap-2 px-3">
            <div role="toolbar" aria-label="Tools" class=DOCK>
                {tools}
            </div>
            <div role="group" aria-label="Zoom" class=DOCK>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    class=TOOL
                    attr:aria-label="Zoom out"
                    on_click=move |_: ev::MouseEvent| act(store, |studio| studio.zoom_by(false))
                >
                    <ZoomOutIcon />
                </Button>
                <button
                    type="button"
                    title="Fit the page"
                    aria-label=move || format!("{} percent. Fit the page", percent.get())
                    class="hover:bg-foreground/[0.05] focus-visible:ring-ring/40 h-9 w-14 cursor-pointer rounded-full text-[13px] tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px]"
                    on:click=move |_| act(store, |studio| studio.is_fitted = true)
                >
                    {move || format!("{}%", percent.get())}
                </button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    class=TOOL
                    attr:aria-label="Zoom in"
                    on_click=move |_: ev::MouseEvent| act(store, |studio| studio.zoom_by(true))
                >
                    <ZoomInIcon />
                </Button>
            </div>
        </div>
    }
}

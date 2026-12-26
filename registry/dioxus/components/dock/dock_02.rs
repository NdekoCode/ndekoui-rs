use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleIcon, Icon, IconProps, MousePointerIcon, SquareIcon, StickyNoteIcon, Trash2Icon, TypeIcon,
};
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::page_moves::focus_on;

const CELL_PX: usize = 36;

const BOARD: &str = "bg-card hairline-ring ring-border focus-visible:ring-ring/50 relative h-96 w-full touch-manipulation overflow-hidden rounded-xl outline-none";

const DOCK: &str = "surface-raised absolute inset-x-0 bottom-3 mx-auto flex w-fit max-w-[calc(100%-1rem)] items-center gap-1 rounded-full p-1";

const TOOL: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/40 aria-checked:text-primary-foreground relative z-10 flex size-9 cursor-pointer items-center justify-center rounded-full outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-4";

const THUMB: &str = "bg-primary absolute top-0 left-0 size-9 rounded-full transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const SHAPE: &str = "absolute flex items-center justify-center transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-75 starting:opacity-0 motion-reduce:transition-opacity";

struct Tool {
    name: &'static str,
    key: &'static str,
    icon: Icon,
    size: (f64, f64),
    look: &'static str,
}

const TOOLS: [Tool; 5] = [
    Tool {
        key: "v",
        name: "Select",
        icon: MousePointerIcon,
        size: (0.0, 0.0),
        look: "",
    },
    Tool {
        key: "r",
        name: "Rectangle",
        icon: SquareIcon,
        size: (112.0, 72.0),
        look: "bg-chart-1/15 hairline-ring ring-chart-1/50 rounded-lg",
    },
    Tool {
        key: "o",
        name: "Ellipse",
        icon: CircleIcon,
        size: (80.0, 80.0),
        look: "bg-chart-2/15 hairline-ring ring-chart-2/50 rounded-full",
    },
    Tool {
        key: "t",
        name: "Text",
        icon: TypeIcon,
        size: (96.0, 28.0),
        look: "text-sm font-medium",
    },
    Tool {
        key: "n",
        name: "Note",
        icon: StickyNoteIcon,
        size: (96.0, 96.0),
        look: "bg-chart-3/15 hairline-ring ring-chart-3/40 rounded-md p-2 text-xs",
    },
];

const NUDGE_PX: f64 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    id: usize,
    tool: usize,
    x: f64,
    y: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Board {
    tool: usize,
    shapes: Vec<Shape>,
    picked: Option<usize>,
    next_id: usize,
}

impl Board {
    fn new() -> Self {
        let mut board = Self {
            tool: 1,
            shapes: Vec::new(),
            picked: None,
            next_id: 1,
        };
        board.place(120.0, 90.0);
        board.tool = 4;
        board.place(230.0, 170.0);
        board.tool = 1;
        board.picked = None;
        board
    }

    fn place(&mut self, x: f64, y: f64) {
        if self.tool == 0 {
            self.picked = None;
            return;
        }
        let shape = Shape {
            id: self.next_id,
            tool: self.tool,
            x,
            y,
        };
        self.shapes.push(shape);
        self.picked = Some(shape.id);
        self.next_id += 1;
    }

    fn pick(&mut self, id: usize) {
        self.tool = 0;
        self.picked = Some(id);
    }

    fn remove_picked(&mut self) {
        let picked = self.picked;
        self.shapes.retain(|shape| Some(shape.id) != picked);
        self.picked = None;
    }

    fn nudge(&mut self, x: f64, y: f64) -> bool {
        let picked = self.picked;
        let mut shapes = self.shapes.iter_mut();
        let found = shapes.find(|shape| Some(shape.id) == picked);
        let Some(shape) = found else {
            return false;
        };
        shape.x += x;
        shape.y += y;
        true
    }

    fn style_of(&self, id: usize) -> String {
        let mut shapes = self.shapes.iter();
        let Some(shape) = shapes.find(|shape| shape.id == id) else {
            return String::new();
        };
        let (width, height) = TOOLS[shape.tool].size;
        let left = shape.x - width / 2.0;
        let top = shape.y - height / 2.0;
        format!("left:{left}px;top:{top}px;width:{width}px;height:{height}px")
    }

    fn press(&mut self, key: &str) -> bool {
        let letter = key.to_lowercase();
        let tool = TOOLS.iter().position(|tool| tool.key == letter);
        if let Some(tool) = tool {
            self.tool = tool;
            return true;
        }
        match key {
            "ArrowLeft" => return self.nudge(-NUDGE_PX, 0.0),
            "ArrowRight" => return self.nudge(NUDGE_PX, 0.0),
            "ArrowUp" => return self.nudge(0.0, -NUDGE_PX),
            "ArrowDown" => return self.nudge(0.0, NUDGE_PX),
            "Backspace" | "Delete" => self.remove_picked(),
            "Escape" => self.picked = None,
            _ => return false,
        }
        true
    }

    fn hint(&self) -> &'static str {
        if self.shapes.is_empty() {
            return "The board is empty. Pick a shape, then press anywhere.";
        }
        if self.picked.is_some() {
            return "Arrow keys move the shape, Delete removes it.";
        }
        if self.tool == 0 {
            return "Press a shape to pick it.";
        }
        "Press anywhere on the board to place it."
    }
}

fn thumb_style_of(tool: usize) -> String {
    let left = tool * CELL_PX;
    format!("transform:translateX({left}px)")
}

fn shape_text_of(tool: usize) -> &'static str {
    match tool {
        3 => "A title",
        4 => "Ask Suri about the crates",
        _ => "",
    }
}

fn picked_class_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "outline-primary outline-2 outline-offset-2";
    }
    ""
}

#[component]
pub fn Dock02() -> Element {
    let mut board = use_signal(Board::new);
    let id = use_id();
    let board_id = use_signal(|| id);
    let press_key = move |event: KeyboardEvent| {
        let is_command = event.modifiers().meta() || event.modifiers().ctrl();
        if is_command {
            return;
        }
        let key = event.key().to_string();
        let count = board.peek().shapes.len();
        let is_handled = board.write().press(&key);
        let has_removed = board.peek().shapes.len() < count;
        if has_removed {
            focus_on(&board_id.peek());
        }
        if is_handled {
            event.prevent_default();
        }
    };
    let remove = move |_: MouseEvent| {
        board.write().remove_picked();
        focus_on(&board_id.peek());
    };
    let place = move |event: PointerEvent| {
        let is_main = event.trigger_button() == Some(MouseButton::Primary);
        if !is_main {
            return;
        }
        let point = event.element_coordinates();
        board.write().place(point.x, point.y);
    };
    rsx! {
        section {
            aria_label: "Drawing board",
            class: "flex w-full max-w-2xl flex-col gap-2",
            onkeydown: press_key,
            div {
                id: board_id.peek().clone(),
                tabindex: "0",
                role: "group",
                aria_label: "Board, letters choose a tool",
                class: BOARD,
                onpointerdown: place,
                for shape in board.read().shapes.clone() {
                    button {
                        key: "{shape.id}",
                        r#type: "button",
                        aria_label: TOOLS[shape.tool].name,
                        aria_pressed: (board.read().picked == Some(shape.id)).to_string(),
                        class: cn(&[SHAPE, TOOLS[shape.tool].look, picked_class_of(board.read().picked == Some(shape.id))]),
                        style: board.read().style_of(shape.id),
                        onpointerdown: move |event: PointerEvent| event.stop_propagation(),
                        onclick: move |_| board.write().pick(shape.id),
                        span { class: "pointer-events-none text-center",
                            {shape_text_of(shape.tool)}
                        }
                    }
                }
                div {
                    class: DOCK,
                    onpointerdown: move |event: PointerEvent| event.stop_propagation(),
                    div { role: "radiogroup", aria_label: "Tools", class: "relative flex",
                        span {
                            aria_hidden: "true",
                            class: THUMB,
                            style: thumb_style_of(board.read().tool),
                        }
                        for index in 0..TOOLS.len() {
                            button {
                                key: "{index}",
                                r#type: "button",
                                role: "radio",
                                aria_checked: (board.read().tool == index).to_string(),
                                aria_label: TOOLS[index].name,
                                aria_keyshortcuts: TOOLS[index].key,
                                title: TOOLS[index].name,
                                class: TOOL,
                                onclick: move |_| board.write().tool = index,
                                {(TOOLS[index].icon)(IconProps::default())}
                            }
                        }
                    }
                    span { aria_hidden: "true", class: "bg-border mx-1 h-5 w-px" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Delete the picked shape",
                        disabled: board.read().picked.is_none(),
                        onclick: remove,
                        Trash2Icon {}
                    }
                }
            }
            div {
                class: "text-muted-foreground flex flex-wrap items-center justify-between gap-2 text-xs",
                p { role: "status", {board.read().hint()} }
                p { aria_hidden: "true", class: "flex items-center gap-1",
                    for index in 0..TOOLS.len() {
                        Kbd { key: "{index}", {TOOLS[index].key.to_uppercase()} }
                    }
                }
            }
        }
    }
}

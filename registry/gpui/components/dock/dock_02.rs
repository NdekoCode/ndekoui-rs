use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{
    CircleIcon, Icon, MousePointerIcon, SquareIcon, StickyNoteIcon, Trash2Icon, TypeIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::page_moves::focus_on;

const CELL_PX: usize = 36;

fn board_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .h_96()
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .focus_visible(|look| look.ring_color(theme().ring.opacity(0.5)))
}

fn dock_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_0()
        .right_0()
        .bottom_3()
        .mx_auto()
        .flex()
        .w_fit()
        .max_w_calc(1.0, px(-16.0))
        .items_center()
        .gap_1()
        .rounded_full()
        .p_1()
}

fn tool_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .relative()
        .z(10)
        .flex()
        .size_9()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-checked", |look| {
            look.text_color(theme().primary_foreground)
        })
        .svg_look(|look| look.size_4())
}

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .top_0()
        .left_0()
        .size_9()
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn shape_look() -> Look {
    Look::new()
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.scale(0.75).opacity(0.0))
}

struct Tool {
    name: &'static str,
    key: &'static str,
    icon: Icon,
    size: (f64, f64),
    look: fn() -> Look,
}

const TOOLS: [Tool; 5] = [
    Tool {
        key: "v",
        name: "Select",
        icon: MousePointerIcon,
        size: (0.0, 0.0),
        look: || Look::new(),
    },
    Tool {
        key: "r",
        name: "Rectangle",
        icon: SquareIcon,
        size: (112.0, 72.0),
        look: || {
            Look::new()
                .bg(theme().chart_1.opacity(0.15))
                .ring(theme().hairline, theme().chart_1.opacity(0.5))
                .rounded(theme().radius_lg)
        },
    },
    Tool {
        key: "o",
        name: "Ellipse",
        icon: CircleIcon,
        size: (80.0, 80.0),
        look: || {
            Look::new()
                .bg(theme().chart_2.opacity(0.15))
                .ring(theme().hairline, theme().chart_2.opacity(0.5))
                .rounded_full()
        },
    },
    Tool {
        key: "t",
        name: "Text",
        icon: TypeIcon,
        size: (96.0, 28.0),
        look: || {
            Look::new()
                .text_sm()
                .line_height(rems(1.25))
                .font_weight(FontWeight::MEDIUM)
        },
    },
    Tool {
        key: "n",
        name: "Note",
        icon: StickyNoteIcon,
        size: (96.0, 96.0),
        look: || {
            Look::new()
                .bg(theme().chart_3.opacity(0.15))
                .ring(theme().hairline, theme().chart_3.opacity(0.4))
                .rounded(theme().radius_md)
                .p_2()
                .text_xs()
                .line_height(rems(1.0))
        },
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

    fn style_of(&self, id: usize) -> Look {
        let mut shapes = self.shapes.iter();
        let Some(shape) = shapes.find(|shape| shape.id == id) else {
            return Look::new();
        };
        let (width, height) = TOOLS[shape.tool].size;
        let left = shape.x - width / 2.0;
        let top = shape.y - height / 2.0;
        Look::new()
            .left(px(left as f32))
            .top(px(top as f32))
            .w(px(width as f32))
            .h(px(height as f32))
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

fn thumb_style_of(tool: usize) -> Look {
    let left = tool * CELL_PX;
    Look::new().translate_x(px(left as f32))
}

fn shape_text_of(tool: usize) -> &'static str {
    match tool {
        3 => "A title",
        4 => "Ask Suri about the crates",
        _ => "",
    }
}

fn picked_look_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new()
            .outline(px(2.0), theme().primary)
            .outline_offset(px(2.0));
    }
    Look::new()
}

pub struct Dock02 {
    key: Key,
}

component!(Dock02);
ndekoui_gpui::default_new!(Dock02);

#[allow(dead_code)]
impl Dock02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dock02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let board = use_signal(window, cx, Board::new);
        let id = use_id(window, cx);
        let board_id = use_signal(window, cx, || id);
        let press_key = {
            let board = board.clone();
            let board_id = board_id.clone();
            move |event: KeyDownEvent| {
                let is_command =
                    event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
                if is_command {
                    return;
                }
                let key = html::key_of(&event).to_string();
                let count = board.peek().shapes.len();
                let is_handled = board.write().press(&key);
                let has_removed = board.peek().shapes.len() < count;
                if has_removed {
                    focus_on(&board_id.peek());
                }
                if is_handled {
                    prevent_default();
                }
            }
        };
        let remove = {
            let board = board.clone();
            let board_id = board_id.clone();
            move |_: ClickEvent| {
                board.write().remove_picked();
                focus_on(&board_id.peek());
            }
        };
        let place = {
            let board = board.clone();
            move |event: PointerEvent| {
                let is_main = event.trigger_button() == Some(MouseButton::Left);
                if !is_main {
                    return;
                }
                let point = event.element_coordinates();
                board.write().place(point.x, point.y);
            }
        };
        html::tag()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .gap_2(),
            )
            .role(Role::Region)
            .aria_label("Drawing board")
            .on_key_down(press_key)
            .child(
                html::tag()
                    .look(board_look())
                    .id(board_id.peek().clone())
                    .tabindex(0)
                    .role(Role::Group)
                    .aria_label("Board, letters choose a tool")
                    .on_pointer_down(place)
                    .children(board.read().shapes.clone().into_iter().map(|shape| {
                        html::button()
                            .key(shape.id)
                            .look(cn([
                                cn([
                                    shape_look(),
                                    (TOOLS[shape.tool].look)(),
                                    picked_look_of(board.read().picked == Some(shape.id)),
                                ]),
                                board.read().style_of(shape.id),
                            ]))
                            .aria_label(TOOLS[shape.tool].name)
                            .aria_pressed(board.read().picked == Some(shape.id))
                            .on_pointer_down(move |_: PointerEvent| stop_propagation())
                            .on_click({
                                let board = board.clone();
                                let shape = shape.clone();
                                move |_| board.write().pick(shape.id)
                            })
                            .child(
                                div()
                                    .look(Look::new().pointer_events_none().text_center())
                                    .child(shape_text_of(shape.tool)),
                            )
                    }))
                    .child(
                        html::tag()
                            .look(dock_look())
                            .on_pointer_down(move |_: PointerEvent| stop_propagation())
                            .child(
                                div()
                                    .look(Look::new().relative().flex())
                                    .role(Role::RadioGroup)
                                    .aria_label("Tools")
                                    .child(
                                        div()
                                            .look(cn([
                                                thumb_look(),
                                                thumb_style_of(board.read().tool),
                                            ]))
                                            .data("aria-hidden", true),
                                    )
                                    .children((0..TOOLS.len()).map(|index| {
                                        html::button()
                                            .key(index)
                                            .look(tool_look())
                                            .role(Role::RadioButton)
                                            .aria_checked(board.read().tool == index)
                                            .aria_label(TOOLS[index].name)
                                            .aria_keyshortcuts(TOOLS[index].key)
                                            .title(TOOLS[index].name)
                                            .on_click({
                                                let board = board.clone();
                                                let index = index.clone();
                                                move |_| board.write().tool = index
                                            })
                                            .child((TOOLS[index].icon).draw().into_any_element())
                                    })),
                            )
                            .child(
                                div()
                                    .look(Look::new().bg(theme().border).mx_1().h_5().w_px())
                                    .data("aria-hidden", true),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Delete the picked shape")
                                    .disabled(board.read().picked.is_none())
                                    .on_click(remove)
                                    .child(Trash2Icon::new()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::Status)
                            .child(board.read().hint()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .data("aria-hidden", true)
                            .children((0..TOOLS.len()).map(|index| {
                                Kbd::new().key(index).child(TOOLS[index].key.to_uppercase())
                            })),
                    ),
            )
    }
}

use gpui::{KeyDownEvent, Orientation, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

const KEY_STEP: f64 = 16.0;

fn column_handle_look() -> Look {
    Look::new()
        .group("handle")
        .hidden()
        .w_3()
        .flex_shrink_0()
        .cursor_col_resize()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container(px(896.0), |look| look.flex())
}

fn row_handle_look() -> Look {
    Look::new()
        .group("handle")
        .hidden()
        .h_3()
        .w_full()
        .flex_shrink_0()
        .cursor_row_resize()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container(px(896.0), |look| look.flex())
}

fn line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("handle", |look| look.bg(theme().foreground.opacity(0.35)))
        .group_active("handle", |look| look.bg(theme().primary))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Bottom,
}

impl Edge {
    fn is_column(self) -> bool {
        self != Self::Bottom
    }

    fn orientation(self) -> Orientation {
        if self.is_column() {
            return Orientation::Vertical;
        }
        Orientation::Horizontal
    }

    fn handle_look(self) -> Look {
        if self.is_column() {
            return column_handle_look();
        }
        row_handle_look()
    }

    fn line_look(self) -> Look {
        if self.is_column() {
            return cn([line_look(), Look::new().h_8().w_1()]);
        }
        cn([line_look(), Look::new().h_1().w_8()])
    }

    fn growth_of(self, moved: f64) -> f64 {
        match self {
            Self::Left => moved,
            Self::Right | Self::Bottom => -moved,
        }
    }

    fn key_move_of(self, key: &str) -> Option<f64> {
        let moved = match (self.is_column(), key) {
            (true, "ArrowLeft") | (false, "ArrowUp") => -KEY_STEP,
            (true, "ArrowRight") | (false, "ArrowDown") => KEY_STEP,
            _ => return None,
        };
        Some(self.growth_of(moved))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub first: f64,
    pub least: f64,
    pub most: f64,
}

impl Room {
    fn bounded(&self, size: f64) -> f64 {
        size.clamp(self.least, self.most).round()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    from: f64,
    size: f64,
}

fn place_of(event: &PointerEvent, edge: Edge) -> f64 {
    let point = event.client_coordinates();
    if edge.is_column() {
        return point.x;
    }
    point.y
}

pub struct ResizeHandle {
    key: Key,
    label: String,
    edge: Edge,
    room: Room,
    size: f64,
    on_resize: EventHandler<f64>,
}

component!(ResizeHandle);

#[allow(dead_code)]
impl ResizeHandle {
    #[track_caller]
    pub fn new(edge: Edge, room: Room) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            edge,
            room,
            size: 0.0,
            on_resize: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    pub fn on_resize(mut self, on_resize: impl Fn(f64) + 'static) -> Self {
        self.on_resize = Callback::new(on_resize);
        self
    }
}

impl RenderOnce for ResizeHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            edge,
            room,
            size,
            on_resize,
            ..
        } = self;

        let drag = use_signal(window, cx, || None::<Drag>);
        let start_drag = {
            let drag = drag.clone();
            let edge = edge.clone();
            let size = size.clone();
            move |event: PointerEvent| {
                let from = place_of(&event, edge);
                drag.set(Some(Drag { from, size }));
            }
        };
        let follow = {
            let drag = drag.clone();
            let edge = edge.clone();
            let on_resize = on_resize.clone();
            let room = room.clone();
            move |event: PointerEvent| {
                let Some(start) = drag() else {
                    return;
                };
                let moved = place_of(&event, edge) - start.from;
                let next = start.size + edge.growth_of(moved);
                on_resize.call(room.bounded(next));
            }
        };
        let press_key = {
            let edge = edge.clone();
            let on_resize = on_resize.clone();
            let room = room.clone();
            let size = size.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let next = match key.as_str() {
                    "Home" => Some(room.least),
                    "End" => Some(room.most),
                    _ => edge
                        .key_move_of(&key)
                        .map(|moved| room.bounded(size + moved)),
                };
                let Some(next) = next else {
                    return;
                };
                prevent_default();
                on_resize.call(next);
            }
        };
        html::tag()
            .look(edge.handle_look())
            .role(Role::Splitter)
            .tabindex(0)
            .aria_label(label)
            .aria_orientation(edge.orientation())
            .aria_min_numeric_value(room.least)
            .aria_max_numeric_value(room.most)
            .aria_numeric_value(size)
            .captures_pointer(true)
            .on_pointer_down(start_drag)
            .on_pointer_move(follow)
            .on_pointer_up({
                let drag = drag.clone();
                move |_| drag.set(None)
            })
            .on_pointer_cancel(move |_| drag.set(None))
            .on_double_click(move |_| on_resize.call(room.first))
            .on_key_down(press_key)
            .child(div().look(edge.line_look()))
    }
}

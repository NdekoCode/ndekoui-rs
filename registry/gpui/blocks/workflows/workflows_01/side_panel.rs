use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::prelude::*;

pub const DEFAULT_WIDTH: f64 = 320.0;

const MIN_WIDTH: f64 = 264.0;

const MAX_WIDTH: f64 = 440.0;

const KEY_STEP: f64 = 16.0;

const CLOSE_AFTER_PX: f64 = 72.0;

const PRESS_SLOP_PX: f64 = 4.0;

pub const SHEET_SHARE: f64 = 0.58;

fn handle_look() -> Look {
    Look::new()
        .group("handle")
        .flex()
        .w_3()
        .flex_shrink_0()
        .cursor_col_resize()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn handle_line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .h_8()
        .w_1()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("handle", |look| look.bg(theme().foreground.opacity(0.35)))
        .group_active("handle", |look| look.bg(theme().primary))
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .left_2()
        .right_2()
        .bottom_2()
        .z(10)
        .flex()
        .h(relative(0.58))
        .flex_col()
        .rounded(theme().radius_2xl)
        .px_4()
        .pb_4()
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(20.0), black().opacity(0.08))
                .blur_radius(px(25.0))
                .spread_radius(px(-5.0)),
            BoxShadow::new(px(0.0), px(8.0), black().opacity(0.08))
                .blur_radius(px(10.0))
                .spread_radius(px(-6.0)),
        ])
        .transition(Moves::MOVE, 300, Curve::Drawer)
}

fn grip_look() -> Look {
    Look::new()
        .group("grip")
        .flex()
        .h_7()
        .w_full()
        .flex_shrink_0()
        .cursor_grab()
        .items_center()
        .justify_center()
        .active(|look| look.cursor_grabbing())
}

fn bounded(width: f64) -> f64 {
    let at_least = MIN_WIDTH.max(width);
    MAX_WIDTH.min(at_least)
}

fn width_from_key(key: &WebKey, width: f64) -> Option<f64> {
    match key {
        WebKey::ArrowLeft => Some(bounded(width + KEY_STEP)),
        WebKey::ArrowRight => Some(bounded(width - KEY_STEP)),
        WebKey::Home => Some(MAX_WIDTH),
        WebKey::End => Some(MIN_WIDTH),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct Grabbed {
    pointer_x: f64,
    width: f64,
}

pub struct ResizeHandle {
    key: Key,
    width: f64,
    on_width_change: EventHandler<f64>,
}

component!(ResizeHandle);
ndekoui_gpui::default_new!(ResizeHandle);

#[allow(dead_code)]
impl ResizeHandle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            width: 0.0,
            on_width_change: Callback::new(|_| {}),
        }
    }

    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    pub fn on_width_change(mut self, on_width_change: impl Fn(f64) + 'static) -> Self {
        self.on_width_change = Callback::new(on_width_change);
        self
    }
}

impl RenderOnce for ResizeHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            width,
            on_width_change,
            ..
        } = self;

        let grabbed = use_hook(window, cx, || CopyValue::new(None::<Grabbed>));
        let start_drag = move |event: PointerEvent| {
            grabbed.set(Some(Grabbed {
                pointer_x: event.client_coordinates().x,
                width,
            }));
        };
        let drag = {
            let on_width_change = on_width_change.clone();
            move |event: PointerEvent| {
                let Some(start) = grabbed.get() else {
                    return;
                };
                let pulled = start.pointer_x - event.client_coordinates().x;
                let next = bounded(start.width + pulled);
                on_width_change.call(next.round());
            }
        };
        let resize_with_keys = {
            let on_width_change = on_width_change.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let Some(next) = width_from_key(&key, width) else {
                    return;
                };
                prevent_default();
                on_width_change.call(next);
            }
        };
        html::tag()
            .look(handle_look())
            .role(Role::Splitter)
            .tabindex(0)
            .aria_orientation(gpui::Orientation::Vertical)
            .aria_label("Resize the canvas and the inspector")
            .aria_min_numeric_value(MIN_WIDTH)
            .aria_max_numeric_value(MAX_WIDTH)
            .aria_numeric_value(width)
            .captures_pointer(true)
            .on_pointer_down(start_drag)
            .on_pointer_move(drag)
            .on_pointer_up(move |_| grabbed.set(None))
            .on_double_click(move |_| on_width_change.call(DEFAULT_WIDTH))
            .on_key_down(resize_with_keys)
            .child(div().look(handle_line_look()))
    }
}

fn panel_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().translate_y(px(0.0));
    }
    Look::new().translate_y_calc(1.0, px(16.0))
}

fn pull_style_of(pull: Option<f64>) -> Option<Look> {
    let distance = pull?;
    let style = Look::new()
        .no_transition()
        .translate(px(0.0), px(distance as f32));
    Some(style)
}

pub fn is_own_escape(event: &KeyDownEvent) -> bool {
    html::key_of(event) == WebKey::Escape
}

pub struct BottomSheet {
    key: Key,
    id: String,
    is_open: bool,
    label: &'static str,
    on_close: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(BottomSheet);
ndekoui_gpui::default_new!(BottomSheet);

#[allow(dead_code)]
impl BottomSheet {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            is_open: false,
            label: "",
            on_close: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl ParentElement for BottomSheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BottomSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            is_open,
            label,
            on_close,
            children,
            ..
        } = self;

        let start_y = use_hook(window, cx, || CopyValue::new(None::<f64>));
        let pulled = use_hook(window, cx, || CopyValue::new(0.0_f64));
        let pull = use_signal(window, cx, || None::<f64>);
        let start_pull = {
            let pulled = pulled.clone();
            let start_y = start_y.clone();
            move |event: PointerEvent| {
                let point = event.client_coordinates();
                start_y.set(Some(point.y));
                pulled.set(0.0);
            }
        };
        let follow_pull = {
            let pull = pull.clone();
            let pulled = pulled.clone();
            let start_y = start_y.clone();
            move |event: PointerEvent| {
                let Some(origin) = start_y.cloned() else {
                    return;
                };
                let point = event.client_coordinates();
                let distance = 0.0_f64.max(point.y - origin);
                pulled.set(distance);
                pull.set(Some(distance));
            }
        };
        let end_pull = {
            let on_close = on_close.clone();
            let pull = pull.clone();
            let pulled = pulled.clone();
            move |_: PointerEvent| {
                let was_pulling = start_y.cloned().is_some();
                start_y.set(None);
                if !was_pulling {
                    return;
                }
                pull.set(None);
                if pulled.cloned() > CLOSE_AFTER_PX {
                    pulled.set(0.0);
                    on_close.call(());
                }
            }
        };
        let close_from_grip = {
            let on_close = on_close.clone();
            move |_: ClickEvent| {
                let was_pulled = pulled.cloned() > PRESS_SLOP_PX;
                pulled.set(0.0);
                if !was_pulled {
                    on_close.call(());
                }
            }
        };
        let close_on_escape = move |event: KeyDownEvent| {
            if is_own_escape(&event) {
                on_close.call(());
            }
        };
        let look = cn([sheet_look(), panel_of(is_open)]);
        let style = pull_style_of(pull());
        html::tag()
            .look(cn([look, style.unwrap_or_default()]))
            .id(id)
            .role(Role::Dialog)
            .aria_label(label)
            .inert(!is_open)
            .on_pointer_down(|_| stop_propagation())
            .on_wheel(|_| stop_propagation())
            .on_key_down(close_on_escape)
            .child(
                html::button()
                    .look(grip_look())
                    .aria_label(format!("Close {label}"))
                    .on_click(close_from_grip)
                    .on_pointer_down(start_pull)
                    .on_pointer_move(follow_pull)
                    .captures_pointer(true)
                    .on_pointer_up(end_pull)
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.2))
                                .h_1()
                                .w_9()
                                .rounded_full()
                                .group_focus_visible("grip", |look| look.bg(theme().primary)),
                        ),
                    ),
            )
            .children(children)
    }
}

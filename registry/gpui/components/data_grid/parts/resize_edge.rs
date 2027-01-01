use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};
use ndekoui_gpui::prelude::*;

pub const MIN_WIDTH: f64 = 88.0;

pub const MAX_WIDTH: f64 = 360.0;

const KEY_STEP: f64 = 16.0;

fn edge_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .right_neg_2()
        .z(10)
        .flex()
        .w_4()
        .cursor_col_resize()
        .justify_center()
        .select_none()
        .before(|look| {
            look.bg(theme().border)
                .absolute()
                .top_2()
                .bottom_2()
                .w(theme().hairline)
                .transition(Moves::COLORS, 150, Curve::Default)
        })
        .hover(|look| look.before(|look| look.bg(theme().foreground.opacity(0.3))))
        .focus_visible(|look| look.before(|look| look.bg(theme().primary).w_0p5()))
        .when_data("resizing", |look| {
            look.before(|look| look.bg(theme().primary))
        })
}

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: None,
    bottom: None,
});

fn resized_of(start: f64, offset: f64) -> f64 {
    let wanted = start + offset;
    wanted.round().clamp(MIN_WIDTH, MAX_WIDTH)
}

fn key_offset_of(key: &str) -> Option<f64> {
    match key {
        "ArrowLeft" => Some(-KEY_STEP),
        "ArrowRight" => Some(KEY_STEP),
        _ => None,
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

pub struct ResizeEdge {
    key: Key,
    width: f64,
    label: String,
    on_resize: EventHandler<f64>,
    on_fit: EventHandler<()>,
}

component!(ResizeEdge);
ndekoui_gpui::default_new!(ResizeEdge);

#[allow(dead_code)]
impl ResizeEdge {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            width: 0.0,
            label: String::new(),
            on_resize: Callback::new(|_| {}),
            on_fit: Callback::new(|_| {}),
        }
    }

    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_resize(mut self, on_resize: impl Fn(f64) + 'static) -> Self {
        self.on_resize = Callback::new(on_resize);
        self
    }

    pub fn on_fit(mut self, on_fit: impl Fn(()) + 'static) -> Self {
        self.on_fit = Callback::new(on_fit);
        self
    }
}

impl RenderOnce for ResizeEdge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            width,
            label,
            on_resize,
            on_fit,
            ..
        } = self;

        let latest = use_hook(window, cx, || CopyValue::new(width));
        latest.set(width);
        let start = use_hook(window, cx, || CopyValue::new(width));
        let on_start = use_callback(window, cx, {
            let start = start.clone();
            move |_: PanInfo| start.set(latest())
        });
        let on_drag = use_callback(window, cx, {
            let on_resize = on_resize.clone();
            move |info: PanInfo| {
                on_resize.call(resized_of(start(), info.offset.x));
            }
        });
        let drag = use_drag(
            window,
            cx,
            DragOptions {
                limits: STILL,
                elastic: DragElastic::Off,
                has_momentum: false,
                on_start: Some(on_start),
                on_drag: Some(on_drag),
                ..DragOptions::new(Some(DragDirection::X))
            },
        );
        let press_key = {
            let on_fit = on_fit.clone();
            let width = width.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key == "Enter" {
                    on_fit.call(());
                    return;
                }
                let Some(offset) = key_offset_of(&key) else {
                    return;
                };
                prevent_default();
                on_resize.call(resized_of(width, offset));
            }
        };
        html::tag()
            .look(edge_look())
            .role(Role::Splitter)
            .tabindex(0)
            .aria_label(label)
            .aria_orientation(gpui::Orientation::Vertical)
            .aria_numeric_value(width)
            .aria_min_numeric_value(MIN_WIDTH)
            .aria_max_numeric_value(MAX_WIDTH)
            .data("resizing", present_if(drag.is_dragging()).is_some())
            .on_double_click(move |_| on_fit.call(()))
            .on_key_down(press_key)
            .carried(drag)
    }
}

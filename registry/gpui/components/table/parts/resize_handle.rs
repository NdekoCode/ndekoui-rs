use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};
use ndekoui_gpui::prelude::*;

const MIN_COLUMN_SIZE: f64 = 20.0;

fn resize_handle_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .right_neg_2()
        .z(10)
        .flex()
        .h_full()
        .w_4()
        .cursor_col_resize()
        .select_none()
        .justify_center()
        .before(|look| {
            look.absolute()
                .top_0()
                .bottom_0()
                .w(theme().hairline)
                .translate_x(px(1.0))
                .bg(theme().border)
                .transition(Moves::COLORS, 150, Curve::Default)
        })
        .hover(|look| look.before(|look| look.bg(theme().foreground.opacity(0.3))))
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

fn resizing_attribute_of(is_resizing: bool) -> Option<&'static str> {
    if is_resizing {
        return Some("");
    }
    None
}

fn resized_of(start_size: f64, offset: f64) -> f64 {
    let size = start_size + offset;
    let rounded = (size * 100.0).round() / 100.0;
    rounded.max(MIN_COLUMN_SIZE)
}

pub struct ResizeHandle {
    key: Key,
    size: Signal<f64>,
    default_size: f64,
}

component!(ResizeHandle);

#[allow(dead_code)]
impl ResizeHandle {
    #[track_caller]
    pub fn new(size: Signal<f64>) -> Self {
        Self {
            key: Key::here(),
            size,
            default_size: 0.0,
        }
    }

    pub fn default_size(mut self, default_size: f64) -> Self {
        self.default_size = default_size;
        self
    }
}

impl RenderOnce for ResizeHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            size, default_size, ..
        } = self;

        let size = size;
        let start_size = use_signal(window, cx, || default_size);
        let on_start = use_callback(window, cx, {
            let size = size.clone();
            let start_size = start_size.clone();
            move |_: PanInfo| start_size.set(size())
        });
        let on_drag = use_callback(window, cx, {
            let size = size.clone();
            move |info: PanInfo| {
                let resized = resized_of(start_size(), info.offset.x);
                size.set(resized);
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
        let reset = move |_| size.set(default_size);
        html::tag()
            .look(resize_handle_look())
            .data("aria-hidden", true)
            .data(
                "resizing",
                resizing_attribute_of(drag.is_dragging()).is_some(),
            )
            .on_double_click(reset)
            .carried(drag)
    }
}

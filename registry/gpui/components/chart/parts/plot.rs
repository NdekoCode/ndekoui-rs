use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::provide;

use super::axis::{AxisLabel, CategoryAxis, GridLines, LabelAlign, ValueAxis};
use super::morph_path::PathView;
use super::path::VIEW_WIDTH;
use super::scale::Scale;
use super::use_plot_width::PlotWidth;
use super::use_reading::Reading;

pub fn plot_surface_look() -> Look {
    Look::new()
        .container()
        .relative()
        .rounded(theme().radius_md)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct PlotFrame {
    key: Key,
    label: String,
    scale: Scale,
    height: f64,
    format_tick: Callback<f64, String>,
    axis_labels: Vec<AxisLabel>,
    axis_align: LabelAlign,
    plot_width: PlotWidth,
    reading: Reading,
    by_marks: bool,
    plot_look: Option<Look>,
    value_axis_look: Option<Look>,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(PlotFrame);

#[allow(dead_code)]
impl PlotFrame {
    #[track_caller]
    pub fn new(
        scale: Scale,
        format_tick: impl Fn(f64) -> String + 'static,
        axis_labels: Vec<AxisLabel>,
        plot_width: PlotWidth,
        reading: Reading,
    ) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            scale,
            height: 0.0,
            format_tick: Callback::new(format_tick),
            axis_labels,
            axis_align: Default::default(),
            plot_width,
            reading,
            by_marks: false,
            plot_look: None,
            value_axis_look: None,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    pub fn axis_align(mut self, axis_align: LabelAlign) -> Self {
        self.axis_align = axis_align;
        self
    }

    pub fn by_marks(mut self, by_marks: bool) -> Self {
        self.by_marks = by_marks;
        self
    }

    pub fn plot_look(mut self, plot_look: Look) -> Self {
        self.plot_look = Some(plot_look);
        self
    }

    pub fn value_axis_look(mut self, value_axis_look: Look) -> Self {
        self.value_axis_look = Some(value_axis_look);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for PlotFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PlotFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            scale,
            height,
            format_tick,
            axis_labels,
            axis_align,
            plot_width,
            reading,
            by_marks,
            plot_look,
            value_axis_look,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .grid()
                .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                .gap_x_2(),
            caller_looks,
        ]);
        let axis_caller_looks = value_axis_look.unwrap_or_default();
        let axis_looks = cn([Look::new().col_start(1).row_start(1), axis_caller_looks]);
        let plot_caller_looks = plot_look.unwrap_or_default();
        let plot_looks = cn([
            plot_surface_look(),
            Look::new().col_start(2).row_start(1),
            plot_caller_looks,
        ]);
        let size = px(height as f32);
        let point = {
            let by_marks = by_marks.clone();
            let reading = reading.clone();
            move |event: PointerEvent| {
                if by_marks {
                    return;
                }
                reading.point_at(event);
            }
        };
        let click = {
            let reading = reading.clone();
            move |event: ClickEvent| {
                if by_marks {
                    return;
                }
                reading.click(event);
            }
        };
        div()
            .look(looks)
            .child(
                ValueAxis::new(scale.clone(), move |event| format_tick.call(event))
                    .look(axis_looks)
                    .height(height),
            )
            .child(
                html::tag()
                    .look(cn([plot_looks, Look::new().h(size)]))
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label(label)
                    .on_mounted({
                        let reading = reading.clone();
                        move |event| reading.mount(event)
                    })
                    .on_pointer_move(point.clone())
                    .on_pointer_down(point)
                    .on_pointer_leave({
                        let reading = reading.clone();
                        move |event| reading.leave(event)
                    })
                    .on_focus({
                        let reading = reading.clone();
                        move |_| reading.focus()
                    })
                    .on_blur({
                        let reading = reading.clone();
                        move |_| reading.blur()
                    })
                    .on_key_down(move |event| reading.press_key(event))
                    .on_click(click)
                    .child(GridLines::new(scale).height(height))
                    .children(children)
                    .child(plot_width.measured.probe()),
            )
            .child(
                div()
                    .look(Look::new().col_start(2).row_start(2).min_w_0())
                    .child(
                        CategoryAxis::new(axis_labels)
                            .look(Look::new().mt_2())
                            .align(axis_align),
                    ),
            )
    }
}

#[allow(dead_code)]
pub struct PathLayer {
    key: Key,
    height: f64,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(PathLayer);
ndekoui_gpui::default_new!(PathLayer);

#[allow(dead_code)]
impl PathLayer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            height: 0.0,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for PathLayer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Each path of the layer is a drawing of its own, over the whole layer.
impl RenderOnce for PathLayer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let view = PathView {
            left: 0.0,
            top: 0.0,
            width: VIEW_WIDTH,
            height: self.height,
        };
        let layer = Look::new().absolute().inset_0().size_full();
        let look = cn([layer, self.look.unwrap_or_default()]);
        provide(view, div().look(look).children(self.children))
    }
}

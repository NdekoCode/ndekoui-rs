use std::f64::consts::PI;

use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ProgressRingSize {
    Sm,
    #[default]
    Md,
}

fn ring_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
}

fn fill_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .transition(Moves::SIZE, 500, Curve::OutStrong)
}

const RADIUS: f64 = 15.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RADIUS;

fn size_look_of(size: ProgressRingSize) -> Look {
    match size {
        ProgressRingSize::Sm => Look::new().size_5(),
        ProgressRingSize::Md => Look::new().size_9(),
    }
}

const fn stroke_width_of(size: ProgressRingSize) -> &'static str {
    match size {
        ProgressRingSize::Sm => "5",
        ProgressRingSize::Md => "3",
    }
}

fn empty_length_of(done: usize, total: usize) -> f64 {
    if total == 0 {
        return CIRCUMFERENCE;
    }
    let done_steps = done as f64;
    let all_steps = total as f64;
    let ratio = done_steps / all_steps;
    let share = ratio.min(1.0);
    let rest = 1.0 - share;
    CIRCUMFERENCE * rest
}

fn hidden_look_of(is_empty: bool) -> Look {
    if is_empty {
        return Look::new().invisible();
    }
    Look::new()
}

pub struct ProgressRing {
    key: Key,
    done: usize,
    total: usize,
    size: ProgressRingSize,
    children: Vec<AnyElement>,
}

component!(ProgressRing);
ndekoui_gpui::default_new!(ProgressRing);

#[allow(dead_code)]
impl ProgressRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            done: 0,
            total: 0,
            size: Default::default(),
            children: Vec::new(),
        }
    }

    pub fn done(mut self, done: usize) -> Self {
        self.done = done;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn size(mut self, size: ProgressRingSize) -> Self {
        self.size = size;
        self
    }
}

impl ParentElement for ProgressRing {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            done,
            total,
            size,
            children,
            ..
        } = self;

        let stroke_width = stroke_width_of(size);
        let own_ring_look = cn([ring_look(), size_look_of(size)]);
        let dash_array = number_text(CIRCUMFERENCE);
        let empty = empty_length_of(done, total);
        let dash_offset = number_text(empty);
        let is_empty = done == 0;
        let own_fill_look = cn([fill_look(), hidden_look_of(is_empty)]);
        div()
            .look(own_ring_look)
            .child(
                paint::vector(36.0, 36.0)
                    .look(Look::new().absolute().inset_0().size_full().rotate(-90.0))
                    .data("aria-hidden", true)
                    .shape(
                        paint::circle(18.0, 18.0, 15.0)
                            .look(Look::new().stroke(theme().foreground.opacity(0.1)))
                            .attribute("fill", "none")
                            .attribute("stroke-width", stroke_width),
                    )
                    .shape(
                        paint::circle(18.0, 18.0, 15.0)
                            .look(own_fill_look)
                            .attribute("fill", "none")
                            .attribute("stroke-width", stroke_width)
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-dasharray", dash_array)
                            .attribute("stroke-dashoffset", dash_offset),
                    ),
            )
            .children(children)
    }
}

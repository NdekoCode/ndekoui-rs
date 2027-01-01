use std::f32::consts::{FRAC_PI_2, PI};

use gpui::{Bounds, Path, PathBuilder, Pixels, Point, canvas, point};
use ndekoui_gpui::look::{Curve, Moves, parent_radius};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const MS_PER_SECOND: f64 = 1000.0;

/// How far apart the points of a beam are: close enough for its bends to look round.
const STEP: f32 = 2.0;

/// The length of the pieces of an edge lit in places.
const LIT_PIECE: f32 = 6.0;

const FADE_IN_MS: u64 = 300;

const FADE_OUT_MS: u64 = 150;

struct TailLayer {
    share: f32,
    opacity: f32,
}

const TAIL_LAYERS: [TailLayer; 5] = [
    TailLayer {
        share: 1.0,
        opacity: 0.14,
    },
    TailLayer {
        share: 0.72,
        opacity: 0.2,
    },
    TailLayer {
        share: 0.46,
        opacity: 0.3,
    },
    TailLayer {
        share: 0.24,
        opacity: 0.5,
    },
    TailLayer {
        share: 0.08,
        opacity: 1.0,
    },
];

/// The edge of a rounded box, walked clockwise from the end of its top left corner.
#[derive(Clone, Copy)]
pub struct Outline {
    center: Point<Pixels>,
    across: f32,
    down: f32,
    radius: f32,
}

impl Outline {
    pub fn new(bounds: Bounds<Pixels>, radius: Pixels) -> Self {
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        let half_side = width.min(height) / 2.0;
        let radius = f32::from(radius).clamp(0.0, half_side.max(0.0));
        Self {
            center: bounds.center(),
            across: width - radius * 2.0,
            down: height - radius * 2.0,
            radius,
        }
    }

    pub fn length(&self) -> f32 {
        let corners = PI * 2.0 * self.radius;
        self.across * 2.0 + self.down * 2.0 + corners
    }

    pub fn at(&self, distance: f32) -> Point<Pixels> {
        let bend = FRAC_PI_2 * self.radius;
        let half_across = self.across / 2.0;
        let half_down = self.down / 2.0;
        // Each side with the middle of the corner that follows it.
        let sides = [
            (self.across, half_across, -half_down),
            (self.down, half_across, half_down),
            (self.across, -half_across, half_down),
            (self.down, -half_across, -half_down),
        ];
        let mut left = distance.rem_euclid(self.length());
        for (index, (side, corner_x, corner_y)) in sides.into_iter().enumerate() {
            let heading = index as f32 * FRAC_PI_2;
            let outward = heading - FRAC_PI_2;
            let is_on_side = left < side;
            let is_on_corner = left < side + bend;
            if is_on_side {
                let behind = side - left;
                let x = outward.cos() * self.radius - heading.cos() * behind;
                let y = outward.sin() * self.radius - heading.sin() * behind;
                return self.place(corner_x + x, corner_y + y);
            }
            if is_on_corner {
                let turn = outward + (left - side) / self.radius;
                let x = turn.cos() * self.radius;
                let y = turn.sin() * self.radius;
                return self.place(corner_x + x, corner_y + y);
            }
            left -= side + bend;
        }
        self.place(-half_across, -half_down - self.radius)
    }

    fn place(&self, x: f32, y: f32) -> Point<Pixels> {
        point(self.center.x + px(x), self.center.y + px(y))
    }

    /// A line along the edge, `length` long.
    pub fn line(&self, start: f32, length: f32, width: Pixels) -> Option<Path> {
        let steps = (length / STEP).ceil().max(1.0) as u32;
        let mut line = PathBuilder::stroke(width);
        line.move_to(self.at(start));
        for step in 1..=steps {
            let along = length * step as f32 / steps as f32;
            line.line_to(self.at(start + along));
        }
        line.build().ok()
    }

    /// The whole edge, each piece as strong as `strength` tells for its place.
    pub fn paint_lit(
        &self,
        width: Pixels,
        color: Hsla,
        strength: impl Fn(Point<Pixels>) -> f32,
        window: &mut Window,
    ) {
        let length = self.length();
        let pieces = (length / LIT_PIECE).ceil().max(1.0) as u32;
        let piece_length = length / pieces as f32;
        for piece in 0..pieces {
            let start = piece as f32 * piece_length;
            let middle = self.at(start + piece_length / 2.0);
            let strength = strength(middle);
            if strength <= 0.0 {
                continue;
            }
            let line = self.line(start, piece_length, width);
            if let Some(line) = line {
                window.paint_path(line, color.opacity(strength));
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Beam {
    duration: f64,
    length: f32,
    width: Pixels,
    count: u32,
    offset: f32,
    reverse: bool,
    is_active: bool,
    is_still: bool,
}

impl Beam {
    /// The share of a lap done at this moment.
    fn progress(&self) -> f32 {
        if self.is_still {
            return 0.0;
        }
        let laps = now_ms() / (self.duration * MS_PER_SECOND);
        let done = laps.rem_euclid(1.0) as f32;
        if self.reverse {
            return -done;
        }
        done
    }

    /// Where a layer starts behind the head of the beam, and where it ends.
    fn span(&self, layer_length: f32, beam_length: f32) -> (f32, f32) {
        if self.reverse {
            return (0.0, layer_length);
        }
        (beam_length - layer_length, beam_length)
    }
}

fn paint_beams(beam: Beam, outline: &Outline, window: &mut Window) {
    let perimeter = outline.length();
    let count = beam.count.max(1);
    let period = perimeter / count as f32;
    let beam_length = (beam.length * perimeter).min(period);
    let start = (beam.offset + beam.progress()) * perimeter;
    let color = window.text_style().color;
    for index in 0..count {
        let beam_start = start + index as f32 * period;
        for layer in &TAIL_LAYERS {
            let (from, to) = beam.span(beam_length * layer.share, beam_length);
            let line = outline.line(beam_start + from, to - from, beam.width);
            if let Some(line) = line {
                window.paint_path(line, color.opacity(layer.opacity));
            }
        }
    }
}

fn beam_look(is_active: bool) -> Look {
    let look = Look::new().absolute().inset_0().text_color(theme().primary);
    if is_active {
        return look
            .opacity(1.0)
            .transition(Moves::OPACITY, FADE_IN_MS, Curve::OutStrong);
    }
    look.opacity(0.0)
        .transition(Moves::OPACITY, FADE_OUT_MS, Curve::OutStrong)
}

pub struct BorderBeam {
    key: Key,
    duration: f64,
    length: f64,
    width: f64,
    count: u32,
    offset: f64,
    reverse: bool,
    active: bool,
    radius: Option<f64>,
    look: Look,
}

component!(BorderBeam);
ndekoui_gpui::default_new!(BorderBeam);

impl BorderBeam {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            duration: 6.0,
            length: 0.3,
            width: 1.5,
            count: 1,
            offset: 0.0,
            reverse: false,
            active: true,
            radius: None,
            look: Look::new(),
        }
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn length(mut self, length: f64) -> Self {
        self.length = length;
        self
    }

    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }

    pub fn offset(mut self, offset: f64) -> Self {
        self.offset = offset;
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn radius(mut self, radius: f64) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for BorderBeam {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own_radius = self.radius.map(|radius| px(radius as f32));
        let radius = own_radius.unwrap_or_else(parent_radius);
        let beam = Beam {
            duration: self.duration,
            length: self.length as f32,
            width: px(self.width as f32),
            count: self.count,
            offset: self.offset as f32,
            reverse: self.reverse,
            is_active: self.active,
            is_still: use_prefers_reduced_motion(cx),
        };
        let light = canvas(
            |_, _, _| {},
            move |bounds, (), window, _cx| {
                let is_seen = window.content_mask().bounds.intersects(&bounds);
                if !is_seen {
                    return;
                }
                paint_beams(beam, &Outline::new(bounds, radius), window);
                let is_running = beam.is_active && !beam.is_still;
                if is_running {
                    window.request_animation_frame();
                }
            },
        );
        div()
            .look(cn([beam_look(self.active), self.look]))
            .child(light.size_full())
    }
}

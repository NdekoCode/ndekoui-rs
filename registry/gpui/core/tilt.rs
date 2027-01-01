use gpui::{Bounds, Hitbox, MouseMoveEvent, Pixels, Point, point};
use ndekoui_gpui::motion::{Carry, Mover, SpringOptions, SpringValue, use_spring_follow};
use ndekoui_gpui::prelude::*;

const HALF: f64 = 0.5;

const DEPTH: f64 = 1000.0;

fn along(position: f64, from: f64, to: f64) -> f64 {
    let clamped = position.clamp(-HALF, HALF);
    let progress = clamped + HALF;
    from + (to - from) * progress
}

fn signed_factor_of(rotation_factor: f64, is_revese: bool) -> f64 {
    if is_revese {
        return -rotation_factor;
    }
    rotation_factor
}

/// An element that leans in space, seen from `depth` pixels away. GPUI draws every box upright:
/// the box gets the size that the lean gives it, and the edges stand where their middles would.
#[derive(Clone, Copy)]
pub(crate) struct Lean {
    pub rotate_x: f64,
    pub rotate_y: f64,
    pub depth: f64,
}

impl Lean {
    pub(crate) fn look(self) -> Look {
        let across = self.rotate_y.to_radians().cos();
        let down = self.rotate_x.to_radians().cos();
        Look::new().scale_x(across as f32).scale_y(down as f32)
    }

    pub(crate) fn shift(self, bounds: Bounds<Pixels>) -> Point<Pixels> {
        let half_width = f64::from(bounds.size.width) / 2.0;
        let half_height = f64::from(bounds.size.height) / 2.0;
        let across = half_width * half_width * self.rotate_y.to_radians().sin() / self.depth;
        let down = half_height * half_height * self.rotate_x.to_radians().sin() / self.depth;
        point(px(-across as f32), px(down as f32))
    }
}

struct Follow {
    x: SpringValue,
    y: SpringValue,
    lean: Lean,
    place: CopyValue<Bounds<Pixels>>,
    was_over: CopyValue<bool>,
    is_still: bool,
}

impl Mover for Follow {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        self.place.set(bounds);
        self.lean.shift(bounds)
    }

    fn listens(&self) -> bool {
        true
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window, _: &mut App) {
        let x = self.x;
        let y = self.y;
        let was_over = self.was_over;
        let is_still = self.is_still;
        let place = self.place.get();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
            if !phase.capture() {
                return;
            }
            let is_over = hitbox.is_hovered(window);
            let has_left = was_over.get() && !is_over;
            was_over.set(is_over);
            if has_left {
                x.aim(0.0);
                y.aim(0.0);
            }
            if is_still || !is_over {
                return;
            }
            let from_center = event.position - place.center();
            x.aim(f64::from(from_center.x / place.size.width));
            y.aim(f64::from(from_center.y / place.size.height));
        });
    }
}

pub struct Tilt {
    key: Key,
    children: Vec<AnyElement>,
    look: Look,
    style: Look,
    rotation_factor: f64,
    is_revese: bool,
    spring_options: SpringOptions,
}

component!(Tilt);
ndekoui_gpui::default_new!(Tilt);

impl Tilt {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
            look: Look::new(),
            style: Look::new(),
            rotation_factor: 15.0,
            is_revese: false,
            spring_options: SpringOptions::NONE,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn style(mut self, style: Look) -> Self {
        self.style = style;
        self
    }

    pub fn rotation_factor(mut self, rotation_factor: f64) -> Self {
        self.rotation_factor = rotation_factor;
        self
    }

    pub fn is_revese(mut self, is_revese: bool) -> Self {
        self.is_revese = is_revese;
        self
    }

    pub fn spring_options(mut self, spring_options: SpringOptions) -> Self {
        self.spring_options = spring_options;
        self
    }
}

impl ParentElement for Tilt {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Tilt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let x = use_spring_follow(window, cx, 0.0, self.spring_options);
        let y = use_spring_follow(window, cx, 0.0, self.spring_options);
        let place = use_hook(window, cx, || CopyValue::new(Bounds::default()));
        let was_over = use_hook(window, cx, || CopyValue::new(false));
        let factor = signed_factor_of(self.rotation_factor, self.is_revese);
        let lean = Lean {
            rotate_x: along(y.get(), -factor, factor),
            rotate_y: along(x.get(), factor, -factor),
            depth: DEPTH,
        };
        let follow = Follow {
            x,
            y,
            lean,
            place,
            was_over,
            is_still: use_prefers_reduced_motion(cx),
        };
        div()
            .look(cn([self.look, self.style, lean.look()]))
            .children(self.children)
            .carried(follow)
    }
}

use gpui::{Point, Size, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Glide, Pace, Pen, Scene};

use super::data::{GLANCES, Gaze};

/// The side of the drawing the eyes are placed in.
pub const VIEW_SIDE: f64 = 96.0;

const EYE_XS: [f64; 2] = [38.0, 52.0];

const EYE_TOP: f64 = 42.0;

const EYE_WIDTH: f64 = 6.0;

const EYE_HEIGHT: f64 = 12.0;

const MAX_SHIFT: f64 = 2.0;

const FULL_LOOK_PX: f64 = 220.0;

const LOOK_MS: f64 = 150.0;

const GLANCE_EVERY_MS: f64 = 1900.0;

const BLINK_GAPS_MS: [f64; 4] = [3200.0, 2400.0, 4200.0, 2900.0];

const BLINK_MS: f64 = 160.0;

const CLOSED: f64 = 0.1;

const CENTRE: Gaze = Gaze { x: 0.0, y: 0.0 };

fn gaze_toward(dx: f64, dy: f64) -> Gaze {
    let distance = dx.hypot(dy);
    if distance == 0.0 {
        return CENTRE;
    }
    let strength = (distance / FULL_LOOK_PX).min(1.0);
    Gaze {
        x: dx / distance * strength,
        y: dy / distance * strength,
    }
}

/// Two eyes that follow the pointer, look about when nothing moves, and blink now and then.
pub struct EyesScene {
    side: f64,
    is_still: bool,
    now: f64,
    shift_x: Glide,
    shift_y: Glide,
    wanted: Option<Gaze>,
    is_following: bool,
    glance_index: usize,
    next_glance_at: Option<f64>,
    blink_index: usize,
    next_blink_at: Option<f64>,
    blinked_at: Option<f64>,
}

impl EyesScene {
    pub fn new() -> Self {
        Self {
            side: VIEW_SIDE,
            is_still: false,
            now: 0.0,
            shift_x: Glide::resting_at(0.0),
            shift_y: Glide::resting_at(0.0),
            wanted: None,
            is_following: false,
            glance_index: 0,
            next_glance_at: None,
            blink_index: 0,
            next_blink_at: None,
            blinked_at: None,
        }
    }

    fn look(&mut self, gaze: Gaze) {
        let now = self.now;
        let curve = Curve::Out;
        self.shift_x.aim(gaze.x * MAX_SHIFT, LOOK_MS, curve, now);
        self.shift_y.aim(gaze.y * MAX_SHIFT, LOOK_MS, curve, now);
    }

    /// Looks somewhere else when it is time, and says when the next time is.
    fn glance(&mut self) -> f64 {
        let due_at = self.next_glance_at.unwrap_or(self.now + GLANCE_EVERY_MS);
        if self.now < due_at {
            self.next_glance_at = Some(due_at);
            return due_at;
        }
        if !self.is_following {
            let position = self.glance_index % GLANCES.len();
            self.look(GLANCES[position]);
            self.glance_index += 1;
        }
        let next = self.now + GLANCE_EVERY_MS;
        self.next_glance_at = Some(next);
        next
    }

    fn next_gap(&mut self) -> f64 {
        let position = self.blink_index % BLINK_GAPS_MS.len();
        self.blink_index += 1;
        BLINK_GAPS_MS[position]
    }

    fn blink(&mut self) -> f64 {
        if let Some(due_at) = self.next_blink_at {
            if self.now < due_at {
                return due_at;
            }
            self.blinked_at = Some(self.now);
        }
        let next = self.now + self.next_gap();
        self.next_blink_at = Some(next);
        next
    }

    fn is_blinking(&self) -> bool {
        let is_within = |blinked_at| self.now - blinked_at < BLINK_MS;
        self.blinked_at.is_some_and(is_within)
    }

    fn openness(&self) -> f64 {
        if !self.is_blinking() {
            return 1.0;
        }
        let blinked_at = self.blinked_at.unwrap_or(self.now);
        let progress = (self.now - blinked_at) / BLINK_MS;
        let from_middle = (2.0 * progress - 1.0).abs();
        CLOSED + (1.0 - CLOSED) * from_middle
    }
}

impl Scene for EyesScene {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.side = room.width;
        self.is_still = is_still;
        if is_still {
            self.shift_x = Glide::resting_at(0.0);
            self.shift_y = Glide::resting_at(0.0);
            self.blinked_at = None;
        }
    }

    fn step(&mut self, _: f64, now: f64) -> Pace {
        self.now = now;
        if self.is_still {
            return Pace::Rest;
        }
        if let Some(gaze) = self.wanted.take() {
            self.look(gaze);
        }
        let next_glance = self.glance();
        let next_blink = self.blink();
        let is_looking = self.shift_x.is_moving(now) || self.shift_y.is_moving(now);
        let is_moving = is_looking || self.is_blinking();
        if is_moving {
            return Pace::Smooth;
        }
        Pace::In(next_glance.min(next_blink) - now)
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let scale = self.side / VIEW_SIDE;
        let shift_x = self.shift_x.at(self.now);
        let shift_y = self.shift_y.at(self.now);
        let height = EYE_HEIGHT * self.openness();
        let top = EYE_TOP + (EYE_HEIGHT - height) / 2.0 + shift_y;
        let radius = (EYE_WIDTH / 2.0).min(height / 2.0);
        let eye = size(EYE_WIDTH * scale, height * scale);
        for x in EYE_XS {
            let corner = point((x + shift_x) * scale, top * scale);
            pen.rect(corner, eye, radius * scale, theme().foreground);
        }
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        let middle = self.side / 2.0;
        self.is_following = true;
        self.wanted = Some(gaze_toward(at.x - middle, at.y - middle));
    }

    fn pointer_left(&mut self) {
        self.is_following = false;
        self.wanted = Some(CENTRE);
    }
}

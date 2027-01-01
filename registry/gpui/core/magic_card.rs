use gpui::{Bounds, MouseExitEvent, MouseMoveEvent, Pixels, Point, canvas};
use ndekoui_gpui::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_gpui::prelude::*;

use crate::components::core::border_beam::Outline;
use crate::components::core::hover_cards::surface_look;
use crate::components::core::spotlight_cards::disc_of_light;

#[allow(dead_code, reason = "an app uses only some of the tints")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MagicCardTint {
    #[default]
    Primary,
    Neutral,
}

impl MagicCardTint {
    fn rim(self) -> Hsla {
        match self {
            Self::Primary => theme().primary.opacity(0.75),
            Self::Neutral => theme().foreground.opacity(0.4),
        }
    }

    fn wash(self) -> Hsla {
        match self {
            Self::Primary => theme().primary.opacity(0.06),
            Self::Neutral => theme().foreground.opacity(0.03),
        }
    }
}

const ANGLE_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(320.0),
    damping: Some(40.0),
    ..SpringOptions::NONE
};

const STRENGTH_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(260.0),
    damping: Some(36.0),
    ..SpringOptions::NONE
};

const FULL_TURN: f64 = 360.0;

const WASH_RADIUS: f32 = 280.0;

const RIM_WIDTH: f32 = 1.0;

fn distance_outside(card: Bounds<Pixels>, pointer: Point<Pixels>) -> f64 {
    let before_left = card.left() - pointer.x;
    let past_right = pointer.x - card.right();
    let above_top = card.top() - pointer.y;
    let below_bottom = pointer.y - card.bottom();
    let horizontal = before_left.max(past_right).max(px(0.0));
    let vertical = above_top.max(below_bottom).max(px(0.0));
    f64::from(horizontal).hypot(f64::from(vertical))
}

/// The CSS angle, in degrees, of a point seen from the middle of the card.
fn angle_of(card: Bounds<Pixels>, place: Point<Pixels>) -> f64 {
    let away = place - card.center();
    let radians = f64::from(away.y).atan2(f64::from(away.x));
    radians.to_degrees() + 90.0
}

fn continuous_angle_of(target: f64, previous: f64) -> f64 {
    let difference = target - previous;
    let turns = (difference / FULL_TURN).round();
    let wrapped = difference - turns * FULL_TURN;
    previous + wrapped
}

#[derive(Clone, Copy)]
struct Light {
    angle: SpringValue,
    strength: SpringValue,
    raw_angle: CopyValue<f64>,
    raw_strength: CopyValue<f64>,
    place: Signal<Point<Pixels>>,
    is_inside: Signal<bool>,
    proximity: f64,
    spread: f64,
    is_still: bool,
}

impl Light {
    fn set_strength(self, next: f64) {
        let is_same = self.raw_strength.get() == next;
        if is_same {
            return;
        }
        self.raw_strength.set(next);
        if self.is_still {
            self.strength.jump(next);
            return;
        }
        self.strength.aim(next);
    }

    fn set_inside(self, next: bool) {
        let was_inside = *self.is_inside.peek();
        if next != was_inside {
            self.is_inside.set(next);
        }
    }

    fn fade(self) {
        self.set_strength(0.0);
        self.set_inside(false);
    }

    fn follow(self, card: Bounds<Pixels>, pointer: Point<Pixels>) {
        let distance = distance_outside(card, pointer);
        let is_far = distance >= self.proximity;
        if is_far {
            self.fade();
            return;
        }
        let start_angle = angle_of(card, pointer) - self.spread;
        let next_angle = continuous_angle_of(start_angle, self.raw_angle.get());
        let was_dark = self.raw_strength.get() == 0.0;
        self.raw_angle.set(next_angle);
        if was_dark || self.is_still {
            self.angle.jump(next_angle);
        } else {
            self.angle.aim(next_angle);
        }
        self.set_strength(1.0 - distance / self.proximity);
        self.place.set(pointer - card.origin);
        self.set_inside(distance == 0.0);
    }

    /// Listens to the whole window: the edge lights up before the pointer is on the card.
    fn listener(self) -> impl IntoElement {
        let watcher = canvas(
            |_, _, _| {},
            move |card, (), window, _| {
                let is_seen = window.content_mask().bounds.intersects(&card);
                if !is_seen {
                    return;
                }
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
                    if phase.capture() {
                        self.follow(card, event.position);
                    }
                });
                window.on_mouse_event(move |_: &MouseExitEvent, phase, _, _| {
                    if phase.capture() {
                        self.fade();
                    }
                });
            },
        );
        watcher.absolute().inset_0()
    }
}

/// Two slopes of light around the edge: it grows for `spread` degrees, then fades as much.
fn rim(from: f64, spread: f64, color: Hsla) -> impl IntoElement {
    let radius = theme().radius_xl + theme().hairline;
    let light = canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let width = px(RIM_WIDTH);
            let inset = width / 2.0;
            let outline = Outline::new(bounds.inset(inset), radius - inset);
            let strength = |place: Point<Pixels>| {
                let turned = (angle_of(bounds, place) - from).rem_euclid(FULL_TURN);
                let from_peak = (turned - spread).abs();
                (1.0 - from_peak / spread) as f32
            };
            outline.paint_lit(width, color, strength, window);
        },
    );
    light.size_full()
}

pub struct MagicCard {
    key: Key,
    tint: MagicCardTint,
    proximity: f64,
    spread: f64,
    look: Look,
    children: Vec<AnyElement>,
}

component!(MagicCard);
ndekoui_gpui::default_new!(MagicCard);

impl MagicCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tint: MagicCardTint::default(),
            proximity: 120.0,
            spread: 70.0,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn tint(mut self, tint: MagicCardTint) -> Self {
        self.tint = tint;
        self
    }

    pub fn proximity(mut self, proximity: f64) -> Self {
        self.proximity = proximity;
        self
    }

    pub fn spread(mut self, spread: f64) -> Self {
        self.spread = spread;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for MagicCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn wash_look(is_inside: bool) -> Look {
    let look = Look::new().absolute().inset_0().overflow_hidden();
    if is_inside {
        return look
            .opacity(1.0)
            .transition(Moves::OPACITY, 300, Curve::OutStrong);
    }
    look.opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::OutStrong)
}

impl RenderOnce for MagicCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let light = Light {
            angle: use_spring_follow(window, cx, 0.0, ANGLE_SPRING),
            strength: use_spring_follow(window, cx, 0.0, STRENGTH_SPRING),
            raw_angle: use_hook(window, cx, || CopyValue::new(0.0)),
            raw_strength: use_hook(window, cx, || CopyValue::new(0.0)),
            place: use_signal(window, cx, Point::default),
            is_inside: use_signal(window, cx, || false),
            proximity: self.proximity,
            spread: self.spread,
            is_still: use_prefers_reduced_motion(cx),
        };
        let disc = disc_of_light(light.place.get(), WASH_RADIUS, self.tint.wash());
        let wash = div()
            .look(wash_look(light.is_inside.get()))
            .child(div().look(disc));
        let strength = light.strength.get().clamp(0.0, 1.0) as f32;
        let is_lit = strength > 0.0;
        let edge = Look::new()
            .absolute()
            .inset(-theme().hairline)
            .opacity(strength);
        let rim_color = self.tint.rim();
        div()
            .look(cn([surface_look(), self.look]))
            .child(light.listener())
            .child(wash)
            .when(is_lit, |card| {
                let rim = rim(light.angle.get(), light.spread, rim_color);
                card.child(div().look(edge).child(rim))
            })
            .child(div().relative().children(self.children))
    }
}

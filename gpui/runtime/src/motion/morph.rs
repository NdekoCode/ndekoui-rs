use std::collections::HashMap;

use gpui::{App, Bounds, Pixels, Point, Size, Styled, Window};
use gpui_base::motion::Interpolate;
use ndekoui_core::motion::{MorphShadow, Transition};

use super::carry::Mover;
use super::course::{Course, mixed};
use super::pose::pixels;
use super::stretch::{centred, stretched};
use crate::look::Look;
use crate::state::{CopyValue, try_use_context, use_hook};
use crate::time::now_ms;

const FADE_IN_END: f64 = 0.5;
const FADE_OUT_START: f64 = 0.5;
const FADE_OUT_LENGTH: f64 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphSwap {
    Crossfade,
    Cut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MorphSide {
    Source,
    Layer,
}

impl MorphSide {
    fn other(self) -> Self {
        match self {
            Self::Source => Self::Layer,
            Self::Layer => Self::Source,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MorphOptions {
    pub name: Option<String>,
    pub side: MorphSide,
    pub keeps_size: bool,
    /// Drawn by the look of the element: a real size is laid out, so its shadow is never stretched.
    pub shadow: Option<MorphShadow>,
    /// The corners of the element, to go from those of one side to those of the other.
    pub radius: Option<f64>,
}

impl MorphOptions {
    pub fn source(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            side: MorphSide::Source,
            keeps_size: false,
            shadow: None,
            radius: None,
        }
    }

    pub fn layer(name: impl Into<String>) -> Self {
        Self {
            side: MorphSide::Layer,
            ..Self::source(name)
        }
    }
}

type Place = (String, MorphSide);

#[derive(Clone, Copy)]
struct Member {
    natural: Bounds<Pixels>,
    drawn: Bounds<Pixels>,
    radius: Option<f64>,
    seen_at: f64,
}

struct Morphing {
    is_open: bool,
    course: Course,
    started_at: Option<f64>,
    members: HashMap<Place, Member>,
    starts: HashMap<String, Bounds<Pixels>>,
    drawn_at: f64,
}

impl Morphing {
    fn follow(&mut self, is_open: bool, transition: &Transition, should_reduce_motion: bool) {
        let now = now_ms();
        self.forget_unseen();
        self.drawn_at = now;
        let has_toggled = self.is_open != is_open;
        if has_toggled {
            self.start(is_open, now);
            let mut played = *transition;
            if should_reduce_motion {
                played = Transition::Instant;
            }
            self.course = Course::new(&played);
        }
        let is_over = self
            .started_at
            .is_some_and(|started_at| self.course.is_over(now - started_at));
        if is_over {
            self.started_at = None;
        }
    }

    /// Everything starts from the side seen until now, where it is drawn at that moment.
    fn start(&mut self, is_open: bool, now: f64) {
        let last_lead = lead_of(self.is_open);
        self.is_open = is_open;
        self.started_at = Some(now);
        self.starts.clear();
        for ((name, side), member) in &self.members {
            if *side == last_lead {
                self.starts.insert(name.clone(), member.drawn);
            }
        }
    }

    /// Drops the elements that the last draw did not have.
    fn forget_unseen(&mut self) {
        let last_draw = self.drawn_at;
        self.members.retain(|_, member| member.seen_at >= last_draw);
    }

    fn share(&self) -> f64 {
        let Some(started_at) = self.started_at else {
            return 1.0;
        };
        self.course.share(now_ms() - started_at)
    }

    /// Where the element is drawn on its way, once both ends are known.
    fn box_of(
        &self,
        name: &str,
        natural: Bounds<Pixels>,
        options: &MorphOptions,
    ) -> Bounds<Pixels> {
        if self.started_at.is_none() {
            return natural;
        }
        let Some(mut from) = self.starts.get(name).copied() else {
            return natural;
        };
        let lead = (name.to_string(), lead_of(self.is_open));
        let leads = options.side == lead.1;
        let mut to = natural;
        if !leads && let Some(member) = self.members.get(&lead) {
            to = member.natural;
        }
        if options.keeps_size {
            from.size = natural.size;
            to.size = natural.size;
        }
        from.interpolate(&to, self.share() as f32)
    }
}

fn lead_of(is_open: bool) -> MorphSide {
    if is_open {
        return MorphSide::Layer;
    }
    MorphSide::Source
}

/// Handed to the elements below with `provide(group, child)`.
#[derive(Clone, Copy, PartialEq)]
pub struct MorphGroup {
    morphing: CopyValue<Morphing>,
    swap: MorphSwap,
}

#[track_caller]
pub fn use_morph_group(
    window: &mut Window,
    cx: &mut App,
    is_open: bool,
    transition: Transition,
    swap: MorphSwap,
) -> MorphGroup {
    let morphing = use_hook(window, cx, || {
        CopyValue::new(Morphing {
            is_open,
            course: Course::new(&transition),
            started_at: None,
            members: HashMap::new(),
            starts: HashMap::new(),
            drawn_at: 0.0,
        })
    });
    let should_reduce_motion = cx.reduce_motion();
    let is_moving = morphing.with_mut(|morphing| {
        morphing.follow(is_open, &transition, should_reduce_motion);
        morphing.started_at.is_some()
    });
    if is_moving {
        window.request_animation_frame();
    }
    MorphGroup { morphing, swap }
}

/// One side of a morph. `look()` goes on the element, and `.carried(morph)` closes its chain.
#[derive(Clone, PartialEq)]
pub struct Morph {
    group: Option<MorphGroup>,
    options: MorphOptions,
}

impl Morph {
    pub fn look(&self) -> Look {
        let (Some(group), Some(name)) = (self.group, &self.options.name) else {
            return Look::new();
        };
        let morphing = group.morphing.peek();
        let own = (name.clone(), self.options.side);
        let other = (name.clone(), self.options.side.other());
        let leads = self.options.side == lead_of(morphing.is_open);
        let has_other = morphing.members.contains_key(&other) || morphing.starts.contains_key(name);
        let is_moving = morphing.started_at.is_some();
        let share = morphing.share();
        let mut look = Look::new();
        let gives_way = has_other && !leads;
        let fades_in = is_moving && has_other && leads;
        let is_cut = group.swap == MorphSwap::Cut;
        if gives_way {
            look = look.opacity(left_opacity(share, is_moving && !is_cut));
        } else if fades_in && !is_cut {
            look = look.opacity(faded_in(share));
        }
        let Some(member) = morphing.members.get(&own) else {
            return look;
        };
        if !is_moving {
            return look;
        }
        let drawn = morphing.box_of(name, member.natural, &self.options);
        let is_resized = drawn.size != member.natural.size;
        if is_resized {
            look = crate::look::cn([look, stretched(member.natural.size, drawn.size)]);
        }
        let other_radius = morphing.members.get(&other).and_then(|other| other.radius);
        if let (Some(own_radius), Some(other_radius)) = (self.options.radius, other_radius) {
            let (from, to) = match leads {
                true => (other_radius, own_radius),
                false => (own_radius, other_radius),
            };
            look = look.rounded(pixels(mixed(from, to, share).max(0.0)));
        }
        look
    }
}

fn faded_in(share: f64) -> f32 {
    let part = share / FADE_IN_END;
    let rest = part.clamp(0.0, 1.0) - 1.0;
    let circle = 1.0 - rest * rest;
    circle.sqrt() as f32
}

fn left_opacity(share: f64, fades: bool) -> f32 {
    if !fades {
        return 0.0;
    }
    let gone = (share - FADE_OUT_START) / FADE_OUT_LENGTH;
    let left = 1.0 - gone.clamp(0.0, 1.0);
    left as f32
}

impl Mover for Morph {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        let (Some(group), Some(name)) = (self.group, &self.options.name) else {
            return Point::default();
        };
        let mut morphing = group.morphing.write();
        let place = (name.clone(), self.options.side);
        let known = morphing.members.get(&place).copied();
        let is_moving = morphing.started_at.is_some();
        let stretched_from: Option<Size<Pixels>> = known
            .filter(|_| is_moving)
            .map(|member| member.natural.size);
        let natural = Bounds::new(bounds.origin, stretched_from.unwrap_or(bounds.size));
        let drawn = morphing.box_of(name, natural, &self.options);
        let member = Member {
            natural,
            drawn,
            radius: self.options.radius,
            seen_at: morphing.drawn_at,
        };
        morphing.members.insert(place, member);
        if !is_moving {
            return Point::default();
        }
        centred(drawn, bounds)
    }
}

#[track_caller]
pub fn use_morph(window: &mut Window, cx: &mut App, options: MorphOptions) -> Morph {
    let group = try_use_context::<MorphGroup>(window, cx);
    Morph { group, options }
}

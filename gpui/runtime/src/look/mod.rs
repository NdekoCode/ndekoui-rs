//! What a class string is on the web: a `Look`, merged field by field, with its states.

mod affine;
mod animation;
mod boxed;
mod curve;
mod draw;
pub(crate) mod env;
mod glide;
mod grid;
mod layout;
mod moves;
mod painted;
mod placed;
mod setters;
mod slot;
mod states;
mod utilities;
mod vars;
mod when;

use std::rc::Rc;

use gpui::prelude::FluentBuilder;
use gpui::{
    DefiniteLength, Hsla, ObjectFit, Overflow, Pixels, Refineable, SharedString, StyleRefinement, Styled,
};

use crate::paint::{Layer, Edge};
use glide::Pace;
use vars::VarList;
use when::When;

pub use animation::{Animation, Keyframes, Pose};
pub use boxed::{Boxed, Looked};
pub use curve::{
    Curve, ease_drawer, ease_in_out_strong, ease_out_quint, ease_out_strong, ease_standard,
};
pub use env::{parent_box, parent_radius};
pub use grid::Track;
pub use moves::Moves;
pub(crate) use painted::{Painted, use_painted};
pub use slot::{icon_default, icon_look};
pub use utilities::hairline;
pub use vars::{Var, Vars, vh, vw};

pub(crate) const DISABLED: &str = "disabled";
pub(crate) const STARTING: &str = "starting-style";
pub(crate) const ENDING: &str = "ending-style";
const DEFAULT_MS: u64 = 150;

/// The settings GPUI has no field for. A set one replaces the same one of an earlier look.
macro_rules! extra {
    ($($name:ident: $kind:ty,)*) => {
        #[derive(Clone, Default)]
        pub(crate) struct Extra {
            $(pub $name: Option<$kind>,)*
        }

        impl Extra {
            fn merge(&mut self, other: Self) {
                $(if other.$name.is_some() {
                    self.$name = other.$name;
                })*
            }
        }
    };
}

extra! {
    ring_width: Pixels,
    ring_color: Hsla,
    ring_inset: bool,
    ring_offset_width: Pixels,
    ring_offset_color: Hsla,
    inset_ring_width: Pixels,
    inset_ring_color: Hsla,
    outline_width: Pixels,
    outline_color: Hsla,
    outline_offset: Pixels,
    x: DefiniteLength,
    y: DefiniteLength,
    x_offset: Pixels,
    y_offset: Pixels,
    clip: [f32; 4],
    scale_x: f32,
    scale_y: f32,
    rotate: f32,
    origin: (f32, f32),
    blur: f32,
    backdrop_blur: f32,
    layers: Vec<Layer>,
    fades: Vec<(Edge, DefiniteLength, DefiniteLength)>,
    grain: bool,
    has_gradient_text: bool,
    tracking: f32,
    moves: Moves,
    ms: u64,
    delay: u64,
    curve: Curve,
    animation: Animation,
    animation_ms: u64,
    animation_delay: u64,
    is_paused: bool,
    container: SharedString,
    group: SharedString,
    peer: SharedString,
    content: SharedString,
    columns: Vec<Track>,
    lines: Vec<Track>,
    fill_min: gpui::AbsoluteLength,
    calc_width: (f32, Pixels),
    calc_height: (f32, Pixels),
    calc_min_width: (f32, Pixels),
    calc_min_height: (f32, Pixels),
    calc_max_width: (f32, Pixels),
    calc_max_height: (f32, Pixels),
    order: i32,
    z: i32,
    is_fixed: bool,
    is_sticky: bool,
    fixed_to: [Option<Pixels>; 4],
    stuck_top: Pixels,
    stuck_bottom: Pixels,
    object_fit: Rc<dyn Fn() -> ObjectFit>,
    fill: Option<Hsla>,
    stroke: Option<Hsla>,
    stroke_width: f32,
    stroke_dash: Vec<f32>,
    stroke_offset: f32,
    inherits_radius: bool,
    inherits_top_radius: bool,
    ignores_pointer: bool,
}

/// The looks of what belongs to the element without being it.
#[derive(Clone, Default)]
pub(crate) struct Parts {
    pub before: Option<Look>,
    pub after: Option<Look>,
    pub children: Option<Look>,
    pub svg: Option<Look>,
    pub svg_default: Option<Look>,
    pub placeholder: Option<Look>,
    pub selection: Option<Look>,
    pub starting: Option<Look>,
    pub descendants: Vec<(SharedString, Look)>,
}

type Late = Rc<dyn Fn(Look, &Vars) -> Look>;

#[derive(Clone)]
pub(crate) enum Body {
    Look(Look),
    Late(Late),
}

#[derive(Clone)]
pub(crate) struct Rule {
    pub when: When,
    pub body: Body,
}

#[derive(Clone, Default)]
pub struct Look {
    pub(crate) style: Box<StyleRefinement>,
    pub(crate) extra: Box<Extra>,
    pub(crate) parts: Option<Box<Parts>>,
    pub(crate) rules: Vec<Rule>,
    pub(crate) vars: VarList,
    /// The element keeps something from one draw to the next.
    pub(crate) is_live: bool,
    pub(crate) reads_descendants: bool,
}

impl Styled for Look {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl FluentBuilder for Look {}

fn join(first: &mut Option<Look>, second: Option<Look>) {
    let Some(second) = second else {
        return;
    };
    match first {
        Some(first) => first.merge(second),
        None => *first = Some(second),
    }
}

impl Parts {
    fn merge(&mut self, other: Self) {
        join(&mut self.before, other.before);
        join(&mut self.after, other.after);
        join(&mut self.children, other.children);
        join(&mut self.svg, other.svg);
        join(&mut self.svg_default, other.svg_default);
        join(&mut self.placeholder, other.placeholder);
        join(&mut self.selection, other.selection);
        join(&mut self.starting, other.starting);
        self.descendants.extend(other.descendants);
    }
}

impl Look {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `other` on top: what it sets wins, state by state.
    pub fn merge(&mut self, other: Self) {
        let has_late_rule = self
            .rules
            .iter()
            .any(|rule| matches!(rule.body, Body::Late(_)));
        self.is_live |= other.is_live;
        self.reads_descendants |= other.reads_descendants;
        if let Some(parts) = other.parts {
            self.parts_mut().merge(*parts);
        }
        self.vars.extend(other.vars);
        if has_late_rule {
            // A size computed at layout must not come back over the one written after it.
            let over = Self {
                style: other.style,
                extra: other.extra,
                ..Self::default()
            };
            self.push_rule(When::Always, Body::Look(over));
        } else {
            self.style.refine(&other.style);
            self.extra.merge(*other.extra);
        }
        for rule in other.rules {
            self.push_rule(rule.when, rule.body);
        }
    }

    pub fn merged(mut self, other: Self) -> Self {
        self.merge(other);
        self
    }

    /// The placeholder's look, for the fields that draw one.
    pub fn placeholder_look(&self) -> Option<&Self> {
        self.parts.as_ref()?.placeholder.as_ref()
    }

    pub fn selection_look(&self) -> Option<&Self> {
        self.parts.as_ref()?.selection.as_ref()
    }

    /// Whether it scrolls once its states are laid in.
    pub(crate) fn scrolls(&self) -> bool {
        let overflow = &self.style.overflow;
        let scroll = Some(Overflow::Scroll);
        overflow.x == scroll || overflow.y == scroll
    }

    pub(crate) fn parts_mut(&mut self) -> &mut Parts {
        self.parts.get_or_insert_default()
    }

    /// Keeps the rules in the order Tailwind writes its variants.
    pub(crate) fn push_rule(&mut self, when: When, body: Body) {
        let rank = when.rank();
        let place = self.rules.partition_point(|rule| rule.when.rank() <= rank);
        self.rules.insert(place, Rule { when, body });
    }

    pub(crate) fn pace(&self) -> Pace {
        let extra = &self.extra;
        Pace {
            moves: extra.moves.unwrap_or_default(),
            ms: extra.ms.unwrap_or(DEFAULT_MS),
            delay: extra.delay.unwrap_or_default(),
            curve: extra.curve.unwrap_or_default(),
        }
    }
}

/// Later looks win, field by field, state by state.
pub fn cn(looks: impl IntoIterator<Item = Look>) -> Look {
    let mut looks = looks.into_iter();
    let mut merged = looks.next().unwrap_or_default();
    for look in looks {
        merged.merge(look);
    }
    merged
}

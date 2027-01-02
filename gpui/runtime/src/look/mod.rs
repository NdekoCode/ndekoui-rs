//! What a class string is on the web: a `Look`, merged field by field, with its states.

mod affine;
mod animation;
mod boxed;
mod curve;
mod draw;
pub(crate) mod env;
mod family;
mod fitted;
mod flow;
mod frame_probe;
mod glide;
mod grid;
mod layout;
mod mark;
mod moves;
mod painted;
mod placed;
mod setters;
mod slot;
mod states;
mod typed;
mod utilities;
mod vars;
mod weight;
mod when;
mod wrapping;

use std::rc::Rc;
use std::sync::Arc;

use gpui::prelude::FluentBuilder;
use gpui::{
    AbsoluteLength, Background, DefiniteLength, GridLocation, GridPlacement, Hsla, Length,
    ObjectFit, Overflow, Pixels, Refineable, RenderImage, SharedString, StyleRefinement, Styled,
    px,
};

use crate::paint::{Edge, Layer};
use glide::Pace;
use vars::VarList;
use when::When;

pub use animation::{Animation, Keyframes, Pose};
pub use boxed::{Boxed, Looked};
pub use curve::{
    Curve, ease_drawer, ease_in_out_strong, ease_out_quint, ease_out_strong, ease_standard,
};
pub use env::{parent_box, parent_radius};
pub(crate) use flow::has_words;
pub use grid::Track;
pub use mark::{WordMark, rows_of};
pub use moves::Moves;
pub(crate) use painted::{Painted, use_painted};
pub use slot::{icon_default, icon_look};
pub use typed::TypedText;
pub use utilities::hairline;
pub use vars::{Var, Vars, color_var, vh, vw};
pub use wrapping::breaking;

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
            fn is_set(&self) -> bool {
                $(self.$name.is_some())||*
            }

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
    hatch: Background,
    picture: SharedString,
    image: Arc<RenderImage>,
    fades: Vec<(Edge, DefiniteLength, DefiniteLength)>,
    decoration_color: Hsla,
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
    is_inline: bool,
    is_sticky: bool,
    // Hidden from the eye only: the focus and the keys still reach it.
    is_for_readers: bool,
    fixed_to: [Option<Pixels>; 4],
    stuck_top: Pixels,
    stuck_bottom: Pixels,
    stuck_left: Pixels,
    stuck_right: Pixels,
    object_fit: Rc<dyn Fn() -> ObjectFit>,
    fill: Option<Hsla>,
    stroke: Option<Hsla>,
    stroke_width: f32,
    stroke_dash: Vec<f32>,
    stroke_offset: f32,
    inherits_radius: bool,
    inherits_top_radius: bool,
    ignores_pointer: bool,
    fits_width: bool,
    hugs: bool,
    hugs_letters: bool,
    is_sentence: bool,
    fits_height: bool,
    is_balanced: bool,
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

/// The column of one look and the row of another go together.
fn joined_place(under: &StyleRefinement, over: &StyleRefinement) -> Option<GridLocation> {
    let Some(mut place) = over.grid_location.clone() else {
        return under.grid_location.clone();
    };
    let Some(under) = &under.grid_location else {
        return Some(place);
    };
    let free = GridPlacement::Auto..GridPlacement::Auto;
    if place.row == free {
        place.row = under.row.clone();
    }
    if place.column == free {
        place.column = under.column.clone();
    }
    Some(place)
}

impl Look {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `other` on top: what it sets wins, state by state.
    pub fn merge(&mut self, mut other: Self) {
        if other.keeps_no_height() {
            other.style.min_size.height = None;
        }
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
            self.forget_what_is_sized_again(&other.style);
            let place = joined_place(&self.style, &other.style);
            self.style.refine(&other.style);
            self.style.grid_location = place;
            self.extra.merge(*other.extra);
        }
        for rule in other.rules {
            self.push_rule(rule.when, rule.body);
        }
    }

    /// Whether the look says that a disabled element is not faded.
    pub fn is_clear_when_disabled(&self) -> bool {
        self.rules.iter().any(|rule| {
            let Body::Look(look) = &rule.body else {
                return false;
            };
            let is_clear = look.style.opacity == Some(1.0);
            is_clear && rule.when == When::Data(DISABLED.into())
        })
    }

    /// The look without what it says of a disabled element.
    pub fn without_disabled(mut self) -> Self {
        self.rules
            .retain(|rule| rule.when != When::Data(DISABLED.into()));
        self
    }

    /// The `min_h` of a `KeptBox` that has not measured anything yet.
    fn keeps_no_height(&self) -> bool {
        let Some(Length::Definite(least)) = self.style.min_size.height else {
            return false;
        };
        let DefiniteLength::Absolute(AbsoluteLength::Pixels(least)) = least else {
            return false;
        };
        least < px(0.0)
    }

    /// A plain size written later wins over a computed one.
    fn forget_what_is_sized_again(&mut self, style: &StyleRefinement) {
        let extra = &mut self.extra;
        if style.size.width.is_some() {
            extra.calc_width = None;
            extra.fits_width = None;
        }
        if style.size.height.is_some() {
            extra.calc_height = None;
            extra.fits_height = None;
        }
        if style.max_size.width.is_some() {
            extra.calc_max_width = None;
        }
        if style.max_size.height.is_some() {
            extra.calc_max_height = None;
        }
        if style.grid_cols.is_some() {
            extra.columns = None;
            extra.fill_min = None;
        }
        if style.grid_rows.is_some() {
            extra.lines = None;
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

    /// `table-cell` written as a block: the cell stays the column that centres its content.
    pub(crate) fn blocks_to_columns(&mut self) {
        let display = &mut self.style.display;
        if *display == Some(gpui::Display::Block) {
            *display = Some(gpui::Display::Flex);
        }
        for rule in &mut self.rules {
            if let Body::Look(look) = &mut rule.body {
                look.blocks_to_columns();
            }
        }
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

/// Later looks win, field by field, state by state. A text size brings its own line height, or the
/// one of the text around: the line height given before it goes, as on the web.
pub fn cn(looks: impl IntoIterator<Item = Look>) -> Look {
    let mut looks = looks.into_iter();
    let mut merged = looks.next().unwrap_or_default();
    for look in looks {
        let text = &look.style.text;
        let is_only_sized = text.font_size.is_some() && text.line_height.is_none();
        if is_only_sized {
            merged.style.text.line_height = None;
        }
        merged.merge(look);
    }
    merged
}

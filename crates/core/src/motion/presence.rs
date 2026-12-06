//! Presences as data: how an element looks as it appears, once it is in and
//! as it leaves, with how it moves between those looks, as motion's
//! `initial`, `animate`, `exit` and `transition` props give them inside
//! `AnimatePresence initial={false}`. `PresenceState` walks an element
//! through its presence, and `PresenceMotion::style` gives its inline style
//! at each step. `use_presence`, in each flavour, plays them on the page. In
//! a keyed list, each row plays its own presence.

use super::transition::{MILLISECONDS_PER_SECOND, Transition, property_transition_declarations};
use crate::js::js_number;

/// The properties a look sets, as CSS names them.
const HEIGHT: &str = "height";
const OPACITY: &str = "opacity";
const WIDTH: &str = "width";
const PADDING_TOP: &str = "padding-top";
const PADDING_BOTTOM: &str = "padding-bottom";
const FILTER: &str = "filter";
const TRANSFORM: &str = "transform";
/// The size the content gives an element.
const AUTO: &str = "auto";
/// A look whose offsets and scale are all at rest, as motion writes it.
const NO_TRANSFORM: &str = "none";
/// The functions of a transform, in the order motion writes them.
const TRANSLATE_X: &str = "translateX";
const TRANSLATE_Y: &str = "translateY";
const SCALE: &str = "scale";
/// What separates the functions of a transform.
const FUNCTION_SEPARATOR: &str = " ";
/// The unit of offsets and blurs; a scale has none.
const PIXELS: &str = "px";
const NO_UNIT: &str = "";
/// An offset that moves nothing, and a scale that keeps the size.
const NO_OFFSET: f64 = 0.0;
const NO_SCALING: f64 = 1.0;
/// What separates the declarations of an inline style.
const DECLARATION_SEPARATOR: &str = ";";

/// A length motion animates: pixels, or the size the content gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Px(f64),
    /// The size the content gives the element, as motion's `'auto'`.
    Auto,
}

/// How an element looks at one end of its presence. A property left at
/// `None` keeps its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub opacity: Option<f64>,
    /// A horizontal offset in pixels, as motion's `x`.
    pub x: Option<f64>,
    /// A vertical offset in pixels, as motion's `y`.
    pub y: Option<f64>,
    /// A size factor, as motion's `scale`.
    pub scale: Option<f64>,
    /// A blur radius in pixels, as motion's `filter: 'blur(2px)'`.
    pub blur: Option<f64>,
    pub height: Option<Length>,
    /// The width, as motion's `width`. A look moves the height or the
    /// width, not both: the element measures one of them.
    pub width: Option<Length>,
    /// The top padding in pixels, as motion's `paddingTop`.
    pub padding_top: Option<f64>,
    /// The bottom padding in pixels, as motion's `paddingBottom`.
    pub padding_bottom: Option<f64>,
    /// How opacity moves to this look when it takes a transition of its
    /// own, as `transition: { ...SPRING, opacity: { duration: 0.2 } }`
    /// gives it: the other properties keep the presence's transition.
    pub opacity_transition: Option<Transition>,
    /// Properties given as CSS text, such as `&[("transform",
    /// "translateY(110%)"), ("filter", "blur(4px)")]`: written as they are,
    /// in this order and ahead of the ones above, as motion writes a look's
    /// values in the order its object gives them and a text value as it
    /// is. A transform given here replaces the one the offsets and the
    /// scale would write. Give each property once.
    pub css: &'static [(&'static str, &'static str)],
    /// Properties given as CSS text that the element takes once it rests
    /// at this look, as motion's `transitionEnd`, such as `&[("overflow",
    /// "visible")]`: written after the others at rest, in place of the same
    /// property of `css`. While the element moves to this look, each keeps
    /// the value the `initial` look's `css` gives it.
    pub rest_css: &'static [(&'static str, &'static str)],
}

impl Target {
    /// No property: a look starts from it with `..Target::NONE`.
    pub const NONE: Self = Self {
        opacity: None,
        x: None,
        y: None,
        scale: None,
        blur: None,
        height: None,
        width: None,
        padding_top: None,
        padding_bottom: None,
        opacity_transition: None,
        css: &[],
        rest_css: &[],
    };

    /// The transition that moves `property` to this look: opacity's own
    /// when the look gives one, else `transition`.
    fn transition_of<'a>(&'a self, property: &str, transition: &'a Transition) -> &'a Transition {
        let is_opacity = property == OPACITY;
        if !is_opacity {
            return transition;
        }
        let own = self.opacity_transition.as_ref();
        own.unwrap_or(transition)
    }

    /// How long the move to this look runs with `transition`, in
    /// milliseconds: the longest of its properties' transitions.
    fn milliseconds_with(&self, transition: &Transition) -> f64 {
        let shared = transition.milliseconds();
        let Some(own) = &self.opacity_transition else {
            return shared;
        };
        let opacity = own.milliseconds();
        shared.max(opacity)
    }
}

/// How an element appears, stays and leaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresenceMotion {
    /// How the element looks as it appears.
    pub initial: Target,
    /// How it looks once it is in.
    pub animate: Target,
    /// How it looks as it leaves.
    pub exit: Target,
    /// How it moves in, and between looks while it stays.
    pub transition: Transition,
    /// How long it waits before it moves in, in seconds, as the
    /// transition's `delay`.
    pub delay: f64,
    /// How it moves out: the transition its exit look carries.
    pub exit_transition: Transition,
    /// How long it waits before it moves out, in seconds.
    pub exit_delay: f64,
}

impl PresenceMotion {
    /// Whether one of its looks sets the height. The element then measures
    /// it, since CSS cannot move a height to or from `auto`.
    pub fn moves_height(&self) -> bool {
        let enters_with_height = self.initial.height.is_some();
        let rests_with_height = self.animate.height.is_some();
        let leaves_with_height = self.exit.height.is_some();
        enters_with_height || rests_with_height || leaves_with_height
    }

    /// Whether one of its looks sets the width, measured as the height is.
    pub fn moves_width(&self) -> bool {
        let enters_with_width = self.initial.width.is_some();
        let rests_with_width = self.animate.width.is_some();
        let leaves_with_width = self.exit.width.is_some();
        enters_with_width || rests_with_width || leaves_with_width
    }

    /// Whether one of its looks sets a size the element measures.
    fn moves_size(&self) -> bool {
        let moves_height = self.moves_height();
        let moves_width = self.moves_width();
        moves_height || moves_width
    }

    /// Whether the element measures its width rather than its height.
    fn measures_width(&self) -> bool {
        let moves_height = self.moves_height();
        let moves_width = self.moves_width();
        moves_width && !moves_height
    }

    /// The element's inline style in `state`: its look, then the transition
    /// that moves it there. A look reads as motion's server render writes
    /// it, such as `height:auto;opacity:1`.
    pub fn style(&self, state: &PresenceState) -> String {
        let content_height = state.content_height;
        match state.phase {
            PresencePhase::Absent => String::new(),
            PresencePhase::Appearing => still_style(&self.initial, None),
            PresencePhase::Entering => {
                let delay = self.delay;
                let carried = carried_css(&self.animate, &self.initial);
                let transition = &self.transition;
                moving_style(&self.animate, content_height, transition, delay, &carried)
            }
            PresencePhase::Present => resting_style(&self.animate, None),
            PresencePhase::Holding => resting_style(&self.animate, content_height),
            PresencePhase::Returning | PresencePhase::Leaving => {
                let delay = self.exit_delay;
                let transition = &self.exit_transition;
                moving_style(&self.exit, content_height, transition, delay, &[])
            }
            PresencePhase::Left => still_style(&self.exit, None),
        }
    }

    /// The properties its transition moves in `state`, as CSS names them:
    /// the ones its `animate` look sets while it enters, the ones its
    /// `exit` look sets while it leaves, and none otherwise. A flavour finds
    /// the element's running transitions by them.
    pub fn moving_properties(&self, state: &PresenceState) -> Vec<&'static str> {
        match state.phase {
            PresencePhase::Entering => properties_of(&self.animate),
            PresencePhase::Leaving => properties_of(&self.exit),
            _ => Vec::new(),
        }
    }
}

/// Where an element stands in its presence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresencePhase {
    /// Out of the page.
    Absent,
    /// In the page at its `initial` look, until the browser has computed
    /// that look, so the move to `animate` starts from it.
    Appearing,
    /// Moving to its `animate` look.
    Entering,
    /// At its `animate` look, at rest.
    Present,
    /// At its `animate` look with its height in pixels, just before it
    /// leaves: a height moves away from `auto` only from a length.
    Holding,
    /// Shown again while it was leaving: it measures its content, then
    /// enters from where it stands.
    Returning,
    /// Moving to its `exit` look, still in the page until the move ends.
    Leaving,
    /// A row of a list that has left: at its `exit` look, still in the page
    /// until every leaving row of the list has left, since motion removes
    /// them all at once.
    Left,
}

/// What a flavour does next for an element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PresenceStep {
    /// Nothing until the element is shown or hidden.
    Rest,
    /// Read the element as the page draws it now, then give the reading to
    /// `PresenceState::measured`. Reading makes the browser compute the look
    /// the element has, so its next look moves from it.
    Read(PresenceReading),
    /// Wait this many milliseconds for the transition to end, its delay
    /// included, then call `PresenceState::settled`.
    Wait(f64),
}

/// What a flavour reads on the element, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresenceReading {
    /// The height of its content, `scrollHeight`: the height `auto` gives
    /// an element that draws no border.
    ContentHeight,
    /// The height it takes on the page, from `getBoundingClientRect()`.
    Height,
    /// The width of its content, `scrollWidth`, for a look that moves the
    /// width.
    ContentWidth,
    /// The width it takes on the page, from `getBoundingClientRect()`.
    Width,
}

/// Where an element stands in its presence, with the size it measured for
/// a look that sets `height: auto`, or `width: auto`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresenceState {
    pub phase: PresencePhase,
    /// In pixels: the height of its content while it enters, or the height
    /// it holds before it leaves. For a look that moves the width, its
    /// width.
    pub content_height: Option<f64>,
}

impl PresenceState {
    /// The state on the first render: in, at its `animate` look, when it is
    /// shown, since items present on mount do not animate, and out
    /// otherwise.
    pub const fn first(is_shown: bool) -> Self {
        if is_shown {
            return Self::at(PresencePhase::Present);
        }
        Self::at(PresencePhase::Absent)
    }

    /// The state on the first render of a row of a list: at rest when the
    /// row was in the list's first render, as with `initial={false}`, and
    /// appearing when it joins the list later.
    pub const fn first_in_list(starts_at_rest: bool) -> Self {
        if starts_at_rest {
            return Self::at(PresencePhase::Present);
        }
        Self::at(PresencePhase::Appearing)
    }

    /// The state of a row of a list: a row that would go out of the page
    /// stays in it, left, until the list drops it.
    pub fn in_list(self) -> Self {
        match self.phase {
            PresencePhase::Absent => Self::at(PresencePhase::Left),
            _ => self,
        }
    }

    /// Whether the element is in the page: from the moment it is shown
    /// until it has left.
    pub fn is_mounted(&self) -> bool {
        self.phase != PresencePhase::Absent
    }

    /// The state once the element is shown or hidden.
    pub fn toggled(self, is_shown: bool, motion: &PresenceMotion) -> Self {
        if is_shown {
            return self.shown();
        }
        self.hidden(motion)
    }

    /// The state once the element is shown.
    pub fn shown(self) -> Self {
        match self.phase {
            PresencePhase::Absent => Self::at(PresencePhase::Appearing),
            PresencePhase::Holding => Self::at(PresencePhase::Present),
            PresencePhase::Leaving | PresencePhase::Left => {
                self.with_phase(PresencePhase::Returning)
            }
            _ => self,
        }
    }

    /// The state once the element is hidden. An element at rest whose look
    /// sets the height first holds the height it takes.
    pub fn hidden(self, motion: &PresenceMotion) -> Self {
        match self.phase {
            PresencePhase::Appearing => Self::at(PresencePhase::Absent),
            PresencePhase::Entering | PresencePhase::Returning => {
                self.with_phase(PresencePhase::Leaving)
            }
            PresencePhase::Present => leaving_from_rest(motion),
            _ => self,
        }
    }

    /// The state once the reading the step asked for is taken, in pixels.
    pub fn measured(self, reading: f64) -> Self {
        match self.phase {
            PresencePhase::Appearing | PresencePhase::Returning => {
                Self::measured_at(PresencePhase::Entering, reading)
            }
            PresencePhase::Holding => self.held(reading),
            _ => self,
        }
    }

    /// The state when the page cannot give the reading, as on a renderer
    /// that does not measure: the element moves on without a height, so a
    /// look with `height: auto` lands at once while the rest still moves.
    pub fn unmeasured(self) -> Self {
        match self.phase {
            PresencePhase::Appearing | PresencePhase::Returning => {
                Self::at(PresencePhase::Entering)
            }
            PresencePhase::Holding => Self::at(PresencePhase::Leaving),
            _ => self,
        }
    }

    /// The state once the running transition has ended.
    pub fn settled(self) -> Self {
        match self.phase {
            PresencePhase::Entering => Self::at(PresencePhase::Present),
            PresencePhase::Leaving => Self::at(PresencePhase::Absent),
            _ => self,
        }
    }

    /// What the flavour does next.
    pub fn step(&self, motion: &PresenceMotion) -> PresenceStep {
        match self.phase {
            PresencePhase::Appearing | PresencePhase::Returning => {
                let reading = content_reading_of(motion);
                PresenceStep::Read(reading)
            }
            PresencePhase::Holding => {
                let reading = held_reading_of(motion);
                PresenceStep::Read(reading)
            }
            PresencePhase::Entering => wait_for(&motion.animate, &motion.transition, motion.delay),
            PresencePhase::Leaving => {
                wait_for(&motion.exit, &motion.exit_transition, motion.exit_delay)
            }
            PresencePhase::Absent | PresencePhase::Present | PresencePhase::Left => {
                PresenceStep::Rest
            }
        }
    }

    const fn at(phase: PresencePhase) -> Self {
        Self {
            phase,
            content_height: None,
        }
    }

    const fn measured_at(phase: PresencePhase, height: f64) -> Self {
        Self {
            phase,
            content_height: Some(height),
        }
    }

    const fn with_phase(self, phase: PresencePhase) -> Self {
        Self { phase, ..self }
    }

    /// A holding element first takes the height it reads, then leaves once
    /// the page draws that height.
    fn held(self, height: f64) -> Self {
        let holds_a_height = self.content_height.is_some();
        if holds_a_height {
            return self.with_phase(PresencePhase::Leaving);
        }
        Self::measured_at(PresencePhase::Holding, height)
    }
}

fn leaving_from_rest(motion: &PresenceMotion) -> PresenceState {
    let moves_size = motion.moves_size();
    if moves_size {
        return PresenceState::at(PresencePhase::Holding);
    }
    PresenceState::at(PresencePhase::Leaving)
}

/// What an appearing element reads: the size of its content along the
/// side its looks move.
fn content_reading_of(motion: &PresenceMotion) -> PresenceReading {
    let measures_width = motion.measures_width();
    if measures_width {
        return PresenceReading::ContentWidth;
    }
    PresenceReading::ContentHeight
}

/// What an element at rest reads before it leaves: the size it takes
/// along the side its looks move.
fn held_reading_of(motion: &PresenceMotion) -> PresenceReading {
    let measures_width = motion.measures_width();
    if measures_width {
        return PresenceReading::Width;
    }
    PresenceReading::Height
}

/// How long until the move to `target` ends: its delay, then its longest
/// run. A negative delay starts the move part way, as CSS does, so it ends
/// sooner.
fn wait_for(target: &Target, transition: &Transition, delay: f64) -> PresenceStep {
    let moving = target.milliseconds_with(transition);
    let waiting = delay * MILLISECONDS_PER_SECOND;
    let total = moving + waiting;
    let milliseconds = total.max(0.0);
    PresenceStep::Wait(milliseconds)
}

/// One property of a look, as CSS writes it.
struct Declaration {
    property: &'static str,
    value: String,
}

/// One function of a transform, such as `translateX(4px)`.
struct TransformPart {
    name: &'static str,
    value: f64,
    /// The value at which motion leaves the function out.
    resting: f64,
    unit: &'static str,
}

/// A look as an inline style.
fn still_style(target: &Target, content_height: Option<f64>) -> String {
    let declarations = declarations_of(target, content_height);
    let mut parts = Vec::new();
    for declaration in &declarations {
        let property = declaration.property;
        let value = &declaration.value;
        let part = format!("{property}:{value}");
        parts.push(part);
    }
    parts.join(DECLARATION_SEPARATOR)
}

/// A look at rest: its declarations, then its `rest_css`, which replaces
/// the same property of its `css`.
fn resting_style(target: &Target, content_height: Option<f64>) -> String {
    let declarations = declarations_of(target, content_height);
    let mut parts = Vec::new();
    for declaration in &declarations {
        let property = declaration.property;
        let is_replaced = rests_with(target, property);
        if is_replaced {
            continue;
        }
        let value = &declaration.value;
        let part = format!("{property}:{value}");
        parts.push(part);
    }
    for (property, value) in target.rest_css {
        let part = format!("{property}:{value}");
        parts.push(part);
    }
    parts.join(DECLARATION_SEPARATOR)
}

/// Whether the look's `rest_css` sets `property`.
fn rests_with(target: &Target, property: &str) -> bool {
    let mut entries = target.rest_css.iter();
    entries.any(|(name, _)| *name == property)
}

/// The value the look's `css` gives `property`, if any.
fn css_value_of(target: &Target, property: &str) -> Option<&'static str> {
    let mut entries = target.css.iter();
    let found = entries.find(|(name, _)| *name == property);
    found.map(|(_, value)| *value)
}

/// What a look's `rest_css` properties show while the element moves to
/// it: the values the look it comes from gives them, as motion leaves a
/// value alone until `transitionEnd` sets it.
fn carried_css(target: &Target, from: &Target) -> Vec<(&'static str, &'static str)> {
    let mut carried = Vec::new();
    for (property, _) in target.rest_css {
        let from_value = css_value_of(from, property);
        if let Some(value) = from_value {
            carried.push((*property, value));
        }
    }
    carried
}

/// A look as an inline style, with the `carried` properties it keeps from
/// the look before, then the transition that moves each property it sets,
/// `delay` seconds late.
fn moving_style(
    target: &Target,
    content_height: Option<f64>,
    transition: &Transition,
    delay: f64,
    carried: &[(&'static str, &'static str)],
) -> String {
    let look = still_style(target, content_height);
    let mut parts = Vec::new();
    let has_look = !look.is_empty();
    if has_look {
        parts.push(look);
    }
    for (property, value) in carried {
        let part = format!("{property}:{value}");
        parts.push(part);
    }
    let properties = properties_of(target);
    let mut moves = Vec::new();
    for property in properties {
        let property_transition = target.transition_of(property, transition);
        moves.push((property, property_transition));
    }
    let has_moves = !moves.is_empty();
    if has_moves {
        let transitions = property_transition_declarations(&moves, delay);
        parts.extend(transitions);
    }
    parts.join(DECLARATION_SEPARATOR)
}

/// The properties a look sets, in the order motion writes them: the ones
/// given as text, then the others, the transform its offsets and scale make
/// last. motion keeps the order of a look's object for all but that
/// transform; ndekoui's looks without text all give height, opacity, width,
/// then the filter.
fn declarations_of(target: &Target, content_height: Option<f64>) -> Vec<Declaration> {
    let mut declarations = Vec::new();
    for (property, value) in target.css {
        let declaration = Declaration {
            property,
            value: value.to_string(),
        };
        declarations.push(declaration);
    }
    if let Some(height) = target.height {
        let value = height_value(height, content_height);
        let declaration = Declaration {
            property: HEIGHT,
            value,
        };
        declarations.push(declaration);
    }
    if let Some(opacity) = target.opacity {
        let value = js_number(opacity);
        let declaration = Declaration {
            property: OPACITY,
            value,
        };
        declarations.push(declaration);
    }
    if let Some(width) = target.width {
        let value = height_value(width, content_height);
        let declaration = Declaration {
            property: WIDTH,
            value,
        };
        declarations.push(declaration);
    }
    let paddings = [
        (PADDING_TOP, target.padding_top),
        (PADDING_BOTTOM, target.padding_bottom),
    ];
    for (property, padding) in paddings {
        let Some(pixels) = padding else {
            continue;
        };
        let value = pixels_value(pixels);
        let declaration = Declaration { property, value };
        declarations.push(declaration);
    }
    if let Some(blur) = target.blur {
        let value = blur_value(blur);
        let declaration = Declaration {
            property: FILTER,
            value,
        };
        declarations.push(declaration);
    }
    let has_text_transform = sets_text_transform(target);
    let transform = transform_value(target);
    let made_transform = transform.filter(|_| !has_text_transform);
    if let Some(value) = made_transform {
        let declaration = Declaration {
            property: TRANSFORM,
            value,
        };
        declarations.push(declaration);
    }
    declarations
}

/// Whether the look gives its transform as text.
fn sets_text_transform(target: &Target) -> bool {
    let properties = target.css.iter();
    let mut names = properties.map(|(property, _)| *property);
    names.any(|property| property == TRANSFORM)
}

fn properties_of(target: &Target) -> Vec<&'static str> {
    let declarations = declarations_of(target, None);
    let mut properties = Vec::new();
    for declaration in &declarations {
        properties.push(declaration.property);
    }
    properties
}

/// A height or a width: its pixels, or the content's measured size for
/// `auto` while it moves or holds.
fn height_value(height: Length, content_height: Option<f64>) -> String {
    match (height, content_height) {
        (Length::Px(pixels), _) => pixels_value(pixels),
        (Length::Auto, Some(pixels)) => pixels_value(pixels),
        (Length::Auto, None) => AUTO.to_string(),
    }
}

fn pixels_value(pixels: f64) -> String {
    let number = js_number(pixels);
    format!("{number}px")
}

/// A blur as motion writes the filter: `blur(2px)`.
fn blur_value(blur: f64) -> String {
    let number = js_number(blur);
    format!("blur({number}{PIXELS})")
}

/// The transform a look sets, as motion writes it: its offsets, then its
/// scale, each left out at rest, or `none` when all are. `None` when the
/// look sets neither offset nor scale.
fn transform_value(target: &Target) -> Option<String> {
    let parts = transform_parts(target);
    let sets_transform = !parts.is_empty();
    if !sets_transform {
        return None;
    }
    let mut functions = Vec::new();
    for part in &parts {
        let is_resting = part.value == part.resting;
        if is_resting {
            continue;
        }
        let function = transform_function(part);
        functions.push(function);
    }
    let is_still = functions.is_empty();
    if is_still {
        let still = NO_TRANSFORM.to_string();
        return Some(still);
    }
    let joined = functions.join(FUNCTION_SEPARATOR);
    Some(joined)
}

fn transform_parts(target: &Target) -> Vec<TransformPart> {
    let mut parts = Vec::new();
    if let Some(x) = target.x {
        let part = TransformPart {
            name: TRANSLATE_X,
            value: x,
            resting: NO_OFFSET,
            unit: PIXELS,
        };
        parts.push(part);
    }
    if let Some(y) = target.y {
        let part = TransformPart {
            name: TRANSLATE_Y,
            value: y,
            resting: NO_OFFSET,
            unit: PIXELS,
        };
        parts.push(part);
    }
    if let Some(scale) = target.scale {
        let part = TransformPart {
            name: SCALE,
            value: scale,
            resting: NO_SCALING,
            unit: NO_UNIT,
        };
        parts.push(part);
    }
    parts
}

fn transform_function(part: &TransformPart) -> String {
    let name = part.name;
    let number = js_number(part.value);
    let unit = part.unit;
    format!("{name}({number}{unit})")
}

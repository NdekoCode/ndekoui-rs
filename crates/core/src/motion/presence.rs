use super::transition::{MILLISECONDS_PER_SECOND, Transition, property_transition_declarations};
use crate::js::js_number;

const HEIGHT: &str = "height";
const OPACITY: &str = "opacity";
const WIDTH: &str = "width";
const PADDING_TOP: &str = "padding-top";
const PADDING_BOTTOM: &str = "padding-bottom";
const FILTER: &str = "filter";
const TRANSFORM: &str = "transform";
const AUTO: &str = "auto";
const NO_TRANSFORM: &str = "none";
const TRANSLATE_X: &str = "translateX";
const TRANSLATE_Y: &str = "translateY";
const SCALE: &str = "scale";
const FUNCTION_SEPARATOR: &str = " ";
const PIXELS: &str = "px";
const NO_UNIT: &str = "";
const NO_OFFSET: f64 = 0.0;
const NO_SCALING: f64 = 1.0;
const DECLARATION_SEPARATOR: &str = ";";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Px(f64),
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub opacity: Option<f64>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub scale: Option<f64>,
    pub blur: Option<f64>,
    pub height: Option<Length>,
    pub width: Option<Length>,
    pub padding_top: Option<f64>,
    pub padding_bottom: Option<f64>,
    pub opacity_transition: Option<Transition>,
    pub css: &'static [(&'static str, &'static str)],
    pub rest_css: &'static [(&'static str, &'static str)],
}

impl Target {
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

    fn transition_of<'a>(&'a self, property: &str, transition: &'a Transition) -> &'a Transition {
        let is_opacity = property == OPACITY;
        if !is_opacity {
            return transition;
        }
        let own = self.opacity_transition.as_ref();
        own.unwrap_or(transition)
    }

    fn milliseconds_with(&self, transition: &Transition) -> f64 {
        let shared = transition.milliseconds();
        let Some(own) = &self.opacity_transition else {
            return shared;
        };
        let opacity = own.milliseconds();
        shared.max(opacity)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresenceMotion {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
    pub transition: Transition,
    pub delay: f64,
    pub exit_transition: Transition,
    pub exit_delay: f64,
}

impl PresenceMotion {
    pub fn moves_height(&self) -> bool {
        let enters_with_height = self.initial.height.is_some();
        let rests_with_height = self.animate.height.is_some();
        let leaves_with_height = self.exit.height.is_some();
        enters_with_height || rests_with_height || leaves_with_height
    }

    pub fn moves_width(&self) -> bool {
        let enters_with_width = self.initial.width.is_some();
        let rests_with_width = self.animate.width.is_some();
        let leaves_with_width = self.exit.width.is_some();
        enters_with_width || rests_with_width || leaves_with_width
    }

    fn moves_size(&self) -> bool {
        let moves_height = self.moves_height();
        let moves_width = self.moves_width();
        moves_height || moves_width
    }

    fn measures_width(&self) -> bool {
        let moves_height = self.moves_height();
        let moves_width = self.moves_width();
        moves_width && !moves_height
    }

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

    pub fn moving_properties(&self, state: &PresenceState) -> Vec<&'static str> {
        match state.phase {
            PresencePhase::Entering => properties_of(&self.animate),
            PresencePhase::Leaving => properties_of(&self.exit),
            _ => Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresencePhase {
    Absent,
    Appearing,
    Entering,
    Present,
    Holding,
    Returning,
    Leaving,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PresenceStep {
    Rest,
    Read(PresenceReading),
    Wait(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresenceReading {
    ContentHeight,
    Height,
    ContentWidth,
    Width,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresenceState {
    pub phase: PresencePhase,
    pub content_height: Option<f64>,
}

impl PresenceState {
    pub const fn first(is_shown: bool) -> Self {
        if is_shown {
            return Self::at(PresencePhase::Present);
        }
        Self::at(PresencePhase::Absent)
    }

    pub const fn first_in_list(starts_at_rest: bool) -> Self {
        if starts_at_rest {
            return Self::at(PresencePhase::Present);
        }
        Self::at(PresencePhase::Appearing)
    }

    pub fn in_list(self) -> Self {
        match self.phase {
            PresencePhase::Absent => Self::at(PresencePhase::Left),
            _ => self,
        }
    }

    pub fn is_mounted(&self) -> bool {
        self.phase != PresencePhase::Absent
    }

    pub fn toggled(self, is_shown: bool, motion: &PresenceMotion) -> Self {
        if is_shown {
            return self.shown();
        }
        self.hidden(motion)
    }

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

    pub fn measured(self, reading: f64) -> Self {
        match self.phase {
            PresencePhase::Appearing | PresencePhase::Returning => {
                Self::measured_at(PresencePhase::Entering, reading)
            }
            PresencePhase::Holding => self.held(reading),
            _ => self,
        }
    }

    pub fn unmeasured(self) -> Self {
        match self.phase {
            PresencePhase::Appearing | PresencePhase::Returning => {
                Self::at(PresencePhase::Entering)
            }
            PresencePhase::Holding => Self::at(PresencePhase::Leaving),
            _ => self,
        }
    }

    pub fn settled(self) -> Self {
        match self.phase {
            PresencePhase::Entering => Self::at(PresencePhase::Present),
            PresencePhase::Leaving => Self::at(PresencePhase::Absent),
            _ => self,
        }
    }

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

fn content_reading_of(motion: &PresenceMotion) -> PresenceReading {
    let measures_width = motion.measures_width();
    if measures_width {
        return PresenceReading::ContentWidth;
    }
    PresenceReading::ContentHeight
}

fn held_reading_of(motion: &PresenceMotion) -> PresenceReading {
    let measures_width = motion.measures_width();
    if measures_width {
        return PresenceReading::Width;
    }
    PresenceReading::Height
}

fn wait_for(target: &Target, transition: &Transition, delay: f64) -> PresenceStep {
    let moving = target.milliseconds_with(transition);
    let waiting = delay * MILLISECONDS_PER_SECOND;
    let total = moving + waiting;
    let milliseconds = total.max(0.0);
    PresenceStep::Wait(milliseconds)
}

struct Declaration {
    property: &'static str,
    value: String,
}

struct TransformPart {
    name: &'static str,
    value: f64,
    resting: f64,
    unit: &'static str,
}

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

fn rests_with(target: &Target, property: &str) -> bool {
    let mut entries = target.rest_css.iter();
    entries.any(|(name, _)| *name == property)
}

fn css_value_of(target: &Target, property: &str) -> Option<&'static str> {
    let mut entries = target.css.iter();
    let found = entries.find(|(name, _)| *name == property);
    found.map(|(_, value)| *value)
}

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

fn blur_value(blur: f64) -> String {
    let number = js_number(blur);
    format!("blur({number}{PIXELS})")
}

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

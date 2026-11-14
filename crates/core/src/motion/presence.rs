//! Presences as data: how an element looks as it appears, once it is in and
//! as it leaves, with how it moves between those looks, as motion's
//! `initial`, `animate`, `exit` and `transition` props give them inside
//! `AnimatePresence`. The `Presence` part of each flavour plays them.

use super::transition::Transition;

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
    /// A vertical offset in pixels, as motion's `y`.
    pub y: Option<f64>,
    pub height: Option<Length>,
}

impl Target {
    /// No property: a look starts from it with `..Target::NONE`.
    pub const NONE: Self = Self {
        opacity: None,
        y: None,
        height: None,
    };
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
    /// How it moves out: the transition its exit look carries.
    pub exit_transition: Transition,
}

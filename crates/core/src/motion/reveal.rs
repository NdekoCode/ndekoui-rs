//! An element that moves between a hidden and a visible look as it enters
//! and leaves the view, as motion's `variants={{ hidden, visible }}` played
//! from `useInView`. The element stays in the page: CSS transitions move it.

use super::presence::{PresenceMotion, PresencePhase, PresenceState, Target};
use super::spring::SpringOptions;
use super::transition::{
    CubicBezier, MILLISECONDS_PER_SECOND, Transition, property_transition_declarations,
};

const OPACITY: &str = "opacity";
const TRANSFORM: &str = "transform";
/// What motion moves at once under reduced motion.
const PLACE_PROPERTIES: [&str; 3] = [TRANSFORM, "height", "width"];

/// motion's transition for a property when none is given.
const DEFAULT_EASE: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));
/// The same for an offset.
const DEFAULT_OFFSET: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(500.0),
    damping: Some(25.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});
/// The same for a scale.
const DEFAULT_SCALE: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(550.0),
    damping: Some(30.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

/// Where an element stands between its two looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RevealPhase {
    /// Hidden since the first render: nothing has moved yet.
    #[default]
    Waiting,
    /// At its visible look, or on the way there.
    Shown,
    /// Hidden again, or on the way back.
    Hidden,
}

impl RevealPhase {
    /// The phase once the element is to be visible or not.
    pub fn next(self, is_visible: bool) -> Self {
        if is_visible {
            return Self::Shown;
        }
        if self == Self::Waiting {
            return Self::Waiting;
        }
        Self::Hidden
    }
}

/// The two looks of an element, and how it moves between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reveal {
    pub hidden: Target,
    pub visible: Target,
    /// `None` gives each property motion's default: a short ease, or a
    /// spring for offsets and scales.
    pub transition: Option<Transition>,
    /// How long each move waits, in seconds.
    pub delay: f64,
    /// Whether offsets, scales and sizes land at once while the rest still
    /// moves, as motion does with `reducedMotion='always'`.
    pub skips_movement: bool,
}

impl Reveal {
    /// The element's inline style in `phase`: its look, then the transition
    /// that takes it there. Before anything has moved it reads as motion's
    /// server render writes it.
    pub fn style(&self, phase: RevealPhase) -> String {
        let target = self.target_at(phase);
        let motion = motion_at(target);
        let at_look = state_at(PresencePhase::Appearing);
        let look = motion.style(&at_look);
        let is_waiting = phase == RevealPhase::Waiting;
        if is_waiting {
            return look;
        }
        let moves = self.moves_to(target);
        let mut borrowed = Vec::new();
        for (property, transition) in &moves {
            borrowed.push((*property, transition));
        }
        let mut parts = vec![look];
        if !borrowed.is_empty() {
            let transitions = property_transition_declarations(&borrowed, self.delay);
            parts.extend(transitions);
        }
        parts.join(";")
    }

    /// How long the move to the visible look takes, its delay included, in
    /// milliseconds.
    pub fn milliseconds(&self) -> f64 {
        let mut longest = 0.0_f64;
        for (_, transition) in self.moves_to(&self.visible) {
            let duration = transition.milliseconds();
            longest = longest.max(duration);
        }
        let delay = self.delay * MILLISECONDS_PER_SECOND;
        longest + delay
    }

    fn target_at(&self, phase: RevealPhase) -> &Target {
        if phase == RevealPhase::Shown {
            return &self.visible;
        }
        &self.hidden
    }

    /// Each property the look sets, with its transition.
    fn moves_to(&self, target: &Target) -> Vec<(&'static str, Transition)> {
        let motion = motion_at(target);
        let entering = state_at(PresencePhase::Entering);
        let mut moves = Vec::new();
        for property in motion.moving_properties(&entering) {
            let transition = self.transition_of(target, property);
            moves.push((property, transition));
        }
        moves
    }

    fn transition_of(&self, target: &Target, property: &str) -> Transition {
        let is_place = PLACE_PROPERTIES.contains(&property);
        if self.skips_movement && is_place {
            return Transition::Instant;
        }
        let own = target.opacity_transition.filter(|_| property == OPACITY);
        let given = own.or(self.transition);
        given.unwrap_or_else(|| default_transition_of(target, property))
    }
}

/// motion's own transition for `property`. Offsets and a scale share one
/// `transform` in CSS, so a look that sets both takes the offsets' spring.
fn default_transition_of(target: &Target, property: &str) -> Transition {
    let is_transform = property == TRANSFORM;
    if !is_transform {
        return DEFAULT_EASE;
    }
    let has_offset = target.x.is_some() || target.y.is_some();
    if has_offset {
        return DEFAULT_OFFSET;
    }
    if target.scale.is_some() {
        return DEFAULT_SCALE;
    }
    DEFAULT_EASE
}

/// A presence that only knows `target`, for the way it writes a look.
fn motion_at(target: &Target) -> PresenceMotion {
    PresenceMotion {
        initial: *target,
        animate: *target,
        exit: *target,
        transition: Transition::Instant,
        delay: 0.0,
        exit_transition: Transition::Instant,
        exit_delay: 0.0,
    }
}

fn state_at(phase: PresencePhase) -> PresenceState {
    PresenceState {
        phase,
        content_height: None,
    }
}

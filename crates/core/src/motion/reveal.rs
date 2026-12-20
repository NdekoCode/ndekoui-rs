use super::presence::{PresenceMotion, PresencePhase, PresenceState, Target};
use super::spring::SpringOptions;
use super::transition::{
    CubicBezier, MILLISECONDS_PER_SECOND, Transition, property_transition_declarations,
};

const OPACITY: &str = "opacity";
const TRANSFORM: &str = "transform";
const PLACE_PROPERTIES: [&str; 3] = [TRANSFORM, "height", "width"];

const DEFAULT_EASE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));
const DEFAULT_OFFSET: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(500.0),
    damping: Some(25.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});
const DEFAULT_SCALE: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(550.0),
    damping: Some(30.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RevealPhase {
    #[default]
    Waiting,
    Shown,
    Hidden,
}

impl RevealPhase {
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reveal {
    pub hidden: Target,
    pub visible: Target,
    pub transition: Option<Transition>,
    pub delay: f64,
    pub skips_movement: bool,
}

impl Reveal {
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

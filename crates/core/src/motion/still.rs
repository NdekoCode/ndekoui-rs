//! A presence under reduced motion, as motion plays one inside
//! `MotionConfig reducedMotion='always'`: positions, scales and sizes land
//! at once, and the opacity still fades with its transition.

use super::presence::{PresenceMotion, Target};
use super::transition::Transition;

const TRANSFORM: &str = "transform";

/// `motion` without its moves: the element enters where it rests and
/// leaves where it stands last, and its opacity fades as before. A blur
/// that leaves with a move lands at once with it.
pub fn without_moves(motion: PresenceMotion) -> PresenceMotion {
    let initial = started_at_rest(motion.initial, &motion.animate);
    let moves_out = moves(&motion.exit);
    if !moves_out {
        return PresenceMotion { initial, ..motion };
    }
    let mut exit = motion.exit;
    let fades_out = exit.opacity.is_some();
    if fades_out {
        let own = exit.opacity_transition;
        let fade = own.unwrap_or(motion.exit_transition);
        exit.opacity_transition = Some(fade);
    }
    PresenceMotion {
        initial,
        exit,
        exit_transition: Transition::Instant,
        ..motion
    }
}

/// Whether the look places, scales or sizes the element.
fn moves(look: &Target) -> bool {
    let has_offset = look.x.is_some() || look.y.is_some();
    let has_size = look.height.is_some() || look.width.is_some();
    let has_scale = look.scale.is_some();
    let has_transform = sets_transform(look);
    let is_placed = has_offset || has_transform;
    let is_sized = has_size || has_scale;
    is_placed || is_sized
}

fn sets_transform(look: &Target) -> bool {
    let mut entries = look.css.iter();
    entries.any(|(property, _)| *property == TRANSFORM)
}

/// `initial` with the place, the scale and the size of the look at rest.
fn started_at_rest(initial: Target, rest: &Target) -> Target {
    let mut started = initial;
    started.x = settled(initial.x, rest.x);
    started.y = settled(initial.y, rest.y);
    started.scale = settled(initial.scale, rest.scale);
    started.height = settled(initial.height, rest.height);
    started.width = settled(initial.width, rest.width);
    let has_transform = sets_transform(&initial);
    if has_transform {
        started.css = rest.css;
    }
    started
}

/// The value at rest of a property the first look sets.
fn settled<T>(first: Option<T>, rest: Option<T>) -> Option<T> {
    first.as_ref()?;
    rest.or(first)
}

#[cfg(test)]
mod tests {
    use super::without_moves;
    use crate::motion::{CubicBezier, Length, PresenceMotion, Target, Transition};

    #[test]
    fn keeps_the_fade_and_drops_the_moves() {
        let hidden = Target {
            opacity: Some(0.0),
            y: Some(20.0),
            height: Some(Length::Px(0.0)),
            ..Target::NONE
        };
        let shown = Target {
            opacity: Some(1.0),
            y: Some(0.0),
            height: Some(Length::Auto),
            ..Target::NONE
        };
        let fade = Transition::tween(0.2, CubicBezier::new(0.0, 0.0, 0.58, 1.0));
        let still = without_moves(PresenceMotion {
            initial: hidden,
            animate: shown,
            exit: hidden,
            transition: fade,
            delay: 0.0,
            exit_transition: fade,
            exit_delay: 0.0,
        });
        assert_eq!(still.initial.opacity, Some(0.0));
        assert_eq!(still.initial.y, Some(0.0));
        assert_eq!(still.initial.height, Some(Length::Auto));
        assert_eq!(still.exit.opacity_transition, Some(fade));
        assert_eq!(still.exit_transition, Transition::Instant);
    }
}

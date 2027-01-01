//! The keyframes of ndeko.css and of the site's stylesheet.

use super::curve::Curve;

const FULL_TURN: f32 = 360.0;

#[derive(Clone, Copy, Debug, Default)]
pub enum Animation {
    #[default]
    None,
    Spin,
    Ping,
    Pulse,
    Bounce,
    Float,
    Marquee,
    MarqueeY,
    /// A light that crosses: moves the element from one side to the other of its own width.
    Shimmer,
    OrbArrive,
    IconTurn,
    IconFade,
    TileGlow,
    Settle,
    SettlePlain,
    LineIn,
    Sharpen,
    Custom(Keyframes),
}

/// Keyframes of your own. `pose` receives the time from 0 to 1 and gives the pose at that time.
#[derive(Clone, Copy, Debug)]
pub struct Keyframes {
    pub ms: u64,
    pub is_endless: bool,
    pub curve: Curve,
    pub pose: fn(f32) -> Pose,
}

/// What an animation adds to the look at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub opacity: f32,
    /// Pixels.
    pub x: f32,
    pub y: f32,
    /// Shares of the element's own size.
    pub x_share: f32,
    pub y_share: f32,
    pub scale: f32,
    /// Degrees.
    pub rotate: f32,
    pub blur: f32,
}

impl Pose {
    pub const REST: Self = Self {
        opacity: 1.0,
        x: 0.0,
        y: 0.0,
        x_share: 0.0,
        y_share: 0.0,
        scale: 1.0,
        rotate: 0.0,
        blur: 0.0,
    };
}

fn endless(ms: u64, curve: Curve, pose: fn(f32) -> Pose) -> Keyframes {
    Keyframes {
        ms,
        is_endless: true,
        curve,
        pose,
    }
}

fn once(ms: u64, curve: Curve, pose: fn(f32) -> Pose) -> Keyframes {
    Keyframes {
        ms,
        is_endless: false,
        curve,
        pose,
    }
}

/// There and back, slowing down at both ends.
fn sway(time: f32) -> f32 {
    let is_going = time < 0.5;
    if is_going {
        return Curve::Bezier(0.42, 0.0, 0.58, 1.0).ease(time * 2.0);
    }
    1.0 - Curve::Bezier(0.42, 0.0, 0.58, 1.0).ease(time * 2.0 - 1.0)
}

fn spin(time: f32) -> Pose {
    Pose {
        rotate: time * FULL_TURN,
        ..Pose::REST
    }
}

fn ping(time: f32) -> Pose {
    const END: f32 = 0.75;
    let curve = Curve::Bezier(0.0, 0.0, 0.2, 1.0);
    let share = curve.ease((time / END).min(1.0));
    Pose {
        scale: 1.0 + share,
        opacity: 1.0 - share,
        ..Pose::REST
    }
}

fn pulse(time: f32) -> Pose {
    let pace = Curve::Bezier(0.4, 0.0, 0.6, 1.0);
    let is_going = time < 0.5;
    let share = if is_going {
        pace.ease(time * 2.0)
    } else {
        1.0 - pace.ease(time * 2.0 - 1.0)
    };
    Pose {
        opacity: 1.0 - share * 0.5,
        ..Pose::REST
    }
}

fn bounce(time: f32) -> Pose {
    let is_falling = time < 0.5;
    let height = if is_falling {
        1.0 - Curve::Bezier(0.8, 0.0, 1.0, 1.0).ease(time * 2.0)
    } else {
        Curve::Bezier(0.0, 0.0, 0.2, 1.0).ease(time * 2.0 - 1.0)
    };
    Pose {
        y_share: height * -0.25,
        ..Pose::REST
    }
}

fn float(time: f32) -> Pose {
    Pose {
        y: sway(time) * -6.0,
        ..Pose::REST
    }
}

fn marquee(time: f32) -> Pose {
    Pose {
        x_share: time * -0.5,
        ..Pose::REST
    }
}

fn marquee_y(time: f32) -> Pose {
    Pose {
        y_share: time * -0.5,
        ..Pose::REST
    }
}

fn shimmer(time: f32) -> Pose {
    Pose {
        x_share: time * 2.0 - 1.0,
        ..Pose::REST
    }
}

fn orb_arrive(time: f32) -> Pose {
    let rest = 1.0 - time;
    Pose {
        blur: rest * 3.0,
        scale: 1.0 - rest * 0.18,
        opacity: 1.0 - rest * 0.6,
        ..Pose::REST
    }
}

fn icon_turn(time: f32) -> Pose {
    let rest = 1.0 - time;
    Pose {
        opacity: time,
        rotate: rest * -90.0,
        scale: 1.0 - rest * 0.5,
        ..Pose::REST
    }
}

fn icon_fade(time: f32) -> Pose {
    Pose {
        opacity: time,
        ..Pose::REST
    }
}

fn tile_glow(time: f32) -> Pose {
    Pose {
        opacity: sway(time),
        ..Pose::REST
    }
}

fn settle(time: f32) -> Pose {
    let rest = 1.0 - time;
    Pose {
        opacity: time,
        y: rest * 12.0,
        blur: rest * 8.0,
        ..Pose::REST
    }
}

fn settle_plain(time: f32) -> Pose {
    let rest = 1.0 - time;
    Pose {
        opacity: time,
        y: rest * 16.0,
        ..Pose::REST
    }
}

fn line_in(time: f32) -> Pose {
    let rest = 1.0 - time;
    Pose {
        opacity: time,
        y: rest * 4.0,
        ..Pose::REST
    }
}

fn sharpen(time: f32) -> Pose {
    let rest = 1.0 - time;
    Pose {
        y: rest * 12.0,
        blur: rest * 8.0,
        ..Pose::REST
    }
}

impl Animation {
    pub(crate) fn keyframes(self) -> Option<Keyframes> {
        let strong = Curve::OutStrong;
        let keyframes = match self {
            Self::None => return None,
            Self::Spin => endless(1000, Curve::Linear, spin),
            Self::Ping => endless(1000, Curve::Linear, ping),
            Self::Pulse => endless(2000, Curve::Linear, pulse),
            Self::Bounce => endless(1000, Curve::Linear, bounce),
            Self::Float => endless(6000, Curve::Linear, float),
            Self::Marquee => endless(40_000, Curve::Linear, marquee),
            Self::MarqueeY => endless(60_000, Curve::Linear, marquee_y),
            Self::Shimmer => endless(2000, Curve::Linear, shimmer),
            Self::OrbArrive => once(280, strong, orb_arrive),
            Self::IconTurn => once(450, Curve::Standard, icon_turn),
            Self::IconFade => once(450, Curve::Standard, icon_fade),
            Self::TileGlow => endless(7000, Curve::Linear, tile_glow),
            Self::Settle => once(700, strong, settle),
            Self::SettlePlain => once(700, strong, settle_plain),
            Self::LineIn => once(220, strong, line_in),
            Self::Sharpen => once(700, strong, sharpen),
            Self::Custom(keyframes) => keyframes,
        };
        Some(keyframes)
    }

    /// Reduced motion stops every animation but this one: it says that something is going on.
    pub(crate) fn always_runs(self) -> bool {
        matches!(self, Self::Spin)
    }
}

impl Keyframes {
    /// The pose after `passed` milliseconds, and whether it still moves.
    pub(crate) fn at(self, passed: f64, ms: u64) -> (Pose, bool) {
        let share = passed / ms.max(1) as f64;
        let is_waiting = share < 0.0;
        if is_waiting {
            return self.waiting();
        }
        if self.is_endless {
            let time = share.fract() as f32;
            return ((self.pose)(self.curve.ease(time)), true);
        }
        let is_over = share >= 1.0;
        if is_over {
            return (Pose::REST, false);
        }
        ((self.pose)(self.curve.ease(share as f32)), true)
    }

    /// Before its delay ends: the ones that play once already show their first pose.
    fn waiting(self) -> (Pose, bool) {
        if self.is_endless {
            return (Pose::REST, true);
        }
        ((self.pose)(0.0), true)
    }
}

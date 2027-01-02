use ndekoui_gpui::icons::{ArrowRightIcon, BellIcon};
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::paint::{self, Shape};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use super::use_pose::Pose;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingIconName {
    Arrow,
    Download,
    Bin,
    Bell,
}

const SWING_OFFSETS: [f64; 6] = [0.0, 0.16, 0.42, 0.64, 0.82, 1.0];

const SWING_REACH: [f64; 6] = [0.0, 1.0, -0.75, 0.45, -0.2, 0.0];

const HOVER_SWING_DEG: f64 = 14.0;

const PRESS_SWING_DEG: f64 = 20.0;

const SWING_CURVE: Curve = Curve::Bezier(0.42, 0.0, 0.58, 1.0);

const ARROW_ACTS: ActLengths = ActLengths {
    hover_ms: 560.0,
    press_ms: 280.0,
};

const BELL_ACTS: ActLengths = ActLengths {
    hover_ms: 800.0,
    press_ms: 520.0,
};

/// How far the arrow goes on its way out, in widths.
const ROLL_REACH: f64 = 1.3;

const ROLL_OUT_AT: f64 = 0.4;

const ROLL_IN_AT: f64 = 0.46;

const POKE_REACH: f64 = 2.5;

const POKE_AT: f64 = 0.4;

const POSE_MOTION: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

fn between(from: f64, to: f64, share: f64) -> f64 {
    from + (to - from) * share
}

fn eased(curve: Curve, share: f64) -> f64 {
    f64::from(curve.ease(share as f32))
}

/// The angle of the bell at `share` of a swing.
fn swing_at(share: f64, amplitude: f64) -> f64 {
    let is_later = |offset: &f64| *offset > share;
    let next = SWING_OFFSETS.iter().position(is_later);
    let Some(next) = next else {
        return 0.0;
    };
    let last = next - 1;
    let span = SWING_OFFSETS[next] - SWING_OFFSETS[last];
    let done = (share - SWING_OFFSETS[last]) / span;
    let done = eased(SWING_CURVE, done);
    amplitude * between(SWING_REACH[last], SWING_REACH[next], done)
}

/// The arrow leaves on the right and comes back from the left.
fn roll_at(share: f64) -> Look {
    let is_leaving = share < ROLL_OUT_AT;
    if is_leaving {
        let gone = eased(Curve::InOutStrong, share / ROLL_OUT_AT);
        let across = ROLL_REACH * gone;
        let opacity = 1.0 - gone;
        return Look::new()
            .translate_x(relative(across as f32))
            .opacity(opacity as f32);
    }
    let is_away = share < ROLL_IN_AT;
    if is_away {
        return Look::new().opacity(0.0);
    }
    let back = (share - ROLL_IN_AT) / (1.0 - ROLL_IN_AT);
    let back = eased(Curve::OutStrong, back);
    let across = between(-ROLL_REACH, 0.0, back);
    Look::new()
        .translate_x(relative(across as f32))
        .opacity(back as f32)
}

fn poke_at(share: f64) -> Look {
    let share = eased(Curve::OutStrong, share);
    let is_going = share < POKE_AT;
    let reach = if is_going {
        share / POKE_AT
    } else {
        (1.0 - share) / (1.0 - POKE_AT)
    };
    let across = POKE_REACH * reach;
    Look::new().translate_x(px(across as f32))
}

#[derive(Clone, Copy)]
struct ActLengths {
    hover_ms: f64,
    press_ms: f64,
}

/// What a glyph plays once, when its pose changes.
#[derive(Clone, Copy, PartialEq)]
enum Act {
    Hover,
    Press,
}

impl ActLengths {
    fn of(self, act: Act) -> f64 {
        match act {
            Act::Hover => self.hover_ms,
            Act::Press => self.press_ms,
        }
    }
}

fn act_of(previous: Pose, pose: Pose) -> Option<Act> {
    let has_changed = previous != pose;
    if !has_changed {
        return None;
    }
    if pose == Pose::Press {
        return Some(Act::Press);
    }
    let starts_hover = pose == Pose::Hover && previous == Pose::Rest;
    starts_hover.then_some(Act::Hover)
}

/// The act that plays now, and the share of it that is done.
#[track_caller]
fn use_act(
    window: &mut Window,
    cx: &mut App,
    pose: Pose,
    lengths: ActLengths,
) -> Option<(Act, f64)> {
    let is_still = prefers_reduced_motion(cx);
    let kept = use_hook(window, cx, || CopyValue::new((pose, None::<(Act, f64)>)));
    let (previous, mut playing) = kept.get();
    let now = now_ms();
    if let Some(act) = act_of(previous, pose) {
        playing = Some((act, now));
    }
    kept.set((pose, playing));
    if is_still {
        return None;
    }
    let (act, started_at) = playing?;
    let share = (now - started_at) / lengths.of(act);
    if share >= 1.0 {
        return None;
    }
    window.request_animation_frame();
    Some((act, share))
}

/// Moves a part of a drawing with the pose. Reduced motion puts it there at once.
#[track_caller]
fn use_pose_value(window: &mut Window, cx: &mut App, target: f64) -> f64 {
    let is_still = prefers_reduced_motion(cx);
    let motion = if is_still {
        Transition::Instant
    } else {
        POSE_MOTION
    };
    use_moving_value(window, cx, target, &motion, 0.0)
}

fn stroked(d: &str) -> Shape {
    paint::path(d)
        .attribute("fill", "none")
        .attribute("stroke-linecap", "round")
        .attribute("stroke-linejoin", "round")
}

fn drawing_look() -> Look {
    Look::new()
        .stroke_width(px(1.75))
        .using(|look, vars| look.stroke(vars.current()))
        .size_4()
}

fn arrow_drop_of(pose: Pose) -> f64 {
    match pose {
        Pose::Rest => 0.0,
        Pose::Hover => 2.4,
        Pose::Press => 3.6,
    }
}

/// How far the lid of the bin is lifted, and how it is turned.
fn lid_pose_of(pose: Pose) -> (f64, f64) {
    match pose {
        Pose::Rest => (0.0, 0.0),
        Pose::Hover => (-1.5, -12.0),
        Pose::Press => (0.9, 0.0),
    }
}

struct ArrowGlyph {
    key: Key,
    pose: Pose,
}

component!(ArrowGlyph);

impl ArrowGlyph {
    #[track_caller]
    pub fn new(pose: Pose) -> Self {
        Self {
            key: Key::here(),
            pose,
        }
    }
}

impl RenderOnce for ArrowGlyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let act = use_act(window, cx, self.pose, ARROW_ACTS);
        let moved = match act {
            Some((Act::Hover, share)) => roll_at(share),
            Some((Act::Press, share)) => poke_at(share),
            None => Look::new(),
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .size_4()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .overflow_hidden(),
            )
            .child(
                div()
                    .look(cn([Look::new().flex(), moved]))
                    .child(ArrowRightIcon::new()),
            )
    }
}

struct BellGlyph {
    key: Key,
    pose: Pose,
}

component!(BellGlyph);

impl BellGlyph {
    #[track_caller]
    pub fn new(pose: Pose) -> Self {
        Self {
            key: Key::here(),
            pose,
        }
    }
}

impl RenderOnce for BellGlyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let act = use_act(window, cx, self.pose, BELL_ACTS);
        let angle = match act {
            Some((Act::Hover, share)) => swing_at(share, HOVER_SWING_DEG),
            Some((Act::Press, share)) => swing_at(share, PRESS_SWING_DEG),
            None => 0.0,
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .origin(0.5, 0.08)
                    .rotate(angle as f32),
            )
            .child(BellIcon::new())
    }
}

struct DownloadGlyph {
    key: Key,
    pose: Pose,
}

component!(DownloadGlyph);

impl DownloadGlyph {
    #[track_caller]
    pub fn new(pose: Pose) -> Self {
        Self {
            key: Key::here(),
            pose,
        }
    }
}

impl RenderOnce for DownloadGlyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drop = use_pose_value(window, cx, arrow_drop_of(self.pose));
        let moved = format!("translate(0 {drop})");
        paint::vector(24.0, 24.0)
            .look(drawing_look())
            .shape(stroked("M12 3.5v11").attribute("transform", &moved))
            .shape(stroked("m7.5 10 4.5 4.5 4.5-4.5").attribute("transform", &moved))
            .shape(stroked(
                "M4.5 15.5v2.2a2.3 2.3 0 0 0 2.3 2.3h10.4a2.3 2.3 0 0 0 2.3-2.3v-2.2",
            ))
    }
}

struct BinGlyph {
    key: Key,
    pose: Pose,
}

component!(BinGlyph);

impl BinGlyph {
    #[track_caller]
    pub fn new(pose: Pose) -> Self {
        Self {
            key: Key::here(),
            pose,
        }
    }
}

impl RenderOnce for BinGlyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (lift, turn) = lid_pose_of(self.pose);
        let lift = use_pose_value(window, cx, lift);
        let turn = use_pose_value(window, cx, turn);
        let lid = format!("translate(0 {lift}) rotate({turn} 4 7.5)");
        paint::vector(24.0, 24.0)
            .look(drawing_look())
            .shape(stroked("M4 7.5h16").attribute("transform", &lid))
            .shape(
                stroked("M9.5 7.5V6.1A1.1 1.1 0 0 1 10.6 5h2.8a1.1 1.1 0 0 1 1.1 1.1v1.4")
                    .attribute("transform", &lid),
            )
            .shape(stroked(
                "M6 7.5l.85 11.1a2 2 0 0 0 2 1.9h6.3a2 2 0 0 0 2-1.9L18 7.5",
            ))
            .shape(stroked("M10.2 11.5v5M13.8 11.5v5"))
    }
}

pub struct LivingGlyph {
    key: Key,
    icon: LivingIconName,
    pose: Pose,
}

component!(LivingGlyph);

#[allow(dead_code)]
impl LivingGlyph {
    #[track_caller]
    pub fn new(icon: LivingIconName, pose: Pose) -> Self {
        Self {
            key: Key::here(),
            icon,
            pose,
        }
    }
}

impl RenderOnce for LivingGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { icon, pose, .. } = self;

        match icon {
            LivingIconName::Arrow => ArrowGlyph::new(pose).into_any_element(),
            LivingIconName::Download => DownloadGlyph::new(pose).into_any_element(),
            LivingIconName::Bin => BinGlyph::new(pose).into_any_element(),
            LivingIconName::Bell => BellGlyph::new(pose).into_any_element(),
        }
    }
}

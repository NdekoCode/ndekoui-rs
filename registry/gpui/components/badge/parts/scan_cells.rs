use gpui::{Bounds, Pixels, canvas, fill, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use super::scan_pattern::{GRID, Grain};

const REST_SCALE: f64 = 0.88;

const GROW_MS: f64 = 340.0;

const APPEAR_MS: f64 = 200.0;

const FADE_SHARE: f64 = 0.3;

const STILL_FADE_MS: f64 = 200.0;

const FALL_EASE: Curve = Curve::Bezier(0.55, 0.085, 0.68, 0.53);

/// The corner of a grain, in shares of its side.
const ROUNDNESS: f64 = 0.3;

/// Where a grain is from its place in the code, in grains.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GrainPose {
    across: f64,
    down: f64,
    scale: f64,
    opacity: f64,
}

const IN_PLACE: GrainPose = GrainPose {
    across: 0.0,
    down: 0.0,
    scale: REST_SCALE,
    opacity: 1.0,
};

fn between(from: f64, to: f64, share: f64) -> f64 {
    from + (to - from) * share
}

fn share_of(elapsed_ms: f64, delay_ms: f64, duration_ms: f64) -> f64 {
    let since = elapsed_ms - delay_ms;
    (since / duration_ms).clamp(0.0, 1.0)
}

fn eased(curve: Curve, share: f64) -> f64 {
    f64::from(curve.ease(share as f32))
}

fn fallen_pose_of(grain: &Grain) -> GrainPose {
    GrainPose {
        across: grain.fall_x,
        down: grain.fall_y,
        scale: 0.0,
        opacity: 0.0,
    }
}

fn falling_pose_of(grain: &Grain, from: GrainPose, elapsed_ms: f64) -> GrainPose {
    let fallen = fallen_pose_of(grain);
    let delay_ms = grain.pour_delay_ms;
    let lands_at = delay_ms + grain.fall_ms;
    let has_landed = elapsed_ms >= lands_at;
    if has_landed {
        return fallen;
    }
    let fall = share_of(elapsed_ms, delay_ms, grain.fall_ms);
    let fall = eased(FALL_EASE, fall);
    let fade_ms = grain.fall_ms * FADE_SHARE;
    let fade = share_of(elapsed_ms, lands_at - fade_ms, fade_ms);
    GrainPose {
        across: between(from.across, fallen.across, fall),
        down: between(from.down, fallen.down, fall),
        scale: from.scale,
        opacity: between(from.opacity, 0.0, fade),
    }
}

fn growing_pose_of(grain: &Grain, from: GrainPose, elapsed_ms: f64) -> GrainPose {
    let delay_ms = grain.grow_delay_ms;
    let grow = share_of(elapsed_ms, delay_ms, GROW_MS);
    let grow = eased(Curve::OutStrong, grow);
    let appear = share_of(elapsed_ms, delay_ms, APPEAR_MS);
    GrainPose {
        across: 0.0,
        down: 0.0,
        scale: between(from.scale, REST_SCALE, grow),
        opacity: between(from.opacity, 1.0, appear),
    }
}

fn still_pose_of(is_fallen: bool, from: GrainPose, elapsed_ms: f64) -> GrainPose {
    let target = if is_fallen { 0.0 } else { 1.0 };
    let fade = share_of(elapsed_ms, 0.0, STILL_FADE_MS);
    GrainPose {
        opacity: between(from.opacity, target, fade),
        ..IN_PLACE
    }
}

/// The last change of the code, and where each grain was then.
#[derive(Clone, Debug, PartialEq)]
struct Pour {
    is_fallen: bool,
    started_at: Option<f64>,
    from: Vec<GrainPose>,
}

fn pose_of(
    grain: &Grain,
    from: GrainPose,
    is_fallen: bool,
    is_still: bool,
    elapsed_ms: f64,
) -> GrainPose {
    if is_still {
        return still_pose_of(is_fallen, from, elapsed_ms);
    }
    if is_fallen {
        return falling_pose_of(grain, from, elapsed_ms);
    }
    growing_pose_of(grain, from, elapsed_ms)
}

impl Pour {
    fn at_rest(grains: &[Grain], is_fallen: bool) -> Self {
        let from = grains
            .iter()
            .map(|grain| {
                if is_fallen {
                    return fallen_pose_of(grain);
                }
                IN_PLACE
            })
            .collect();
        Self {
            is_fallen,
            started_at: None,
            from,
        }
    }

    fn poses_at(&self, grains: &[Grain], is_still: bool, now: f64) -> Vec<GrainPose> {
        let Some(started_at) = self.started_at else {
            return self.from.clone();
        };
        let elapsed_ms = now - started_at;
        let pairs = grains.iter().zip(&self.from);
        pairs
            .map(|(grain, from)| pose_of(grain, *from, self.is_fallen, is_still, elapsed_ms))
            .collect()
    }
}

fn length_of(grain: &Grain, is_fallen: bool) -> f64 {
    if is_fallen {
        return grain.pour_delay_ms + grain.fall_ms;
    }
    grain.grow_delay_ms + GROW_MS
}

fn paint_grain(
    grain: &Grain,
    pose: GrainPose,
    color: Hsla,
    area: Bounds<Pixels>,
    window: &mut Window,
) {
    let is_unseen = pose.opacity <= 0.0 || pose.scale <= 0.0;
    if is_unseen {
        return;
    }
    let cell = f64::from(area.size.width) / f64::from(GRID);
    let middle_x = (f64::from(grain.col) + pose.across + 0.5) * cell;
    let middle_y = (f64::from(grain.row) + pose.down + 0.5) * cell;
    let side = cell * pose.scale;
    let half = side / 2.0;
    let left = area.left() + px((middle_x - half) as f32);
    let top = area.top() + px((middle_y - half) as f32);
    let side = px(side as f32);
    let place = Bounds::new(point(left, top), size(side, side));
    let ink = color.opacity(pose.opacity as f32);
    let corner = side * ROUNDNESS as f32;
    window.paint_quad(fill(place, ink).corner_radii(corner));
}

pub struct ScanCells {
    key: Key,
    grains: Vec<Grain>,
    is_fallen: bool,
    is_still: bool,
}

component!(ScanCells);

#[allow(dead_code)]
impl ScanCells {
    #[track_caller]
    pub fn new(grains: Vec<Grain>) -> Self {
        Self {
            key: Key::here(),
            grains,
            is_fallen: false,
            is_still: false,
        }
    }

    pub fn is_fallen(mut self, is_fallen: bool) -> Self {
        self.is_fallen = is_fallen;
        self
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }
}

impl RenderOnce for ScanCells {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            grains,
            is_fallen,
            is_still,
            ..
        } = self;

        let pour = use_hook(window, cx, || {
            CopyValue::new(Pour::at_rest(&grains, is_fallen))
        });
        let now = now_ms();
        let mut last = pour.peek().clone();
        let has_other_code = last.from.len() != grains.len();
        if has_other_code {
            last = Pour::at_rest(&grains, is_fallen);
        }
        let has_turned = last.is_fallen != is_fallen;
        if has_turned {
            last = Pour {
                is_fallen,
                started_at: Some(now),
                from: last.poses_at(&grains, is_still, now),
            };
        }
        let poses = last.poses_at(&grains, is_still, now);
        let mut ends_at = 0.0;
        if let Some(started_at) = last.started_at {
            let lengths = grains.iter().map(|grain| length_of(grain, is_fallen));
            ends_at = started_at + lengths.fold(STILL_FADE_MS, f64::max);
        }
        if now < ends_at {
            window.request_animation_frame();
        }
        pour.set(last);
        canvas(
            |_, _, _| (),
            move |area, (), window, _| {
                let color = theme().foreground;
                for (grain, pose) in grains.iter().zip(&poses) {
                    paint_grain(grain, *pose, color, area, window);
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

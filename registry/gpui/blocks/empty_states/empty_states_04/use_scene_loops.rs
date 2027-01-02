use ndekoui_gpui::prelude::*;

/// Slow at both ends, as `ease-in-out` is.
const LOOP_CURVE: Curve = Curve::Bezier(0.42, 0.0, 0.58, 1.0);

/// A part of a scene that moves without end. The parts of a scene start one after another.
#[derive(Clone, Copy)]
pub struct SceneLoop {
    pub pose: fn(f32) -> Pose,
    pub ms: u64,
    pub stagger: u64,
    /// The opacity of the part when it does not move.
    pub resting_opacity: f32,
}

/// How the scene plays: not at all when motion is reduced, held when it cannot be seen.
#[derive(Clone, Copy, PartialEq)]
pub struct ScenePlay {
    is_playing: bool,
    is_still: bool,
}

impl ScenePlay {
    pub fn new(is_playing: bool, cx: &App) -> Self {
        Self {
            is_playing,
            is_still: prefers_reduced_motion(cx),
        }
    }

    pub fn look(self, scene_loop: SceneLoop, index: usize) -> Look {
        if self.is_still {
            return Look::new().opacity(scene_loop.resting_opacity);
        }
        let animation = Animation::Custom(Keyframes {
            ms: scene_loop.ms,
            is_endless: true,
            curve: LOOP_CURVE,
            pose: scene_loop.pose,
        });
        let delay = index as u64 * scene_loop.stagger;
        let look = Look::new().animate(animation).animation_delay(delay);
        if self.is_playing {
            return look;
        }
        look.animation_paused()
    }
}

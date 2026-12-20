//! A number that follows a prop on a spring, frame by frame, as motion's
//! `useSpring`.

use dioxus::prelude::*;
use ndekoui_core::motion::{SpringOptions, SpringValue};

use crate::time::{Frames, now_ms};

/// The number, its spring, and whether it follows the page's frames.
#[derive(Clone, Copy)]
struct Follower {
    value: Signal<f64>,
    spring: CopyValue<SpringValue>,
    is_playing: CopyValue<bool>,
}

impl Follower {
    fn aim(self, target: f64) {
        let mut spring = self.spring;
        spring.write().aim(target, now_ms());
        let is_moving = spring.peek().is_moving();
        let is_playing = *self.is_playing.peek();
        let needs_frames = is_moving && !is_playing;
        if needs_frames {
            let mut playing = self.is_playing;
            playing.set(true);
            spawn(self.play());
        }
    }

    fn jump(self, target: f64) {
        let mut spring = self.spring;
        spring.write().jump(target);
        self.show(target);
    }

    /// Draws the component again only when the number changes.
    fn show(self, next: f64) {
        let mut value = self.value;
        let is_same = *value.peek() == next;
        if !is_same {
            value.set(next);
        }
    }

    /// Moves the number at each frame until its spring rests. The task goes
    /// with its component.
    async fn play(self) {
        let mut frames = Frames::start();
        let mut spring = self.spring;
        while frames.next().await.is_some() {
            spring.write().tick(now_ms());
            let current = spring.peek().current();
            self.show(current);
            let is_moving = spring.peek().is_moving();
            if !is_moving {
                break;
            }
        }
        let mut playing = self.is_playing;
        playing.set(false);
    }
}

/// The number that follows `target` on the spring of `options`. It starts
/// at the first target, on the server too, and jumps to each new one under
/// reduced motion. Call it on every render.
pub fn use_spring_value(
    target: f64,
    options: SpringOptions,
    should_reduce_motion: bool,
) -> Signal<f64> {
    let value = use_signal(|| target);
    let spring = use_hook(|| CopyValue::new(SpringValue::new(target, options)));
    let is_playing = use_hook(|| CopyValue::new(false));
    let follower = Follower {
        value,
        spring,
        is_playing,
    };
    let dependencies = (&target, &should_reduce_motion);
    let follow = use_reactive(dependencies, move |(next, reduce)| {
        if reduce {
            follower.jump(next);
            return;
        }
        follower.aim(next);
    });
    // Effects run once the page has the render, and never on the server.
    use_effect(follow);
    value
}

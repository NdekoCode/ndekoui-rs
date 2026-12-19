//! The page's frames, for what follows the screen's own pace.

use leptos::prelude::*;
use ndekoui_leptos::time::now_ms;

#[derive(Clone, Copy)]
struct FrameLoop {
    request: StoredValue<Option<AnimationFrameRequestHandle>>,
    on_frame: Callback<f64>,
}

impl FrameLoop {
    fn ask(self, last_ms: f64) {
        let draw = move || {
            let now = now_ms();
            self.on_frame.run(now - last_ms);
            self.ask(now);
        };
        let request = request_animation_frame_with_handle(draw).ok();
        self.request.set_value(request);
    }

    fn stop(self) {
        let request = self.request.try_get_value().flatten();
        if let Some(request) = request {
            request.cancel();
        }
    }
}

/// Runs `on_frame` at each frame while `is_running` holds, with the
/// milliseconds since the last one. No frame is asked for the rest of the
/// time.
pub fn use_frames(is_running: Signal<bool>, on_frame: Callback<f64>) {
    let frames = FrameLoop {
        request: StoredValue::new(None),
        on_frame,
    };
    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        frames.ask(now_ms());
        on_cleanup(move || frames.stop());
    });
}

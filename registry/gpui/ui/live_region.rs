use ndekoui_gpui::control::nothing;
use ndekoui_gpui::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use ndekoui_gpui::prelude::*;

/// Has a screen reader say its message each time the message changes. It shows nothing.
pub struct LiveRegion {
    key: Key,
    message: SharedString,
}

component!(LiveRegion);

impl LiveRegion {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            message: SharedString::default(),
        }
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }
}

impl RenderOnce for LiveRegion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first = self.message.clone();
        let said = use_hook(window, cx, || CopyValue::new(first));
        use_reactive_effect(window, cx, self.message, move |message| {
            let is_new = *said.peek() != message;
            said.set(message.clone());
            let is_spoken = is_new && !message.is_empty();
            if is_spoken {
                announce(&message, Politeness::Polite, DEFAULT_TIMEOUT_MS);
            }
        });
        nothing()
    }
}

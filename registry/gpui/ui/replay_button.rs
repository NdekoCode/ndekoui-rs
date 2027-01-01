use ndekoui_gpui::control::nothing;
use ndekoui_gpui::icons::RotateCcwIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const LABEL: &str = "Replay the run";

pub struct ReplayButton {
    key: Key,
    is_shown: bool,
    on_replay: Option<EventHandler>,
    label: SharedString,
}

component!(ReplayButton);
ndekoui_gpui::default_new!(ReplayButton);

impl ReplayButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            on_replay: None,
            label: LABEL.into(),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Some(EventHandler::new(on_replay));
        self
    }

    #[allow(dead_code, reason = "a project may keep the default words")]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for ReplayButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let motion = rise_presence_of(should_reduce_motion);
        let presence = use_presence(window, cx, self.is_shown, motion);
        if !presence.is_mounted() {
            return nothing();
        }
        let on_replay = self.on_replay;
        let button = Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .look(Look::new().text_color(theme().muted_foreground))
            .on_click(move |_| {
                if let Some(on_replay) = &on_replay {
                    on_replay.call(());
                }
            })
            .child(RotateCcwIcon::new())
            .child(self.label);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(button)
            .child(presence.probe())
            .into_any_element()
    }
}

use gpui::Role;
use ndekoui_gpui::icons::{CircleCheckIcon, CircleXIcon, HandIcon, LoaderIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::chat_motion::Swap;

fn call_status_mark() -> Look {
    Look::new().flex().size_4().flex_shrink_0()
}

pub const fn call_status_word_of(status: CallStatus) -> &'static str {
    match status {
        CallStatus::Queued => "Queued",
        CallStatus::Running => "Running",
        CallStatus::Waiting => "Waiting on you",
        CallStatus::Done => "Done",
        CallStatus::Failed => "Failed",
    }
}

fn queued_dot() -> AnyElement {
    let ink = theme().muted_foreground.opacity(0.5);
    let dot = Look::new().size_1p5().rounded_full().bg(ink);
    div()
        .flex()
        .size_4()
        .items_center()
        .justify_center()
        .child(div().look(dot))
        .into_any_element()
}

fn glyph_of(status: CallStatus) -> AnyElement {
    let theme = theme();
    let sized = Look::new().size_4();
    let icon = match status {
        CallStatus::Queued => return queued_dot(),
        CallStatus::Running => {
            let turning = sized
                .text_color(theme.muted_foreground)
                .animate(Animation::Spin);
            LoaderIcon::new().look(turning)
        }
        CallStatus::Waiting => HandIcon::new().look(sized.text_color(theme.warning_foreground)),
        CallStatus::Done => CircleCheckIcon::new().look(sized.text_color(theme.success_foreground)),
        CallStatus::Failed => CircleXIcon::new().look(sized.text_color(theme.destructive_ink)),
    };
    icon.into_any_element()
}

pub struct CallStatusMark {
    key: Key,
    status: CallStatus,
    look: Look,
}

component!(CallStatusMark);
ndekoui_gpui::default_new!(CallStatusMark);

impl CallStatusMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            status: CallStatus::default(),
            look: Look::new(),
        }
    }

    pub fn status(mut self, status: CallStatus) -> Self {
        self.status = status;
        self
    }

    #[allow(dead_code, reason = "a project may keep the look as it is")]
    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CallStatusMark {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let status = self.status;
        let glyph = Swap::new()
            .swap_key(status.name())
            .look(Look::new().size_4())
            .content(move || glyph_of(status));
        div()
            .id("call-status")
            .look(cn([call_status_mark(), self.look]))
            .role(Role::Image)
            .aria_label(call_status_word_of(status))
            .child(glyph)
    }
}

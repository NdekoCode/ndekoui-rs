use ndekoui_gpui::icons::{CheckIcon, LoaderIcon, SendIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::Button;
use crate::components::ui::chat_motion::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitPhase {
    Idle,
    Sending,
    Sent,
}

impl SubmitPhase {
    fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Sending => "sending",
            Self::Sent => "sent",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Idle => "Send",
            Self::Sending => "Sending",
            Self::Sent => "Sent",
        }
    }
}

struct PhaseIcon {
    key: Key,
    phase: SubmitPhase,
}

component!(PhaseIcon);

impl PhaseIcon {
    #[track_caller]
    pub fn new(phase: SubmitPhase) -> Self {
        Self {
            key: Key::here(),
            phase,
        }
    }
}

impl RenderOnce for PhaseIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { phase, .. } = self;

        match phase {
            SubmitPhase::Sending => LoaderIcon::new()
                .look(Look::new().animate(Animation::Spin))
                .into_any_element(),
            SubmitPhase::Sent => CheckIcon::new().into_any_element(),
            SubmitPhase::Idle => SendIcon::new().into_any_element(),
        }
    }
}

pub struct SubmitButton {
    key: Key,
    phase: SubmitPhase,
    can_send: bool,
    on_send: EventHandler<()>,
}

component!(SubmitButton);

#[allow(dead_code)]
impl SubmitButton {
    #[track_caller]
    pub fn new(phase: SubmitPhase) -> Self {
        Self {
            key: Key::here(),
            phase,
            can_send: false,
            on_send: Callback::new(|_| {}),
        }
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }
}

impl RenderOnce for SubmitButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            phase,
            can_send,
            on_send,
            ..
        } = self;

        let is_idle = phase == SubmitPhase::Idle;
        let cannot_send = !can_send;
        let is_disabled = is_idle && cannot_send;
        let label = phase.label();
        let send = move |_| {
            if is_idle {
                on_send.call(());
            }
        };
        Button::new()
            .look(Look::new().px_3())
            .r#type("button")
            .on_click(send)
            .disabled(is_disabled)
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .content_look(Look::new().flex().items_center())
                    .child(Swap::new().swap_key(phase.key()).content(move || {
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(PhaseIcon::new(phase))
                            .child(label)
                    })),
            )
    }
}

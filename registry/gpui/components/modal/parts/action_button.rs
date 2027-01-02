use std::borrow::Cow;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::motion::SwapKind;
use super::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionState {
    Idle,
    Working,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionLabels {
    pub idle: Cow<'static, str>,
    pub working: Cow<'static, str>,
    pub done: Cow<'static, str>,
}

const WORKING_MS: u64 = 800;

const DONE_MS: u64 = 1600;

pub fn key_of(state: ActionState) -> &'static str {
    match state {
        ActionState::Idle => "idle",
        ActionState::Working => "working",
        ActionState::Done => "done",
    }
}

fn label_of(labels: &ActionLabels, state: ActionState) -> String {
    let label = match state {
        ActionState::Idle => &labels.idle,
        ActionState::Working => &labels.working,
        ActionState::Done => &labels.done,
    };
    label.to_string()
}

fn stop(timer: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(task) = running {
        task.cancel();
    }
}

async fn play_action(
    state: Signal<ActionState>,
    timer: CopyValue<Option<Task>>,
    commit: impl FnOnce(),
) {
    wait_ms(WORKING_MS).await;
    commit();
    state.set(ActionState::Done);
    wait_ms(DONE_MS).await;
    timer.set(None);
    state.set(ActionState::Idle);
}

#[derive(Clone, Copy, PartialEq)]
pub struct TimedAction {
    state: Signal<ActionState>,
    timer: CopyValue<Option<Task>>,
}

impl TimedAction {
    pub fn state(&self) -> ActionState {
        (self.state)()
    }

    pub fn is_busy(&self) -> bool {
        self.state() != ActionState::Idle
    }

    pub fn run(&self, commit: impl FnOnce() + 'static) {
        let state = self.state;
        let timer = self.timer;
        let is_idle = *state.peek() == ActionState::Idle;
        if !is_idle {
            return;
        }
        state.set(ActionState::Working);
        let task = spawn(play_action(state, timer, commit));
        timer.set(Some(task));
    }
}

#[track_caller]
pub fn use_timed_action(window: &mut Window, cx: &mut App) -> TimedAction {
    let state = use_signal(window, cx, || ActionState::Idle);
    let timer = use_hook(window, cx, || CopyValue::new(None::<Task>));
    use_drop(window, cx, {
        let timer = timer.clone();
        move || stop(timer)
    });
    TimedAction { state, timer }
}

fn icon_of(state: ActionState, idle_icon: Option<Drawing>) -> AnyElement {
    match state {
        ActionState::Working => LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        ActionState::Done => CheckIcon::new().into_any_element(),
        ActionState::Idle => idle_icon.unwrap_or_default().into_any_element(),
    }
}

pub struct ActionButton {
    key: Key,
    state: ActionState,
    labels: ActionLabels,
    idle_icon: Option<Drawing>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    r#type: Option<String>,
    look: Option<Look>,
    onclick: Option<EventHandler<ClickEvent>>,
}

component!(ActionButton);

#[allow(dead_code)]
impl ActionButton {
    #[track_caller]
    pub fn new(state: ActionState, labels: ActionLabels) -> Self {
        Self {
            key: Key::here(),
            state,
            labels,
            idle_icon: None,
            variant: Default::default(),
            size: Default::default(),
            disabled: false,
            r#type: None,
            look: None,
            onclick: None,
        }
    }

    pub fn idle_icon(mut self, idle_icon: impl Fn() -> AnyElement + 'static) -> Self {
        self.idle_icon = Some(Drawing::new(idle_icon));
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn r#type(mut self, r#type: impl Into<String>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.onclick = Some(Callback::new(on_click));
        self
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            labels,
            idle_icon,
            variant,
            size,
            disabled,
            r#type,
            look,
            onclick,
            ..
        } = self;

        let has_idle_icon = idle_icon.is_some();
        let is_idle = state == ActionState::Idle;
        let has_icon = !is_idle || has_idle_icon;
        let icon = Drawing::new({
            let state = state.clone();
            move || icon_of(state, idle_icon.clone())
        });
        let icon_key = key_of(state);
        let label = label_of(&labels, state);
        let is_working = state == ActionState::Working;
        let is_done = state == ActionState::Done;
        let caller_looks = look.unwrap_or_default();
        let click = move |event: ClickEvent| {
            if let Some(onclick) = onclick.clone() {
                onclick.call(event);
            }
        };
        let status = div()
            .look(Look::new().sr_only())
            .role(Role::Status)
            .when(is_done, |parent| parent.child(labels.done.clone()));
        Button::new()
            .look(caller_looks)
            .variant(variant)
            .size(size)
            .disabled(disabled)
            .when_some(r#type, |parent, r#type| parent.r#type(r#type))
            .on_click(click)
            .aria_busy(is_working)
            .when(has_icon, |parent| {
                parent.child(Swap::new().swap_key(icon_key).content(move || icon.clone()))
            })
            .child(
                AnimatedSize::new()
                    .axis(SizeAxis::Width)
                    .r#as(AnimatedSizeAs::Span)
                    .child(
                        Swap::new()
                            .swap_key(label.clone())
                            .kind(SwapKind::Label)
                            .content(move || label.clone()),
                    ),
            )
            .child(status)
    }
}

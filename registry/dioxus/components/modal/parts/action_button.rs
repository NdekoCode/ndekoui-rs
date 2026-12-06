use std::borrow::Cow;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_dioxus::time::wait_ms;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::motion::SwapKind;
use super::swap::Swap;

/// Where an action that takes a moment stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionState {
    Idle,
    Working,
    Done,
}

/// The label a button shows in each state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionLabels {
    pub idle: Cow<'static, str>,
    pub working: Cow<'static, str>,
    pub done: Cow<'static, str>,
}

const WORKING_MS: u64 = 800;

const DONE_MS: u64 = 1600;

/// The state as a key, so a swap follows it.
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

fn stop(mut timer: CopyValue<Option<Task>>) {
    let running = timer.take();
    if let Some(task) = running {
        task.cancel();
    }
}

/// Works for `WORKING_MS`, commits the change, stays done for `DONE_MS`,
/// then is ready again.
async fn play_action(
    mut state: Signal<ActionState>,
    mut timer: CopyValue<Option<Task>>,
    commit: impl FnOnce(),
) {
    wait_ms(WORKING_MS).await;
    commit();
    state.set(ActionState::Done);
    wait_ms(DONE_MS).await;
    timer.set(None);
    state.set(ActionState::Idle);
}

/// The life of an action that takes a moment: working, then done for a
/// beat, then ready again. The change is committed when the work ends.
#[derive(Clone, Copy, PartialEq)]
pub struct TimedAction {
    state: Signal<ActionState>,
    timer: CopyValue<Option<Task>>,
}

impl TimedAction {
    pub fn state(&self) -> ActionState {
        (self.state)()
    }

    /// Whether the action is working or just done.
    pub fn is_busy(&self) -> bool {
        self.state() != ActionState::Idle
    }

    /// Starts the action, unless it is already under way: `commit` runs
    /// once the work ends.
    pub fn run(&self, commit: impl FnOnce() + 'static) {
        let mut state = self.state;
        let mut timer = self.timer;
        let is_idle = *state.peek() == ActionState::Idle;
        if !is_idle {
            return;
        }
        state.set(ActionState::Working);
        let task = spawn(play_action(state, timer, commit));
        timer.set(Some(task));
    }
}

/// An action that takes a moment, its timer stopped with its component.
pub fn use_timed_action() -> TimedAction {
    let state = use_signal(|| ActionState::Idle);
    let timer = use_hook(|| CopyValue::new(None::<Task>));
    use_drop(move || stop(timer));
    TimedAction { state, timer }
}

fn icon_of(state: ActionState, idle_icon: Option<Element>) -> Element {
    match state {
        ActionState::Working => rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        },
        ActionState::Done => rsx! {
            CheckIcon {}
        },
        ActionState::Idle => rsx! {
            {idle_icon}
        },
    }
}

/// One button that becomes its next state: its icon swaps, its label
/// crossfades and its width follows the new label.
#[component]
pub fn ActionButton(
    state: ActionState,
    labels: ActionLabels,
    idle_icon: Option<Element>,
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] disabled: bool,
    #[props(into)] r#type: Option<String>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let has_idle_icon = idle_icon.is_some();
    let is_idle = state == ActionState::Idle;
    let has_icon = !is_idle || has_idle_icon;
    let icon = icon_of(state, idle_icon);
    let icon_key = key_of(state);
    let label = label_of(&labels, state);
    let is_working = state == ActionState::Working;
    let is_done = state == ActionState::Done;
    let busy = is_working.to_string();
    let caller_classes = class.unwrap_or_default();
    let click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event);
        }
    };
    rsx! {
        Button {
            variant,
            size,
            disabled,
            r#type,
            class: caller_classes,
            onclick: click,
            aria_busy: busy,
            if has_icon {
                Swap { swap_key: icon_key, {icon} }
            }
            AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                Swap { swap_key: label.clone(), kind: SwapKind::Label, "{label}" }
            }
        }
        span { class: "sr-only", role: "status",
            if is_done {
                "{labels.done}"
            }
        }
    }
}

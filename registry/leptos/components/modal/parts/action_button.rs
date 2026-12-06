use std::borrow::Cow;
use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon};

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

fn clear_timer(timer: StoredValue<Option<TimeoutHandle>>) {
    let running = timer.try_update_value(Option::take).flatten();
    if let Some(handle) = running {
        handle.clear();
    }
}

/// The life of an action that takes a moment: working, then done for a
/// beat, then ready again. The change is committed when the work ends.
#[derive(Clone, Copy)]
pub struct TimedAction {
    state: RwSignal<ActionState>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

impl TimedAction {
    pub fn state(&self) -> Signal<ActionState> {
        self.state.into()
    }

    /// Whether the action is working or just done.
    pub fn is_busy(&self) -> bool {
        self.state.get() != ActionState::Idle
    }

    /// Starts the action, unless it is already under way: `commit` runs
    /// once the work ends.
    pub fn run(&self, commit: impl FnOnce() + 'static) {
        let state = self.state;
        let timer = self.timer;
        let is_idle = state.get_untracked() == ActionState::Idle;
        if !is_idle {
            return;
        }
        state.set(ActionState::Working);
        let rest = move || {
            timer.try_set_value(None);
            state.try_set(ActionState::Idle);
        };
        let finish = move || {
            commit();
            state.try_set(ActionState::Done);
            let done_delay = Duration::from_millis(DONE_MS);
            let resting = set_timeout_with_handle(rest, done_delay).ok();
            timer.try_set_value(resting);
        };
        let working_delay = Duration::from_millis(WORKING_MS);
        let working = set_timeout_with_handle(finish, working_delay).ok();
        timer.try_set_value(working);
    }
}

/// An action that takes a moment, its timers cleared with its owner.
pub fn use_timed_action() -> TimedAction {
    let state = RwSignal::new(ActionState::Idle);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || clear_timer(timer));
    TimedAction { state, timer }
}

fn icon_of(state: ActionState, idle_icon: StoredValue<Option<ViewFn>>) -> AnyView {
    match state {
        ActionState::Working => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        ActionState::Done => view! { <CheckIcon /> }.into_any(),
        ActionState::Idle => {
            let drawn = idle_icon.with_value(|icon| icon.as_ref().map(ViewFn::run));
            drawn.into_any()
        }
    }
}

/// One button that becomes its next state: its icon swaps, its label
/// crossfades and its width follows the new label.
#[component]
pub fn ActionButton(
    #[prop(into)] state: Signal<ActionState>,
    #[prop(into)] labels: Signal<ActionLabels>,
    #[prop(optional, into)] idle_icon: Option<ViewFn>,
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] r#type: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
) -> impl IntoView {
    let has_idle_icon = idle_icon.is_some();
    let idle_icon = StoredValue::new(idle_icon);
    let has_icon = move || {
        let is_idle = state.get() == ActionState::Idle;
        !is_idle || has_idle_icon
    };
    let icon_key = Signal::derive(move || key_of(state.get()).to_string());
    let draw_icon = move || icon_of(state.get(), idle_icon);
    let label = Signal::derive(move || {
        let current_state = state.get();
        labels.with(|labels| label_of(labels, current_state))
    });
    let is_working = move || {
        let working = state.get() == ActionState::Working;
        working.to_string()
    };
    let done_label = move || {
        let is_done = state.get() == ActionState::Done;
        let done = labels.with(|labels| labels.done.to_string());
        is_done.then_some(done)
    };
    let click = move |event: ev::MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.run(event);
        }
    };
    view! {
        <Button
            variant=variant
            size=size
            disabled=disabled
            r#type=r#type
            class=class
            on_click=click
            attr:aria-busy=is_working
        >
            <Show when=has_icon>
                <Swap swap_key=icon_key>{draw_icon}</Swap>
            </Show>
            <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                <Swap swap_key=label kind=SwapKind::Label>
                    {move || label.get()}
                </Swap>
            </AnimatedSize>
        </Button>
        <span class="sr-only" role="status">
            {done_label}
        </span>
    }
}

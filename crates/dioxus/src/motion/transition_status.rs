//! Base UI's transition status for Dioxus: an element that a condition
//! shows, which enters with `data-starting-style` and leaves with
//! `data-ending-style`, so its CSS transitions play, as Base UI's
//! `useTransitionStatus` and `useOpenChangeComplete` give them to a checkbox
//! indicator, a field error, a collapsible panel or a popup.
//!
//! ```ignore
//! let transition = use_transition_status(is_checked);
//! rsx! {
//!     if transition.is_mounted() {
//!         span {
//!             "data-starting-style": transition.starting_style(),
//!             "data-ending-style": transition.ending_style(),
//!             "data-ndekoui-transition": transition.mark(),
//!             onmounted: move |_| transition.on_mounted(),
//!         }
//!     }
//! }
//! ```
//!
//! `use_transition_status` takes the element out of the page once its exit
//! animations have finished. A part that decides this itself, such as a
//! collapsible panel or a popup, calls `use_transition_status_with` with Base
//! UI's options, learns when an entry or an exit is over from
//! `use_open_change_complete`, and takes the element out with `set_mounted`.
//!
//! An element shown when the part is created draws at rest, unless the part
//! asks for its entry. Shown later, it draws its starting look for the frame
//! it first appears in and drops it in a task posted after the next frame,
//! as React renders the state Base UI sets in `requestAnimationFrame`, or at
//! once on a discrete state change before that task, such as a field taking
//! focus in that frame.
//! Hidden, it takes its ending look, at once or a frame late. A script finds
//! the element by its mark and answers once its finite animations have
//! finished: a script keeps the time, since Dioxus desktop and mobile run
//! Rust outside the webview.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::transition_status::{TransitionOptions, TransitionState, TransitionStatus};

/// Where the script takes the mark of the element.
const MARK_SLOT: &str = "__MARK__";

/// Where the script takes whether the change shows the element.
const OPEN_SLOT: &str = "__OPEN__";

/// Answers in a task posted after the frame callback has run, or earlier
/// when `RENDER_DEFERRED_STEPS` runs, as React renders the state Base UI sets
/// in `requestAnimationFrame`. Shown (`__OPEN__` is `true`), the element
/// marked `__MARK__` drops its starting look in that task before the script
/// answers: the answer reaches the state only after the page has drawn, and
/// the state catches up. Hidden, the state takes its ending look from the
/// answer.
const WAIT_FOR_FRAME: &str = r#"
await new Promise((resolve) => requestAnimationFrame(() => {
  const step = () => {
    const element = document.querySelector(`[data-ndekoui-transition="__MARK__"]`);
    const isEntry = __OPEN__;
    const drops = isEntry && element;
    if (drops) {
      element.removeAttribute("data-starting-style");
    }
    resolve();
  };
  globalThis.__ndekouiDeferredSteps ??= [];
  globalThis.__ndekouiRenderDeferredSteps ??= () => {
    const waiting = globalThis.__ndekouiDeferredSteps.splice(0);
    for (const next of waiting) {
      next();
    }
  };
  const steps = globalThis.__ndekouiDeferredSteps;
  steps.push(step);
  const isFirst = steps.length === 1;
  if (isFirst) {
    const channel = new MessageChannel();
    channel.port1.onmessage = globalThis.__ndekouiRenderDeferredSteps;
    channel.port2.postMessage(null);
  }
}));
return true;
"#;

/// Runs at once every step `WAIT_FOR_FRAME` keeps for its task.
const RENDER_DEFERRED_STEPS: &str = r#"
globalThis.__ndekouiRenderDeferredSteps?.();
return true;
"#;

/// Answers whether the element marked `__MARK__` is in the page, once it has
/// finished the animations a change starts, a frame after the change, as
/// Base UI's `useAnimationsFinished` waits: shown with its starting look
/// (`__OPEN__` is `true`), it first waits for that look to go. An animation
/// cancelled because the style changed again may have been replaced, so the
/// wait starts over while one still runs.
const WAIT_FOR_OPEN_CHANGE: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
const element = document.querySelector(`[data-ndekoui-transition="__MARK__"]`);
if (!element) {
  return false;
}
if (typeof element.getAnimations !== "function") {
  return true;
}
const startingStyle = "data-starting-style";
if (__OPEN__ && element.hasAttribute(startingStyle)) {
  await new Promise((resolve) => {
    const observer = new MutationObserver(() => {
      if (!element.hasAttribute(startingStyle)) {
        observer.disconnect();
        resolve();
      }
    });
    observer.observe(element, { attributes: true, attributeFilter: [startingStyle] });
  });
}
const finite = () => element.getAnimations().filter((animation) => {
  const timing = animation.effect?.getTiming();
  return timing?.duration !== Infinity && timing?.iterations !== Infinity;
});
for (;;) {
  try {
    await Promise.all(finite().map((animation) => animation.finished));
    return true;
  } catch {
    const stillRuns = finite().some((animation) => animation.pending || animation.playState !== "finished");
    if (!stillRuns) {
      return true;
    }
  }
}
"#;

/// The number of the next transition status, for its mark.
static NEXT_TRANSITION: AtomicU64 = AtomicU64::new(0);

/// The entry and exit of one element that a condition shows.
#[derive(Clone, Copy)]
pub struct TransitionPresence {
    state: Signal<TransitionState>,
    /// Whether the element is shown, as the part last rendered it.
    open: CopyValue<bool>,
    /// How many times the element has mounted: its mark comes with the
    /// first, and each new element starts a wait for the end of its entry
    /// over.
    mounts: Signal<u64>,
    /// The frame wait under way.
    running: CopyValue<Option<Task>>,
    /// The number its element's `data-ndekoui-transition` mark carries.
    number: u64,
}

impl TransitionPresence {
    /// Whether the element is in the page: while it is shown, and while it
    /// leaves. Draw the element under an `if` that reads it.
    pub fn is_mounted(&self) -> bool {
        let state = *self.state.read();
        state.is_mounted()
    }

    /// The step of its entry or exit, if one is under way, or `Idle` at rest
    /// for a part that asks for that step.
    pub fn status(&self) -> Option<TransitionStatus> {
        let state = *self.state.read();
        state.status()
    }

    /// The value of the element's `data-starting-style`.
    pub fn starting_style(&self) -> Option<&'static str> {
        let state = *self.state.read();
        state.starting_style()
    }

    /// The value of the element's `data-ending-style`.
    pub fn ending_style(&self) -> Option<&'static str> {
        let state = *self.state.read();
        state.ending_style()
    }

    /// The value of the element's `data-ndekoui-transition` attribute: write
    /// `"data-ndekoui-transition": transition.mark()` on the element, so the
    /// part finds its animations in the page. It comes once the element has
    /// mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let mounts = *self.mounts.read();
        let has_mounted = mounts > 0;
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Call it from the element's `onmounted`.
    pub fn on_mounted(&self) {
        let mut mounts = self.mounts;
        let current = *mounts.peek();
        let next = current + 1;
        mounts.set(next);
    }

    /// Puts the element in the page or takes it out, as Base UI's
    /// `setMounted`: a part made with `use_transition_status_with` takes it
    /// out once its exit is over. Taken out while shown, it comes back with
    /// its starting look; put in as it shows, it draws at rest.
    pub fn set_mounted(&self, mounted: bool) {
        let is_open = *self.open.peek();
        let current = *self.state.peek();
        let next = current.mounted_set(is_open, mounted);
        let has_changed = next != current;
        if has_changed {
            self.settle(next, is_open);
        }
    }

    /// Moves the state when the element is shown or hidden, then waits for
    /// the frame that moves its step on.
    fn follow(self, is_open: bool) {
        let current = *self.state.peek();
        let next = current.toggled(is_open);
        self.settle(next, is_open);
    }

    /// Takes a hidden element out of the page once its exit is over.
    fn finish_exit(self) {
        let is_open = *self.open.peek();
        let current = *self.state.peek();
        let next = current.animations_finished(is_open);
        let has_changed = next != current;
        if has_changed {
            self.settle(next, is_open);
        }
    }

    /// Takes the next state, then waits for the frame that moves its step
    /// on, in place of any earlier wait.
    fn settle(self, next: TransitionState, is_open: bool) {
        let current = *self.state.peek();
        let has_changed = next != current;
        if has_changed {
            let mut state = self.state;
            state.set(next);
        }
        cancel(self.running);
        let waits_for_frame = next.waits_for_frame(is_open);
        if waits_for_frame {
            let task = spawn(self.wait_for_frame(is_open));
            keep(self.running, task);
        }
    }

    /// Moves the step on after the frame. The next state never waits for
    /// another frame.
    async fn wait_for_frame(self, is_open: bool) {
        let mark = self.number.to_string();
        let open = is_open.to_string();
        let marked = WAIT_FOR_FRAME.replace(MARK_SLOT, &mark);
        let script = marked.replace(OPEN_SLOT, &open);
        let waiting = document::eval(&script);
        let _ = waiting.join::<bool>().await;
        let current = *self.state.peek();
        let next = current.frame_drawn(is_open);
        let mut state = self.state;
        state.set(next);
    }
}

/// Moves on at once every step waiting for its task, as React renders
/// the pending state together with a discrete update: call it when a focus
/// or another discrete event changes a part's state, as Base UI's field
/// `setFocused` does.
pub(crate) fn render_deferred_steps() {
    let _ = document::eval(RENDER_DEFERRED_STEPS);
}

/// Follows an element that `is_open` shows, and takes it out of the page
/// once its exit animations have finished: it draws at rest when shown from
/// the start, enters with its starting look when shown later, and leaves
/// with its ending look once hidden.
pub fn use_transition_status(is_open: bool) -> TransitionPresence {
    let options = TransitionOptions::default();
    let transition = use_transition_status_with(is_open, options);
    let is_hidden = !is_open;
    use_open_change_complete(transition, is_open, is_hidden, move || {
        transition.finish_exit();
    });
    transition
}

/// Follows an element as `use_transition_status` does, and runs
/// `on_complete` with whether it is open once the animations a change of
/// `is_open` starts have finished, as Base UI's `onOpenChangeComplete`.
pub fn use_transition_status_then(
    is_open: bool,
    on_complete: Callback<bool>,
) -> TransitionPresence {
    let options = TransitionOptions::default();
    let transition = use_transition_status_with(is_open, options);
    use_open_change_complete(transition, is_open, true, move || {
        let open = *transition.open.peek();
        if !open {
            transition.finish_exit();
        }
        on_complete.call(open);
    });
    transition
}

/// Follows an element that `is_open` shows, walked with Base UI's
/// `options`, which the part reads once. The element stays in the page
/// until the part takes it out with `set_mounted`, as Base UI's
/// `useTransitionStatus` leaves it.
pub fn use_transition_status_with(is_open: bool, options: TransitionOptions) -> TransitionPresence {
    let number = use_hook(next_transition_number);
    let state = use_signal(|| TransitionState::with_options(is_open, options));
    let mut open = use_hook(|| CopyValue::new(is_open));
    open.set(is_open);
    let mounts = use_signal(|| 0);
    let running = use_hook(|| CopyValue::new(None));
    let transition = TransitionPresence {
        state,
        open,
        mounts,
        running,
        number,
    };
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_open,), move |(is_open,)| {
        transition.follow(is_open);
    });
    use_effect(follow);
    transition
}

/// Runs `on_complete` once the element of `transition` has finished the
/// animations a change of `is_open` starts, while `enabled`, as Base UI's
/// `useOpenChangeComplete`: a frame after the change, or, for an element
/// shown with its starting look, once that look has gone. An element out of
/// the page runs nothing, and a later change, or the end of the part, drops
/// the wait.
pub fn use_open_change_complete(
    transition: TransitionPresence,
    is_open: bool,
    enabled: bool,
    on_complete: impl FnMut() + 'static,
) {
    let mut on_complete = on_complete;
    let completion = use_callback(move |()| on_complete());
    let running = use_hook(|| CopyValue::new(None));
    let mounts = *transition.mounts.read();
    // Effects run once the page has the render, and never on the server. A
    // new element, such as one shown again after it left, starts the wait
    // over.
    let watch = use_reactive(
        (&is_open, &enabled, &mounts),
        move |(is_open, enabled, _mounts)| {
            cancel(running);
            if !enabled {
                return;
            }
            let waiting = wait_for_open_change(transition.number, is_open);
            let task = spawn(async move {
                let has_finished = waiting.await;
                if has_finished {
                    completion.call(());
                }
            });
            keep(running, task);
        },
    );
    use_effect(watch);
}

/// Whether the marked element is in the page once it has finished the
/// animations of the change. A renderer without scripts has no animation to
/// wait for.
async fn wait_for_open_change(number: u64, is_open: bool) -> bool {
    let mark = number.to_string();
    let open = is_open.to_string();
    let marked = WAIT_FOR_OPEN_CHANGE.replace(MARK_SLOT, &mark);
    let script = marked.replace(OPEN_SLOT, &open);
    let waiting = document::eval(&script);
    let answer = waiting.join::<bool>().await;
    answer.unwrap_or(true)
}

fn keep(running: CopyValue<Option<Task>>, task: Task) {
    let mut running = running;
    running.set(Some(task));
}

fn cancel(running: CopyValue<Option<Task>>) {
    let mut running = running;
    let started = *running.peek();
    running.set(None);
    if let Some(task) = started {
        task.cancel();
    }
}

fn next_transition_number() -> u64 {
    NEXT_TRANSITION.fetch_add(1, Ordering::Relaxed)
}

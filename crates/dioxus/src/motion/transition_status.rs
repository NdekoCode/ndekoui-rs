use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::transition_status::{TransitionOptions, TransitionState, TransitionStatus};

const MARK_SLOT: &str = "__MARK__";

const OPEN_SLOT: &str = "__OPEN__";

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

const RENDER_DEFERRED_STEPS: &str = r#"
globalThis.__ndekouiRenderDeferredSteps?.();
return true;
"#;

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

static NEXT_TRANSITION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
pub struct TransitionPresence {
    state: Signal<TransitionState>,
    open: CopyValue<bool>,
    mounts: Signal<u64>,
    running: CopyValue<Option<Task>>,
    number: u64,
}

impl TransitionPresence {
    pub fn is_mounted(&self) -> bool {
        let state = *self.state.read();
        state.is_mounted()
    }

    pub fn status(&self) -> Option<TransitionStatus> {
        let state = *self.state.read();
        state.status()
    }

    pub fn starting_style(&self) -> Option<&'static str> {
        let state = *self.state.read();
        state.starting_style()
    }

    pub fn ending_style(&self) -> Option<&'static str> {
        let state = *self.state.read();
        state.ending_style()
    }

    pub fn mark(&self) -> Option<String> {
        let mounts = *self.mounts.read();
        let has_mounted = mounts > 0;
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self) {
        let mut mounts = self.mounts;
        let current = *mounts.peek();
        let next = current + 1;
        mounts.set(next);
    }

    pub fn set_mounted(&self, mounted: bool) {
        let is_open = *self.open.peek();
        let current = *self.state.peek();
        let next = current.mounted_set(is_open, mounted);
        let has_changed = next != current;
        if has_changed {
            self.settle(next, is_open);
        }
    }

    fn follow(self, is_open: bool) {
        let current = *self.state.peek();
        let next = current.toggled(is_open);
        self.settle(next, is_open);
    }

    fn finish_exit(self) {
        let is_open = *self.open.peek();
        let current = *self.state.peek();
        let next = current.animations_finished(is_open);
        let has_changed = next != current;
        if has_changed {
            self.settle(next, is_open);
        }
    }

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

pub(crate) fn render_deferred_steps() {
    let _ = document::eval(RENDER_DEFERRED_STEPS);
}

pub fn use_transition_status(is_open: bool) -> TransitionPresence {
    let options = TransitionOptions::default();
    let transition = use_transition_status_with(is_open, options);
    let is_hidden = !is_open;
    use_open_change_complete(transition, is_open, is_hidden, move || {
        transition.finish_exit();
    });
    transition
}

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
    let follow = use_reactive((&is_open,), move |(is_open,)| {
        transition.follow(is_open);
    });
    use_effect(follow);
    transition
}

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

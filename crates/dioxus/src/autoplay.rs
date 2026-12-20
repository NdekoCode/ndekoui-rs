use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::Task;
use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::autoplay::{AutoplayState, PendingStep, typing_texts};
pub use ndekoui_core::autoplay::{IN_VIEW_AMOUNT, TypingOptions};
use serde::Deserialize;

use crate::motion::use_prefers_reduced_motion;
use crate::time::{now_ms, wait_ms};
use crate::visibility::use_document_visible;

const SCRIPT: &str = include_str!("autoplay.js");
const MARK_SLOT: &str = "__MARK__";
const AMOUNT_SLOT: &str = "__AMOUNT__";
const CLOSE: &str = "close";

static NEXT_PIECE: AtomicU64 = AtomicU64::new(0);

pub type Action = Rc<RefCell<dyn FnMut()>>;

#[derive(Clone)]
pub struct AutoplayStep {
    pub after: f64,
    pub run: Action,
}

impl AutoplayStep {
    pub fn new(after: f64, run: impl FnMut() + 'static) -> Self {
        let run: Action = Rc::new(RefCell::new(run));
        Self { after, run }
    }
}

#[derive(Clone)]
pub struct AutoplayOptions {
    pub loop_after: Option<f64>,
    pub on_reset: Option<Action>,
    pub is_enabled: bool,
}

impl AutoplayOptions {
    pub fn new() -> Self {
        Self {
            loop_after: None,
            on_reset: None,
            is_enabled: true,
        }
    }

    pub fn loop_after(self, milliseconds: f64) -> Self {
        Self {
            loop_after: Some(milliseconds),
            ..self
        }
    }

    pub fn on_reset(self, reset: impl FnMut() + 'static) -> Self {
        let reset: Action = Rc::new(RefCell::new(reset));
        Self {
            on_reset: Some(reset),
            ..self
        }
    }

    pub fn enabled(self, is_enabled: bool) -> Self {
        Self { is_enabled, ..self }
    }
}

impl Default for AutoplayOptions {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct AutoplayGateContext(pub ReadSignal<bool>);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PieceMessage {
    kind: String,
    is_in_view: bool,
}

const TAKE_OVER: &str = "takeOver";

#[derive(Clone, Copy, PartialEq)]
pub struct Autoplay {
    number: u64,
    is_mounted: Signal<bool>,
    in_view: Signal<bool>,
    taken_over: Signal<bool>,
    autoplaying: Memo<bool>,
    player: Player,
    script: CopyValue<Option<Eval>>,
}

impl Autoplay {
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn is_in_view(&self) -> bool {
        (self.in_view)()
    }

    pub fn is_autoplaying(&self) -> bool {
        (self.autoplaying)()
    }

    pub fn take_over(&self) {
        let mut taken_over = self.taken_over;
        taken_over.set(true);
    }

    pub fn restart(&self) {
        let player = self.player;
        let mut pending = player.pending;
        pending.set(None);
        let mut next_index = player.next_index;
        next_index.set(0);
        player.reset();
        let mut taken_over = self.taken_over;
        taken_over.set(false);
        let mut round = player.round;
        round += 1;
    }

    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let mark = self.number.to_string();
        let amount = IN_VIEW_AMOUNT.to_string();
        let marked = SCRIPT.replace(MARK_SLOT, &mark);
        let source = marked.replace(AMOUNT_SLOT, &amount);
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    fn close(self) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(CLOSE);
    }

    fn receive(self, message: PieceMessage) {
        let is_take_over = message.kind == TAKE_OVER;
        if is_take_over {
            set_if_changed(self.taken_over, true);
            return;
        }
        set_if_changed(self.in_view, message.is_in_view);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Player {
    steps: CopyValue<Vec<AutoplayStep>>,
    on_reset: CopyValue<Option<Action>>,
    loop_after: CopyValue<Option<f64>>,
    pending: CopyValue<Option<PendingStep>>,
    next_index: CopyValue<usize>,
    task: CopyValue<Option<Task>>,
    round: Signal<u32>,
}

impl Player {
    async fn wait(self, delay: f64) {
        let saved = *self.pending.peek();
        let remaining = PendingStep::wait_of(saved, delay);
        let now = now_ms();
        let scheduled = PendingStep::scheduled(remaining, now);
        let mut pending = self.pending;
        pending.set(Some(scheduled));
        let milliseconds = whole_milliseconds_of(remaining);
        wait_ms(milliseconds).await;
        pending.set(None);
    }

    async fn play(self) {
        loop {
            let index = *self.next_index.peek();
            let step = self.step_at(index);
            let Some(step) = step else {
                self.finish().await;
                return;
            };
            self.wait(step.after).await;
            let current = self.step_at(index);
            if let Some(current) = current {
                call(&current.run);
            }
            let mut next_index = self.next_index;
            next_index.set(index + 1);
        }
    }

    async fn finish(self) {
        let loop_after = *self.loop_after.peek();
        let Some(loop_after) = loop_after else {
            return;
        };
        self.wait(loop_after).await;
        let mut next_index = self.next_index;
        next_index.set(0);
        self.reset();
        let mut round = self.round;
        round += 1;
    }

    fn reset(self) {
        let on_reset = self.on_reset.peek().clone();
        let Some(on_reset) = on_reset else {
            return;
        };
        call(&on_reset);
    }

    fn step_at(self, index: usize) -> Option<AutoplayStep> {
        let steps = self.steps.peek();
        steps.get(index).cloned()
    }

    fn start(self) {
        self.hold();
        let task = spawn(self.play());
        let mut stored = self.task;
        stored.set(Some(task));
    }

    fn hold(self) {
        let mut stored = self.task;
        let taken = stored.try_write().map(|mut task| task.take());
        let Ok(Some(task)) = taken else {
            return;
        };
        task.cancel();
        let saved = self.pending.try_peek().map(|saved| *saved);
        let Ok(Some(saved)) = saved else {
            return;
        };
        let now = now_ms();
        let held = saved.held_at(now);
        let mut pending = self.pending;
        pending.set(Some(held));
    }
}

fn whole_milliseconds_of(milliseconds: f64) -> u64 {
    let whole = milliseconds.trunc();
    let positive = whole.max(0.0);
    positive as u64
}

pub fn use_autoplay(steps: Vec<AutoplayStep>, options: AutoplayOptions) -> Autoplay {
    let number = use_hook(next_piece_number);
    let is_mounted = use_signal(|| false);
    let in_view = use_signal(|| false);
    let taken_over = use_signal(|| false);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let gate = try_use_context::<AutoplayGateContext>();
    let enabled = use_signal(|| options.is_enabled);
    let follow_enabled = use_reactive((&options.is_enabled,), move |(is_enabled,)| {
        set_if_changed(enabled, is_enabled);
    });
    use_effect(follow_enabled);
    let mut latest_steps = use_hook(|| CopyValue::new(Vec::new()));
    latest_steps.set(steps);
    let mut latest_reset = use_hook(|| CopyValue::new(None));
    latest_reset.set(options.on_reset);
    let mut latest_loop = use_hook(|| CopyValue::new(None));
    latest_loop.set(options.loop_after);
    let player = Player {
        steps: latest_steps,
        on_reset: latest_reset,
        loop_after: latest_loop,
        pending: use_hook(|| CopyValue::new(None)),
        next_index: use_hook(|| CopyValue::new(0)),
        task: use_hook(|| CopyValue::new(None)),
        round: use_signal(|| 0),
    };
    let state = move || {
        let is_gate_open = match gate {
            Some(AutoplayGateContext(is_open)) => is_open(),
            None => true,
        };
        AutoplayState {
            is_enabled: enabled(),
            is_taken_over: taken_over(),
            should_reduce_motion: should_reduce_motion(),
            is_in_view: in_view(),
            is_visible: is_visible(),
            is_gate_open,
        }
    };
    let autoplaying = use_memo(move || {
        let current = state();
        current.is_autoplaying()
    });
    let should_play = use_memo(move || {
        let current = state();
        current.should_play()
    });
    let autoplay = Autoplay {
        number,
        is_mounted,
        in_view,
        taken_over,
        autoplaying,
        player,
        script: use_hook(|| CopyValue::new(None)),
    };
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            autoplay.open();
        }
    });
    use_effect(move || {
        let is_playing = should_play();
        let _current_round = (player.round)();
        if is_playing {
            player.start();
            return;
        }
        player.hold();
    });
    use_drop(move || {
        player.hold();
        autoplay.close();
    });
    autoplay
}

pub fn typing_steps(
    text: &str,
    write: impl FnMut(String) + 'static,
    options: TypingOptions,
) -> Vec<AutoplayStep> {
    let write: Rc<RefCell<dyn FnMut(String)>> = Rc::new(RefCell::new(write));
    let typed_steps = typing_texts(text, options);
    let mut steps = Vec::new();
    for typed_step in typed_steps {
        let typed = typed_step.typed;
        let writer = Rc::clone(&write);
        let step = AutoplayStep::new(typed_step.after, move || {
            let mut write = writer.borrow_mut();
            write(typed.clone());
        });
        steps.push(step);
    }
    steps
}

async fn listen(autoplay: Autoplay, mut script: Eval) {
    loop {
        let received = script.recv::<PieceMessage>().await;
        match received {
            Ok(message) => autoplay.receive(message),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn call(action: &Action) {
    let borrowed = action.try_borrow_mut();
    let Ok(mut run) = borrowed else {
        return;
    };
    run();
}

fn set_if_changed(signal: Signal<bool>, value: bool) {
    let mut signal = signal;
    let current = signal.try_peek().map(|current| *current);
    let is_same = current == Ok(value);
    if is_same {
        return;
    }
    let _ = signal.try_write().map(|mut current| *current = value);
}

fn next_piece_number() -> u64 {
    NEXT_PIECE.fetch_add(1, Ordering::Relaxed)
}

//! A piece's own demonstration, for Dioxus, as ndekoui's `useAutoplay`:
//! each step calls a handler a person would trigger, while the piece is on
//! screen. The first click or key inside the piece ends it for good, and so
//! does the keyboard bringing focus into it, so the script never fights the
//! person or moves what they just reached. It holds its place off screen
//! and in a hidden tab, and it does not play under reduced motion. Steps
//! must not move focus or open a layer outside the piece.
//!
//! A script follows the piece in the page, since Dioxus desktop and mobile
//! run Rust outside the webview: whether enough of it is on screen, and a
//! person's press, key or keyboard focus inside it. The piece carries its
//! mark once it has mounted, so the server render has none.
//!
//! ```ignore
//! let steps = typing_steps("Plan a trip", write, TypingOptions::default());
//! let autoplay = use_autoplay(steps, AutoplayOptions::new().loop_after(3000.0));
//! rsx! {
//!     div {
//!         "data-ndekoui-autoplay": autoplay.mark(),
//!         onmounted: move |event| autoplay.on_mounted(event),
//!     }
//! }
//! ```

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

/// The script that follows the piece in the page.
const SCRIPT: &str = include_str!("autoplay.js");
/// Where the script takes the mark of the piece it follows.
const MARK_SLOT: &str = "__MARK__";
/// Where the script takes the share of the piece that must show.
const AMOUNT_SLOT: &str = "__AMOUNT__";
/// What tells the script the piece goes away.
const CLOSE: &str = "close";

/// The number of the next piece, for its mark.
static NEXT_PIECE: AtomicU64 = AtomicU64::new(0);

/// What a step or a reset calls.
pub type Action = Rc<RefCell<dyn FnMut()>>;

/// A step of a demonstration, as ndekoui's `AutoplayStep`.
#[derive(Clone)]
pub struct AutoplayStep {
    /// Milliseconds after the previous step.
    pub after: f64,
    /// What a person would trigger.
    pub run: Action,
}

impl AutoplayStep {
    /// A step that calls `run` `after` milliseconds after the previous one.
    pub fn new(after: f64, run: impl FnMut() + 'static) -> Self {
        let run: Action = Rc::new(RefCell::new(run));
        Self { after, run }
    }
}

/// How a demonstration plays, as ndekoui's `AutoplayOptions`.
#[derive(Clone)]
pub struct AutoplayOptions {
    /// Starts again this long after the last step. Without it the
    /// demonstration plays once.
    pub loop_after: Option<f64>,
    /// Puts the piece back in its first state before a new round.
    pub on_reset: Option<Action>,
    /// Whether the demonstration may play.
    pub is_enabled: bool,
}

impl AutoplayOptions {
    /// Plays once, enabled, with nothing to reset.
    pub fn new() -> Self {
        Self {
            loop_after: None,
            on_reset: None,
            is_enabled: true,
        }
    }

    /// Starts again `milliseconds` after the last step.
    pub fn loop_after(self, milliseconds: f64) -> Self {
        Self {
            loop_after: Some(milliseconds),
            ..self
        }
    }

    /// Calls `reset` before a new round.
    pub fn on_reset(self, reset: impl FnMut() + 'static) -> Self {
        let reset: Action = Rc::new(RefCell::new(reset));
        Self {
            on_reset: Some(reset),
            ..self
        }
    }

    /// Plays only while `is_enabled` is true.
    pub fn enabled(self, is_enabled: bool) -> Self {
        Self { is_enabled, ..self }
    }
}

impl Default for AutoplayOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// `AutoplayGateContext`: a page that shows several pieces at once can let
/// them play in turn. Under a closed gate a piece holds its place, as it
/// does off screen, and takes up again where it stopped once the gate
/// opens. Without it, the gate is open.
#[derive(Clone, Copy)]
pub struct AutoplayGateContext(pub ReadSignal<bool>);

/// A message of the script.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PieceMessage {
    kind: String,
    is_in_view: bool,
}

/// The kind of message a person's press, key or keyboard focus sends.
const TAKE_OVER: &str = "takeOver";

/// What `use_autoplay` gives the piece: give its element `mark()` as its
/// `data-ndekoui-autoplay` attribute, and its `onmounted` event.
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
    /// The value of the piece's `data-ndekoui-autoplay` attribute, once it
    /// has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the piece's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Whether enough of the piece is on screen.
    pub fn is_in_view(&self) -> bool {
        (self.in_view)()
    }

    /// Whether the demonstration still runs: not taken over, enabled, and
    /// without reduced motion.
    pub fn is_autoplaying(&self) -> bool {
        (self.autoplaying)()
    }

    /// Ends the demonstration for good, as a person's press does.
    pub fn take_over(&self) {
        let mut taken_over = self.taken_over;
        taken_over.set(true);
    }

    /// Puts the piece back in its first state and plays again.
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

    /// Starts the script, once the piece carries its mark.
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

/// Plays the steps, one wait at a time.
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
    /// Waits `delay`, or what was left of a step that held its place.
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

    /// Plays the steps from the next one on, then starts a new round when
    /// the demonstration loops.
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

    /// The step at `index`, as the latest render gave it.
    fn step_at(self, index: usize) -> Option<AutoplayStep> {
        let steps = self.steps.peek();
        steps.get(index).cloned()
    }

    /// Starts playing, after stopping what played before.
    fn start(self) {
        self.hold();
        let task = spawn(self.play());
        let mut stored = self.task;
        stored.set(Some(task));
    }

    /// Stops the step that waits, and keeps what is left of its wait.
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

/// A wait as the page's timer takes it, in whole milliseconds, as
/// `setTimeout` drops the fraction.
fn whole_milliseconds_of(milliseconds: f64) -> u64 {
    let whole = milliseconds.trunc();
    let positive = whole.max(0.0);
    positive as u64
}

/// Plays a piece's own demonstration while it is on screen, as ndekoui's
/// `useAutoplay`: give the piece's element `mark()` and its `onmounted`
/// event. Each step calls, after its wait, a handler a person would
/// trigger; the steps of the latest render play. The first press or key
/// inside the piece ends the demonstration for good, and so does the
/// keyboard bringing focus into it. It holds its place off screen, in a
/// hidden tab and under a closed [`AutoplayGateContext`], then takes up
/// where it stopped. It does not play under reduced motion. Nothing runs
/// on the server.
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
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            autoplay.open();
        }
    });
    use_effect(move || {
        let is_playing = should_play();
        // Each new round plays from its first step.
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

/// One step per character of `text`, so a field fills the way a person
/// types into it, as ndekoui's `typingSteps`: each step hands `write` the
/// text typed so far.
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

/// Reads the script's messages for as long as the piece lives.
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

/// Calls `action`, unless it is already running, as a step that would
/// call itself.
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

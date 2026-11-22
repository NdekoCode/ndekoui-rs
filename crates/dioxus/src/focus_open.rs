//! Focus opening a hover popup for Dioxus: a tooltip or a preview card also
//! opens while one of its triggers has the keyboard focus, and closes when
//! the focus goes elsewhere, as Floating UI's `useFocus` runs inside Base
//! UI 1.9.0. `ndekoui_core::focus_open` decides in Rust. A page script hands
//! it the focus moves of the triggers and runs their timers, since Dioxus
//! desktop and mobile run Rust outside the webview.
//!
//! ```ignore
//! let focus = use_focus_open(FocusOpenOptions::new(open, active_trigger, on_open, on_close));
//! // Each trigger, once mounted, and when it leaves:
//! focus.add_trigger(id, anchor);
//! focus.remove_trigger(id);
//! // The part that draws the positioner, once mounted, and when it leaves:
//! focus.set_popup(Some(&anchored));
//! focus.set_popup(None);
//! // The root, each time the popup opens or closes, whatever the reason:
//! focus.open_changed(reason);
//! ```
//!
//! A trigger with `data-trigger-disabled` opens nothing, and a focus that
//! moves to it does not keep the popup open.

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::focus_open::{FocusOpen, FocusVerdict, SettledBlur, TriggerFocus};
use ndekoui_core::hover_intent::{TRIGGER_DISABLED_ATTRIBUTE, TriggerId};
use ndekoui_core::popup::OpenChangeReason;
use serde::{Deserialize, Serialize};

use crate::position::{Anchor, AnchorPosition};

/// The page side of one popup's focus opening.
const SCRIPT: &str = include_str!("focus_open.js");

/// What a focus opening reads and calls. The switches are read from the
/// latest render, the signals and callbacks when an event arrives.
#[derive(Clone, Copy, PartialEq)]
pub struct FocusOpenOptions {
    /// The focus opens and closes the popup.
    pub enabled: bool,
    /// Milliseconds from the focus to the opening, 0 for at once.
    pub delay: u32,
    /// The popup is open.
    pub open: Signal<bool>,
    /// The trigger the popup belongs to.
    pub trigger: Signal<Option<TriggerId>>,
    /// Opens the popup from this trigger, with the reason `trigger-focus`.
    pub on_open: Callback<TriggerId>,
    /// Closes the popup, with the reason `trigger-focus`.
    pub on_close: Callback<()>,
}

impl FocusOpenOptions {
    /// Enabled, with no delay.
    pub fn new(
        open: Signal<bool>,
        trigger: Signal<Option<TriggerId>>,
        on_open: Callback<TriggerId>,
        on_close: Callback<()>,
    ) -> Self {
        Self {
            enabled: true,
            delay: 0,
            open,
            trigger,
            on_open,
            on_close,
        }
    }
}

/// What the part keeps between events.
struct FocusState {
    decision: FocusOpen,
    /// Each trigger and the number of its anchor's mark.
    triggers: Vec<(TriggerId, u64)>,
    script: Option<Eval>,
    /// Counts each start and stop of a trigger's delay, so the end of one
    /// Rust stopped is dropped.
    generation: u64,
    /// The trigger whose delay runs, with its generation.
    running: Option<(TriggerId, u64)>,
    /// The positioner's mark the script last heard of.
    popup: Option<u64>,
}

/// The focus opening of one popup: hand it the triggers, the positioner and
/// the popup's open changes.
#[derive(Clone, Copy, PartialEq)]
pub struct FocusOpening {
    options: CopyValue<FocusOpenOptions>,
    state: CopyValue<FocusState>,
}

/// Opens the popup that `options` describe while one of its triggers has
/// the keyboard focus. Call it in the part that holds the popup's state,
/// such as its root.
pub fn use_focus_open(options: FocusOpenOptions) -> FocusOpening {
    let mut latest = use_hook(|| CopyValue::new(options));
    latest.set(options);
    let state = use_hook(|| {
        CopyValue::new(FocusState {
            decision: FocusOpen::new(),
            triggers: Vec::new(),
            script: None,
            generation: 0,
            running: None,
            popup: None,
        })
    });
    let focus = FocusOpening {
        options: latest,
        state,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || focus.start());
    let trigger = options.trigger;
    use_effect(move || {
        let active = *trigger.read();
        focus.send(&PageMessage::Active { trigger: active });
    });
    use_drop(move || focus.close());
    focus
}

impl FocusOpening {
    /// A trigger mounted: the element `anchor` marks.
    pub fn add_trigger(&self, id: TriggerId, anchor: Anchor) {
        let entry = (id, anchor.number());
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.triggers.retain(|(kept, _)| *kept != id);
        state.triggers.push(entry);
        drop(state);
        self.send_triggers();
    }

    /// A trigger left the page.
    pub fn remove_trigger(&self, id: TriggerId) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.triggers.retain(|(kept, _)| *kept != id);
        drop(state);
        self.send_triggers();
    }

    /// The popup's positioner mounted, or left the page with `None`: the
    /// focus that moves into it keeps the popup open.
    pub fn set_popup(&self, positioner: Option<&AnchorPosition>) {
        let mark = positioner.map(AnchorPosition::number);
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let previous = std::mem::replace(&mut state.popup, mark);
        drop(state);
        if previous != mark {
            self.send(&PageMessage::Popup { mark });
        }
    }

    /// The popup opened or closed for `reason`: after Escape or a press on
    /// the trigger, the focus left there opens nothing.
    pub fn open_changed(&self, reason: OpenChangeReason) {
        let trigger = self.active_trigger();
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.decision.open_changed(reason, trigger);
        }
    }

    /// Starts the page script, once, with what the part holds so far.
    fn start(self) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let has_script = state.script.is_some();
        drop(state);
        if has_script {
            return;
        }
        let script = document::eval(SCRIPT);
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.script = Some(script);
        }
        spawn(listen(self, script));
        self.send(&PageMessage::Setup {
            disabled_attribute: TRIGGER_DISABLED_ATTRIBUTE,
        });
        self.send_triggers();
        let popup = self.state.try_peek().ok().and_then(|state| state.popup);
        self.send(&PageMessage::Popup { mark: popup });
        let active = self.active_trigger();
        self.send(&PageMessage::Active { trigger: active });
    }

    /// The trigger the popup belongs to now.
    fn active_trigger(self) -> Option<TriggerId> {
        let options = self.latest_options()?;
        let held = options.trigger.try_peek().ok()?;
        *held
    }

    fn close(self) {
        self.send(&PageMessage::Close);
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.script = None;
        }
    }

    fn send(self, message: &PageMessage) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let Some(script) = state.script else {
            return;
        };
        drop(state);
        let _ = script.send(message);
    }

    fn send_triggers(self) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let triggers = state.triggers.clone();
        drop(state);
        self.send(&PageMessage::Triggers { triggers });
    }

    fn latest_options(self) -> Option<FocusOpenOptions> {
        let options = self.options.try_peek().ok()?;
        Some(*options)
    }

    fn handle(self, event: ScriptEvent) {
        let Some(options) = self.latest_options() else {
            return;
        };
        if !options.enabled {
            return;
        }
        match event {
            ScriptEvent::Focus {
                trigger,
                is_visible,
                from_enabled_trigger,
            } => self.trigger_focused(&options, trigger, is_visible, from_enabled_trigger),
            ScriptEvent::Blur { trigger } => self.trigger_blurred(trigger),
            ScriptEvent::Settled {
                left_page,
                stays_inside,
                onto_enabled_trigger,
            } => {
                let blur = SettledBlur {
                    left_page,
                    stays_inside,
                    onto_enabled_trigger,
                };
                self.blur_settled(&options, blur);
            }
            ScriptEvent::PointerLeft => self.pointer_left(),
            ScriptEvent::WindowBlur { focused_trigger } => {
                self.window_blurred(&options, focused_trigger);
            }
            ScriptEvent::DelayEnded {
                trigger,
                generation,
            } => self.delay_ended(&options, trigger, generation),
        }
    }

    fn trigger_focused(
        self,
        options: &FocusOpenOptions,
        trigger: TriggerId,
        is_visible: bool,
        from_enabled_trigger: bool,
    ) {
        let is_open = options.open.try_peek().is_ok_and(|open| *open);
        let focus = TriggerFocus {
            trigger,
            is_visible,
            from_enabled_trigger,
            is_open,
        };
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let verdict = state.decision.focused(focus, options.delay);
        drop(state);
        match verdict {
            FocusVerdict::Ignore => {}
            FocusVerdict::Open => options.on_open.call(trigger),
            FocusVerdict::OpenAfter(delay) => self.start_delay(trigger, delay),
        }
    }

    /// The trigger's timer now waits for the blur to settle: a delay still
    /// running for it ends without opening.
    fn trigger_blurred(self, trigger: TriggerId) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.decision.blurred();
        let runs_for_trigger = state.running.is_some_and(|(running, _)| running == trigger);
        if runs_for_trigger {
            state.running = None;
        }
    }

    fn blur_settled(self, options: &FocusOpenOptions, blur: SettledBlur) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let closes = state.decision.blur_settled(blur);
        drop(state);
        if closes {
            options.on_close.call(());
        }
    }

    fn pointer_left(self) {
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.decision.pointer_left();
        }
    }

    /// The window lost the focus: a closed popup's focused trigger stays
    /// closed when the person comes back.
    fn window_blurred(self, options: &FocusOpenOptions, focused_trigger: Option<TriggerId>) {
        let is_open = options.open.try_peek().is_ok_and(|open| *open);
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.decision.window_blurred(is_open, focused_trigger);
        }
    }

    /// Starts the trigger's timer: the open delay of a focus.
    fn start_delay(self, trigger: TriggerId, delay: u32) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.generation += 1;
        let generation = state.generation;
        state.running = Some((trigger, generation));
        drop(state);
        self.send(&PageMessage::Delay {
            trigger,
            ms: delay,
            generation,
        });
    }

    /// The delay ended: it opens unless the trigger is blocked by then.
    fn delay_ended(self, options: &FocusOpenOptions, trigger: TriggerId, generation: u64) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let is_current = state.running == Some((trigger, generation));
        if !is_current {
            return;
        }
        state.running = None;
        let may_open = state.decision.delay_ended();
        drop(state);
        if may_open {
            options.on_open.call(trigger);
        }
    }
}

/// Hands the part each event of its page script, for as long as the
/// popup's root lives.
async fn listen(focus: FocusOpening, mut script: Eval) {
    loop {
        let received = script.recv::<ScriptEvent>().await;
        let event = match received {
            Ok(event) => event,
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        };
        focus.handle(event);
    }
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    /// The attribute of a disabled trigger, before anything else.
    Setup {
        #[serde(rename = "disabledAttribute")]
        disabled_attribute: &'static str,
    },
    /// Each trigger and the number of its anchor's mark.
    Triggers { triggers: Vec<(TriggerId, u64)> },
    /// The number of the positioner's mark, while it is mounted.
    Popup { mark: Option<u64> },
    /// The trigger the popup belongs to.
    Active { trigger: Option<TriggerId> },
    /// Start the trigger's open delay, replacing its running timer.
    Delay {
        trigger: TriggerId,
        ms: u32,
        generation: u64,
    },
    /// Stop listening.
    Close,
}

/// What the script tells Rust.
#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum ScriptEvent {
    /// A trigger took the focus.
    Focus {
        trigger: TriggerId,
        is_visible: bool,
        from_enabled_trigger: bool,
    },
    /// A trigger lost the focus.
    Blur { trigger: TriggerId },
    /// A task after the last blur: where the focus went.
    Settled {
        left_page: bool,
        stays_inside: bool,
        onto_enabled_trigger: bool,
    },
    /// The pointer left a trigger.
    PointerLeft,
    /// The window lost the focus, with the popup's trigger when it had it.
    WindowBlur { focused_trigger: Option<TriggerId> },
    /// A trigger's open delay ended.
    DelayEnded { trigger: TriggerId, generation: u64 },
}

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::focus_open::{FocusOpen, FocusVerdict, SettledBlur, TriggerFocus};
use ndekoui_core::hover_intent::{TRIGGER_DISABLED_ATTRIBUTE, TriggerId};
use ndekoui_core::popup::OpenChangeReason;
use serde::{Deserialize, Serialize};

use crate::position::{Anchor, AnchorPosition};

const SCRIPT: &str = include_str!("focus_open.js");

#[derive(Clone, Copy, PartialEq)]
pub struct FocusOpenOptions {
    pub enabled: bool,
    pub delay: u32,
    pub open: Signal<bool>,
    pub trigger: Signal<Option<TriggerId>>,
    pub on_open: Callback<TriggerId>,
    pub on_close: Callback<()>,
}

impl FocusOpenOptions {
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

struct FocusState {
    decision: FocusOpen,
    triggers: Vec<(TriggerId, u64)>,
    script: Option<Eval>,
    generation: u64,
    running: Option<(TriggerId, u64)>,
    popup: Option<u64>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct FocusOpening {
    options: CopyValue<FocusOpenOptions>,
    state: CopyValue<FocusState>,
}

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

    pub fn remove_trigger(&self, id: TriggerId) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.triggers.retain(|(kept, _)| *kept != id);
        drop(state);
        self.send_triggers();
    }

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

    pub fn open_changed(&self, reason: OpenChangeReason) {
        let trigger = self.active_trigger();
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.decision.open_changed(reason, trigger);
        }
    }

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

    fn window_blurred(self, options: &FocusOpenOptions, focused_trigger: Option<TriggerId>) {
        let is_open = options.open.try_peek().is_ok_and(|open| *open);
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.decision.window_blurred(is_open, focused_trigger);
        }
    }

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

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    Setup {
        #[serde(rename = "disabledAttribute")]
        disabled_attribute: &'static str,
    },
    Triggers {
        triggers: Vec<(TriggerId, u64)>,
    },
    Popup {
        mark: Option<u64>,
    },
    Active {
        trigger: Option<TriggerId>,
    },
    Delay {
        trigger: TriggerId,
        ms: u32,
        generation: u64,
    },
    Close,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum ScriptEvent {
    Focus {
        trigger: TriggerId,
        is_visible: bool,
        from_enabled_trigger: bool,
    },
    Blur {
        trigger: TriggerId,
    },
    Settled {
        left_page: bool,
        stays_inside: bool,
        onto_enabled_trigger: bool,
    },
    PointerLeft,
    WindowBlur {
        focused_trigger: Option<TriggerId>,
    },
    DelayEnded {
        trigger: TriggerId,
        generation: u64,
    },
}

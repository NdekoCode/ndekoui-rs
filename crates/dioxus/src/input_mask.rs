use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::input_mask::{MaskKeyPress, MaskOutcome, MaskSelection, MaskedInput};
use serde::{Deserialize, Serialize};

const SCRIPT: &str = include_str!("input_mask.js");
const MARK_SLOT: &str = "__MARK__";
const CLOSE: &str = "close";
const KEY_DOWN: &str = "keyDown";
const PASTE: &str = "paste";
const INPUT: &str = "input";
const FOCUS: &str = "focus";
const CLICK: &str = "click";
const BLUR: &str = "blur";

static NEXT_MASK: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MaskMessage {
    kind: String,
    key: String,
    shift: bool,
    ctrl: bool,
    alt: bool,
    meta: bool,
    pasted: String,
    shown: String,
    begin: usize,
    end: usize,
    is_hovered: bool,
}

#[derive(Serialize)]
struct MaskReply {
    text: Option<String>,
    selection: Option<[usize; 2]>,
    notifies: bool,
}

impl MaskReply {
    fn of(outcome: MaskOutcome) -> Self {
        let selection = outcome.selection.map(|chosen| [chosen.begin, chosen.end]);
        Self {
            text: outcome.text,
            selection,
            notifies: outcome.notifies,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct MaskInput {
    number: u64,
    is_mounted: Signal<bool>,
}

impl MaskInput {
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
}

fn next_mask_number() -> u64 {
    NEXT_MASK.fetch_add(1, Ordering::Relaxed)
}

fn answer(masked: &mut MaskedInput, message: &MaskMessage) -> MaskOutcome {
    let shown = message.shown.as_str();
    let selection = MaskSelection {
        begin: message.begin,
        end: message.end,
    };
    match message.kind.as_str() {
        KEY_DOWN => {
            let press = MaskKeyPress {
                key: &message.key,
                shift: message.shift,
                ctrl: message.ctrl,
                alt: message.alt,
                meta: message.meta,
                shown,
                selection,
            };
            masked.key_down(&press)
        }
        PASTE => masked.paste(shown, selection, &message.pasted),
        INPUT => masked.input(shown),
        FOCUS => masked.focus(shown, selection, message.is_hovered),
        CLICK => masked.click(selection),
        BLUR => masked.blur(shown),
        _ => MaskOutcome::default(),
    }
}

fn reply(script: Eval, outcome: MaskOutcome) {
    let written = MaskReply::of(outcome);
    let _ = script.send(written);
}

async fn listen(mut script: Eval, mask: &'static str, placeholder: &'static str) {
    let mut masked = MaskedInput::new(mask, placeholder);
    loop {
        let received = script.recv::<MaskMessage>().await;
        match received {
            Ok(message) => {
                let outcome = answer(&mut masked, &message);
                reply(script, outcome);
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => reply(script, MaskOutcome::default()),
        }
    }
}

pub fn use_mask_input(mask: &'static str, placeholder: &'static str) -> MaskInput {
    let number = use_hook(next_mask_number);
    let is_mounted = use_signal(|| false);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let is_open = script.peek().is_some();
        if is_open {
            return;
        }
        let mark = number.to_string();
        let source = SCRIPT.replace(MARK_SLOT, &mark);
        let opened = document::eval(&source);
        script.set(Some(opened));
        spawn(listen(opened, mask, placeholder));
    });
    use_drop(move || {
        let stored = script.try_peek();
        let Ok(stored) = stored else {
            return;
        };
        let Some(opened) = *stored else {
            return;
        };
        let _ = opened.send(CLOSE);
    });
    MaskInput { number, is_mounted }
}

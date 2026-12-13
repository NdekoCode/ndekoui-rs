//! Input masks for Dioxus: `use-mask-input`'s `useMaskInput`, which lays an
//! Inputmask mask on the input it is given.
//!
//! A script in the page hears the input's keys, pastes, focus, clicks and
//! pointer, since Dioxus desktop and mobile run Rust outside the webview
//! and the caret can only be read there. It hands each event to the rules of
//! [`ndekoui_core::input_mask`], one at a time, and writes back the text and
//! the caret they give. As Inputmask does, it sends an `input` event after a
//! key or a paste the mask took over, so a field and the caller's
//! `on_value_change` see the masked text. The input carries its mark once it
//! has mounted, so the server render has none.
//!
//! ```ignore
//! let plate = use_mask_input("AA99 AAA", "");
//! rsx! {
//!     input {
//!         placeholder: "AB12 CDE",
//!         "data-ndekoui-mask": plate.mark(),
//!         onmounted: move |event| plate.on_mounted(event),
//!     }
//! }
//! ```
//!
//! Positions are the input's UTF-16 offsets read as characters: the masked
//! text only holds characters of one unit.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::input_mask::{MaskKeyPress, MaskOutcome, MaskSelection, MaskedInput};
use serde::{Deserialize, Serialize};

/// The script that follows the input in the page.
const SCRIPT: &str = include_str!("input_mask.js");
/// Where the script takes the mark of the input it follows.
const MARK_SLOT: &str = "__MARK__";
/// What tells the script the input goes away.
const CLOSE: &str = "close";
const KEY_DOWN: &str = "keyDown";
const PASTE: &str = "paste";
const INPUT: &str = "input";
const FOCUS: &str = "focus";
const CLICK: &str = "click";
const BLUR: &str = "blur";

/// The number of the next masked input, for its mark.
static NEXT_MASK: AtomicU64 = AtomicU64::new(0);

/// An event of the input, with the text and selection it shows.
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

/// What the script writes back: the text, the selection while the input
/// has the focus, and whether an `input` event follows.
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

/// What `use_mask_input` gives the input: give it `mark()` as its
/// `data-ndekoui-mask` attribute, and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
pub struct MaskInput {
    number: u64,
    is_mounted: Signal<bool>,
}

impl MaskInput {
    /// The value of the input's `data-ndekoui-mask` attribute, once it has
    /// mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the input's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

fn next_mask_number() -> u64 {
    NEXT_MASK.fetch_add(1, Ordering::Relaxed)
}

/// The mask's answer to one event of the input.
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

/// Answers the script, which waits for each answer before it sends the
/// next event.
fn reply(script: Eval, outcome: MaskOutcome) {
    let written = MaskReply::of(outcome);
    let _ = script.send(written);
}

/// Answers the script's events for as long as the input lives. A message
/// it cannot read still gets an answer, so the next event goes through.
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

/// Lays `mask` on the input that takes the returned mark: `9` takes a
/// number, `A` a letter written in capitals, and any other character is a
/// literal the mask writes itself. While the input has the focus, an empty
/// slot shows the first character of `placeholder`, or nothing for `""`.
/// The mask never shows on hover.
pub fn use_mask_input(mask: &'static str, placeholder: &'static str) -> MaskInput {
    let number = use_hook(next_mask_number);
    let is_mounted = use_signal(|| false);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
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

//! Input masks for Leptos: `use-mask-input`'s `useMaskInput`, which lays an
//! Inputmask mask on the input its ref reaches.
//!
//! ```ignore
//! use ndekoui_leptos::input_mask::use_mask_input;
//!
//! let plate = use_mask_input("AA99 AAA", "");
//! view! { <input node_ref=plate placeholder="AB12 CDE" /> }
//! ```
//!
//! The rules live in [`ndekoui_core::input_mask`]. This module listens to
//! the input's keys, pastes, focus, clicks and pointer, and writes back the
//! text and the caret the rules give. As Inputmask does, it sends an
//! `input` event after a key or a paste it took over, so a field and the
//! caller's `on_value_change` see the masked text.
//!
//! Positions are the input's UTF-16 offsets read as characters: the masked
//! text only holds characters of one unit.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::input_mask::{MaskKeyPress, MaskOutcome, MaskSelection, MaskedInput};
use web_sys::{ClipboardEvent, Element, Event, EventTarget, HtmlInputElement, KeyboardEvent};

use crate::listener::{BUBBLE, Listener};

const PLAIN_TEXT: &str = "text/plain";
const INPUT: &str = "input";

/// The mask on one input, and what its listeners share.
struct MaskState {
    masked: MaskedInput,
    /// Whether the pointer is over the input.
    is_hovered: bool,
    /// Whether the `input` event the mask sends is on its way, so the mask's
    /// own listener lets it pass.
    is_notifying: bool,
}

/// The masked input and its shared state, as each listener holds them.
#[derive(Clone)]
struct MaskTarget {
    input: HtmlInputElement,
    shared: Rc<RefCell<MaskState>>,
}

impl MaskTarget {
    /// Runs `step` on the mask. The borrow ends before the outcome is shown,
    /// as showing it may send an `input` event back to the mask.
    fn step(&self, step: impl FnOnce(&mut MaskedInput) -> MaskOutcome) -> MaskOutcome {
        let mut state = self.shared.borrow_mut();
        step(&mut state.masked)
    }

    fn is_hovered(&self) -> bool {
        let state = self.shared.borrow();
        state.is_hovered
    }

    fn set_hovered(&self, is_hovered: bool) {
        let mut state = self.shared.borrow_mut();
        state.is_hovered = is_hovered;
    }

    fn is_notifying(&self) -> bool {
        let state = self.shared.borrow();
        state.is_notifying
    }

    fn set_notifying(&self, is_notifying: bool) {
        let mut state = self.shared.borrow_mut();
        state.is_notifying = is_notifying;
    }

    fn is_focused(&self) -> bool {
        let active = document().active_element();
        let Some(active) = active else {
            return false;
        };
        let element: &Element = self.input.as_ref();
        active == *element
    }

    /// Cancels the browser's own action when the mask took the event over,
    /// then shows the outcome.
    fn apply(&self, event: &Event, outcome: &MaskOutcome) {
        if outcome.prevents {
            event.prevent_default();
        }
        self.show(outcome);
    }

    fn show(&self, outcome: &MaskOutcome) {
        if let Some(text) = &outcome.text {
            self.input.set_value(text);
        }
        if let Some(selection) = outcome.selection {
            self.select(selection);
        }
        if outcome.notifies {
            self.notify();
        }
    }

    /// Sets the selection while the input has the focus, as Inputmask's
    /// `caret` does.
    fn select(&self, selection: MaskSelection) {
        let is_focused = self.is_focused();
        if !is_focused {
            return;
        }
        let begin = u32::try_from(selection.begin).unwrap_or(u32::MAX);
        let end = u32::try_from(selection.end).unwrap_or(u32::MAX);
        let _ = self.input.set_selection_range(begin, end);
    }

    /// Tells the page the text changed, as Inputmask's `trigger("input")`.
    fn notify(&self) {
        let Some(event) = input_event() else {
            return;
        };
        self.set_notifying(true);
        let _ = self.input.dispatch_event(&event);
        self.set_notifying(false);
    }

    fn selection(&self) -> MaskSelection {
        let start = self.input.selection_start();
        let end = self.input.selection_end();
        let begin = offset_of(start);
        let end = offset_of(end);
        MaskSelection { begin, end }
    }

    /// The input took the focus.
    fn focus(&self) {
        let shown = self.input.value();
        let selection = self.selection();
        let is_hovered = self.is_hovered();
        let outcome = self.step(|masked| masked.focus(&shown, selection, is_hovered));
        self.show(&outcome);
    }

    /// A click in the input, which counts only while it has the focus.
    fn click(&self) {
        let is_focused = self.is_focused();
        if !is_focused {
            return;
        }
        let selection = self.selection();
        let outcome = self.step(|masked| masked.click(selection));
        self.show(&outcome);
    }
}

/// An offset the input gives, else its start.
fn offset_of(read: Result<Option<u32>, JsValue>) -> usize {
    let Ok(Some(offset)) = read else {
        return 0;
    };
    usize::try_from(offset).unwrap_or(0)
}

fn set_init(init: &js_sys::Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = js_sys::Reflect::set(init, &key, value);
}

/// The `input` event Inputmask sends after a change it made: an
/// `InputEvent` that bubbles, typed as text.
fn input_event() -> Option<Event> {
    let global = js_sys::global();
    let name = JsValue::from_str("InputEvent");
    let found = js_sys::Reflect::get(&global, &name).ok()?;
    let constructor = found.dyn_into::<js_sys::Function>().ok()?;
    let init = js_sys::Object::new();
    let yes = JsValue::TRUE;
    set_init(&init, "bubbles", &yes);
    set_init(&init, "cancelable", &yes);
    set_init(&init, "composed", &yes);
    let typed = JsValue::from_str("insertText");
    set_init(&init, "inputType", &typed);
    let kind = JsValue::from_str(INPUT);
    let arguments = js_sys::Array::of2(&kind, &init);
    let built = js_sys::Reflect::construct(&constructor, &arguments).ok()?;
    let event = built.unchecked_into::<Event>();
    Some(event)
}

fn key_down(mask: &MaskTarget, event: &Event) {
    let Some(keyboard) = event.dyn_ref::<KeyboardEvent>() else {
        return;
    };
    let key = keyboard.key();
    let shown = mask.input.value();
    let selection = mask.selection();
    let press = MaskKeyPress {
        key: &key,
        shift: keyboard.shift_key(),
        ctrl: keyboard.ctrl_key(),
        alt: keyboard.alt_key(),
        meta: keyboard.meta_key(),
        shown: &shown,
        selection,
    };
    let outcome = mask.step(|masked| masked.key_down(&press));
    mask.apply(event, &outcome);
}

fn paste(mask: &MaskTarget, event: &Event) {
    let Some(clipboard) = event.dyn_ref::<ClipboardEvent>() else {
        return;
    };
    let Some(data) = clipboard.clipboard_data() else {
        return;
    };
    let Ok(pasted) = data.get_data(PLAIN_TEXT) else {
        return;
    };
    let shown = mask.input.value();
    let selection = mask.selection();
    let outcome = mask.step(|masked| masked.paste(&shown, selection, &pasted));
    mask.apply(event, &outcome);
}

/// Text the keys did not bring: a phone keyboard, autofill, a cut or a
/// drop. The mask's own `input` event passes.
fn input_changed(mask: &MaskTarget, _event: &Event) {
    let is_own = mask.is_notifying();
    if is_own {
        return;
    }
    let shown = mask.input.value();
    let outcome = mask.step(|masked| masked.input(&shown));
    mask.show(&outcome);
}

/// Inputmask runs its focus handler on the next turn, once the browser
/// placed its own caret.
fn focus_later(mask: &MaskTarget, _event: &Event) {
    let owned = mask.clone();
    set_timeout(move || owned.focus(), Duration::ZERO);
}

fn blur(mask: &MaskTarget, _event: &Event) {
    let shown = mask.input.value();
    let outcome = mask.step(|masked| masked.blur(&shown));
    mask.show(&outcome);
}

/// Inputmask runs its click handler on the next turn, once the browser
/// placed its own caret.
fn click_later(mask: &MaskTarget, _event: &Event) {
    let owned = mask.clone();
    set_timeout(move || owned.click(), Duration::ZERO);
}

fn hover(mask: &MaskTarget, _event: &Event) {
    mask.set_hovered(true);
}

fn leave(mask: &MaskTarget, _event: &Event) {
    mask.set_hovered(false);
}

fn listener(mask: &MaskTarget, kind: &'static str, run: fn(&MaskTarget, &Event)) -> Listener {
    let target: &EventTarget = mask.input.as_ref();
    let owned = mask.clone();
    Listener::new(target, kind, BUBBLE, move |event| run(&owned, &event))
}

/// Listens to the input until the listeners drop.
fn listen(mask: &MaskTarget) -> Vec<Listener> {
    vec![
        listener(mask, "keydown", key_down),
        listener(mask, "paste", paste),
        listener(mask, INPUT, input_changed),
        listener(mask, "focus", focus_later),
        listener(mask, "blur", blur),
        listener(mask, "click", click_later),
        listener(mask, "mouseenter", hover),
        listener(mask, "mouseleave", leave),
    ]
}

/// A ref that lays `mask` on the input it reaches once mounted: `9` takes
/// a number, `A` a letter written in capitals, and any other character is a
/// literal the mask writes itself. While the input has the focus, an empty
/// slot shows the first character of `placeholder`, or nothing for `""`.
/// The mask never shows on hover.
pub fn use_mask_input(mask: &'static str, placeholder: &'static str) -> NodeRef<html::Input> {
    let node = NodeRef::<html::Input>::new();
    let listeners: StoredValue<Vec<Listener>, LocalStorage> = StoredValue::new_local(Vec::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(input) = node.get() else {
            return;
        };
        let masked = MaskedInput::new(mask, placeholder);
        let state = MaskState {
            masked,
            is_hovered: false,
            is_notifying: false,
        };
        let cell = RefCell::new(state);
        let shared = Rc::new(cell);
        let target = MaskTarget { input, shared };
        let attached = listen(&target);
        listeners.set_value(attached);
    });
    on_cleanup(move || {
        let _ = listeners.try_update_value(Vec::clear);
    });
    node
}

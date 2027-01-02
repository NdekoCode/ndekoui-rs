//! A text input that keeps what is typed in the shape of a mask: a licence plate, a time.

use std::cell::RefCell;
use std::ops::Range;

use gpui::{
    AnyWeakEntity, Entity, FocusHandle, Keystroke, KeystrokeEvent, Subscription, WeakFocusHandle,
};
use gpui_base::input::{InputBaseState, InputEvent, InputMode, InputModeKind};
pub use ndekoui_core::input_mask::*;

use crate::keyboard::web_key;
use crate::prelude::*;

/// The text of a line, with its selection.
pub type LineText = Entity<InputBaseState<InputMode>>;

struct KeptText {
    focus: WeakFocusHandle,
    text: AnyWeakEntity,
}

thread_local! {
    static TEXTS: RefCell<Vec<KeptText>> = const { RefCell::new(Vec::new()) };
}

/// A field calls this once with its text, for the hooks that place its caret.
pub fn keep_text<M: InputModeKind>(focus: &FocusHandle, text: &Entity<InputBaseState<M>>) {
    let kept = KeptText {
        focus: focus.downgrade(),
        text: text.downgrade().into(),
    };
    TEXTS.with_borrow_mut(|texts| {
        texts.retain(|kept| kept.text.is_upgradable());
        texts.push(kept);
    });
}

/// The text behind this focus, when it holds on one line.
pub fn text_of(focus: &FocusHandle) -> Option<LineText> {
    let text = TEXTS.with_borrow(|texts| {
        let kept = texts.iter().find(|kept| kept.focus == *focus)?;
        kept.text.upgrade()
    });
    text?.downcast().ok()
}

fn units_before(text: &str, end: usize) -> usize {
    let before = text.get(..end).unwrap_or(text);
    before.encode_utf16().count()
}

fn byte_at(text: &str, unit: usize) -> usize {
    let mut units = 0;
    for (index, letter) in text.char_indices() {
        if units >= unit {
            return index;
        }
        units += letter.len_utf16();
    }
    text.len()
}

/// The mask counts as a web page does, and GPUI in bytes.
fn selection_in(shown: &str, range: Range<usize>) -> MaskSelection {
    MaskSelection {
        begin: units_before(shown, range.start),
        end: units_before(shown, range.end),
    }
}

/// What the input holds beside its text.
struct Wires {
    _keys: Subscription,
    _events: Subscription,
}

/// The input hands its focus with `.on_mounted(move |focus| mask.on_mounted(focus))`.
#[derive(Clone, Copy, PartialEq)]
pub struct MaskInput {
    masked: CopyValue<MaskedInput>,
    focus: Signal<Option<FocusHandle>>,
    wires: CopyValue<Option<Wires>>,
}

impl MaskInput {
    pub fn on_mounted(&self, focus: FocusHandle) {
        self.focus.set(Some(focus));
    }

    fn connect(self, window: &mut Window, cx: &mut App) {
        let is_connected = self.wires.peek().is_some();
        if is_connected {
            return;
        }
        let Some(focus) = self.focus.get() else {
            return;
        };
        let Some(text) = text_of(&focus) else {
            return;
        };
        let events = window.subscribe(&text, cx, move |text, event: &InputEvent, window, cx| {
            self.hear(&text, event, window, cx);
        });
        let text = text.downgrade();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let Some(text) = text.upgrade().filter(|_| focus.is_focused(window)) else {
                return;
            };
            let is_taken = self.press(&text, event, window, cx);
            if is_taken {
                cx.stop_propagation();
            }
        });
        self.wires.set(Some(Wires {
            _keys: keys,
            _events: events,
        }));
    }

    fn hear(self, text: &LineText, event: &InputEvent, window: &mut Window, cx: &mut App) {
        let (shown, selection) = read(text, cx);
        let outcome = match event {
            InputEvent::Change => self.masked.with_mut(|masked| masked.input(&shown)),
            InputEvent::Focus => {
                let bounds = text.read(cx).input_bounds();
                let is_hovered = bounds.contains(&window.mouse_position());
                self.take_focus(&shown, selection, is_hovered)
            }
            InputEvent::Blur => self.masked.with(|masked| masked.blur(&shown)),
            InputEvent::PressEnter { .. } => return,
        };
        write(text, outcome, window, cx);
    }

    /// The press that gives the focus also places the caret.
    fn take_focus(self, shown: &str, selection: MaskSelection, is_hovered: bool) -> MaskOutcome {
        let mut masked = self.masked.write();
        let focused = masked.focus(shown, selection, is_hovered);
        if !is_hovered {
            return focused;
        }
        let caret = focused.selection.unwrap_or(selection);
        let clicked = masked.click(caret);
        MaskOutcome {
            selection: clicked.selection.or(focused.selection),
            ..focused
        }
    }

    /// Tells whether the mask took the key.
    fn press(
        self,
        text: &LineText,
        event: &KeystrokeEvent,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let is_editable = text.read(cx).is_editable();
        let is_composing = text.read(cx).is_composing();
        if !is_editable || is_composing {
            return false;
        }
        let (shown, selection) = read(text, cx);
        let keystroke = &event.keystroke;
        let outcome = if pastes(keystroke, cx) {
            let Some(pasted) = clipboard_text(cx) else {
                return false;
            };
            let mut masked = self.masked.write();
            masked.paste(&shown, selection, &pasted)
        } else {
            let key = web_key(keystroke);
            let modifiers = keystroke.modifiers;
            let mut masked = self.masked.write();
            masked.key_down(&MaskKeyPress {
                key: &key,
                shift: modifiers.shift,
                ctrl: modifiers.control,
                alt: modifiers.alt,
                meta: modifiers.platform,
                shown: &shown,
                selection,
            })
        };
        let is_taken = outcome.prevents;
        write(text, outcome, window, cx);
        is_taken
    }
}

fn pastes(keystroke: &Keystroke, cx: &App) -> bool {
    let is_command = keystroke.modifiers.secondary(cx);
    is_command && keystroke.key == "v"
}

fn clipboard_text(cx: &App) -> Option<String> {
    let item = cx.read_from_clipboard()?;
    item.text()
}

fn read(text: &LineText, cx: &App) -> (String, MaskSelection) {
    let state = text.read(cx);
    let shown = state.value().to_string();
    let selection = selection_in(&shown, state.selected_range());
    (shown, selection)
}

fn write(text: &LineText, outcome: MaskOutcome, window: &mut Window, cx: &mut App) {
    text.update(cx, |state, cx| {
        let before = state.value();
        let changed = outcome.text.filter(|next| *next != *before);
        let range = state.selected_range();
        let has_changed = changed.is_some();
        if let Some(next) = changed {
            // Only a change that someone typed reaches the handlers of the input.
            if outcome.notifies {
                state.replace_all(next, window, cx);
            } else {
                state.set_value(next, window, cx);
            }
        }
        let shown = state.value();
        if let Some(selection) = outcome.selection {
            let begin = byte_at(&shown, selection.begin);
            let end = byte_at(&shown, selection.end);
            state.set_selected_range(begin..end, cx);
        } else if has_changed {
            let caret = range.end.min(shown.len());
            state.set_selected_range(caret..caret, cx);
        }
    });
}

#[track_caller]
pub fn use_mask_input(
    window: &mut Window,
    cx: &mut App,
    mask: &'static str,
    placeholder: &'static str,
) -> MaskInput {
    let masked = use_hook(window, cx, || {
        CopyValue::new(MaskedInput::new(mask, placeholder))
    });
    let focus = use_signal(window, cx, || None);
    let wires = use_hook(window, cx, || CopyValue::new(None));
    let input = MaskInput {
        masked,
        focus,
        wires,
    };
    input.connect(window, cx);
    input
}

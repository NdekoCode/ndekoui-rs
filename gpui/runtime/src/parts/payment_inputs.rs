//! The three fields of a payment card: what is typed takes its usual shape, and the focus goes on
//! to the next field once one is complete.

use gpui::{KeyDownEvent, Keystroke};
use ndekoui_core::date::CalendarDate;
use ndekoui_core::payment_card::{
    CARD_NUMBER_FIELD, CVC_FIELD, CardType, EXPIRY_DATE_FIELD, FieldAttributes, card_number_error,
    card_type_of, caret_after_format, cvc_placeholder_of, expiry_date_error, format_card_number,
    format_expiry, refuses_card_number_key, refuses_cvc_key, refuses_expiry_date_key, steps_back,
    without_whitespace,
};

use crate::control::Attributes;
use crate::date::use_today;
use crate::input_mask::text_of;
use crate::keyboard::web_key;
use crate::labels::press_control;
use crate::prelude::*;
use crate::state::runtime;
use crate::text_field::FormEvent;

const SLOT: &str = "input";

#[derive(Clone, Copy)]
struct TiedField {
    id: CopyValue<Option<SharedString>>,
    value: Signal<Option<String>>,
}

#[track_caller]
fn use_tied_field(window: &mut Window, cx: &mut App) -> TiedField {
    let id = use_hook(window, cx, || CopyValue::new(None));
    let value = use_signal(window, cx, || None);
    TiedField { id, value }
}

impl TiedField {
    fn show(self, value: String) {
        self.value.set(Some(value));
    }

    fn shown_now(self) -> String {
        let shown = self.value.peek().clone();
        shown.unwrap_or_default()
    }

    fn focus(self) {
        let Some(id) = self.id.get() else {
            return;
        };
        in_window(move |window, cx| {
            press_control(&id, window, cx);
        });
    }

    fn attributes(
        self,
        id: &str,
        field: FieldAttributes,
        refuses: impl Fn(&str) -> bool + 'static,
    ) -> Attributes {
        let id = SharedString::from(id.to_string());
        self.id.set(Some(id.clone()));
        let mut attributes = Attributes::new(SLOT);
        attributes.set_name(id);
        attributes.set_label(field.aria_label.into());
        attributes.change(|element| {
            element.capture_key_down(move |event, _, cx| {
                let is_refused = typed_key(&event.keystroke).is_some_and(|key| refuses(&key));
                if is_refused {
                    cx.stop_propagation();
                }
            })
        });
        attributes
    }
}

/// The key when it types a character: the others never reach the rules, as with `keypress`.
fn typed_key(keystroke: &Keystroke) -> Option<String> {
    let modifiers = keystroke.modifiers;
    let is_command = modifiers.platform || modifiers.control;
    let key = web_key(keystroke);
    let is_character = key.chars().count() == 1;
    let types = is_character && !is_command;
    types.then_some(key)
}

/// Runs once the handler that asks for it is over, since it has no window at hand.
fn in_window(work: impl FnOnce(&mut Window, &mut App) + 'static) {
    let Some(window) = runtime::current_window() else {
        return;
    };
    let mut app = runtime::app();
    let working = async move {
        let _ = window.update(&mut app, |_, window, cx| work(window, cx));
    };
    runtime::executor().spawn(working).detach();
}

/// Writes the shaped text in the field that someone types in, with the caret where it belongs.
fn write_shaped(formatted: String, caret_in: impl FnOnce(&str, usize) -> usize + 'static) {
    in_window(move |window, cx| {
        let Some(focus) = window.focused(cx) else {
            return;
        };
        let Some(text) = text_of(&focus) else {
            return;
        };
        text.update(cx, |state, cx| {
            let caret = state.selected_range().end;
            let target = caret_in(&formatted, caret).min(formatted.len());
            state.set_value(formatted, window, cx);
            state.set_selected_range(target..target, cx);
        });
    });
}

#[derive(Clone, Copy)]
pub struct PaymentInputs {
    card_type: Signal<Option<CardType>>,
    card_number: TiedField,
    expiry_date: TiedField,
    cvc: TiedField,
    today: Signal<Option<CalendarDate>>,
}

#[track_caller]
pub fn use_payment_inputs(window: &mut Window, cx: &mut App) -> PaymentInputs {
    let card_type = use_signal(window, cx, || None);
    let card_number = use_tied_field(window, cx);
    let expiry_date = use_tied_field(window, cx);
    let cvc = use_tied_field(window, cx);
    let today = use_today(window, cx);
    PaymentInputs {
        card_type,
        card_number,
        expiry_date,
        cvc,
        today,
    }
}

impl PaymentInputs {
    pub fn card_type(self) -> Option<CardType> {
        self.card_type.get()
    }

    pub fn card_number(self) -> Option<String> {
        self.card_number.value.get()
    }

    pub fn expiry_date(self) -> Option<String> {
        self.expiry_date.value.get()
    }

    pub fn cvc(self) -> Option<String> {
        self.cvc.value.get()
    }

    pub fn card_number_placeholder(self) -> &'static str {
        CARD_NUMBER_FIELD.placeholder
    }

    pub fn expiry_date_placeholder(self) -> &'static str {
        EXPIRY_DATE_FIELD.placeholder
    }

    pub fn cvc_placeholder(self) -> &'static str {
        cvc_placeholder_of(self.card_type.get())
    }

    pub fn card_number_attributes(self, id: &str) -> Attributes {
        self.card_number
            .attributes(id, CARD_NUMBER_FIELD, move |key| {
                refuses_card_number_key(key, &self.card_number.shown_now())
            })
    }

    pub fn expiry_date_attributes(self, id: &str) -> Attributes {
        self.expiry_date
            .attributes(id, EXPIRY_DATE_FIELD, move |key| {
                refuses_expiry_date_key(key, &self.expiry_date.shown_now())
            })
    }

    pub fn cvc_attributes(self, id: &str) -> Attributes {
        self.cvc.attributes(id, CVC_FIELD, move |key| {
            let card = *self.card_type.peek();
            refuses_cvc_key(key, &self.cvc.shown_now(), card)
        })
    }

    pub fn mount_card_number(self) {
        self.card_number.show(String::new());
    }

    pub fn mount_expiry_date(self) {
        self.expiry_date.show(String::new());
    }

    pub fn mount_cvc(self) {
        self.cvc.show(String::new());
    }

    pub fn change_card_number(self, event: FormEvent) {
        let typed = event.value();
        let card_number = without_whitespace(&typed);
        self.card_type.set(card_type_of(&card_number));
        let formatted = format_card_number(&card_number);
        self.card_number.show(formatted.clone());
        write_shaped(formatted, caret_after_format);
        let error = card_number_error(&card_number);
        if error.is_none() {
            self.expiry_date.focus();
        }
    }

    pub fn change_expiry_date(self, event: FormEvent) {
        let typed = event.value();
        let before = self.expiry_date.shown_now();
        let inserts = typed.len() > before.len();
        let formatted = format_expiry(&typed, inserts);
        self.expiry_date.show(formatted.clone());
        write_shaped(formatted.clone(), |formatted, _| formatted.len());
        let Some(today) = *self.today.peek() else {
            return;
        };
        let error = expiry_date_error(&formatted, today);
        if error.is_none() {
            self.cvc.focus();
        }
    }

    pub fn change_cvc(self, event: FormEvent) {
        self.cvc.show(event.value());
    }

    pub fn leave_expiry_date(self, event: KeyDownEvent) {
        let key = web_key(&event.keystroke);
        let goes_back = steps_back(&key, &self.expiry_date.shown_now());
        if goes_back {
            self.card_number.focus();
        }
    }

    pub fn leave_cvc(self, event: KeyDownEvent) {
        let key = web_key(&event.keystroke);
        let goes_back = steps_back(&key, &self.cvc.shown_now());
        if goes_back {
            self.expiry_date.focus();
        }
    }
}

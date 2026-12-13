//! react-payment-inputs' `usePaymentInputs`, for Dioxus: the card number,
//! expiry date and security code fields of a payment form, wired as the
//! library wires them.
//!
//! ```ignore
//! use ndekoui_dioxus::payment_inputs::use_payment_inputs;
//!
//! let payment = use_payment_inputs();
//! rsx! {
//!     Input {
//!         id: "card-number",
//!         value: payment.card_number(),
//!         oninput: move |event| payment.change_card_number(event),
//!         attributes: payment.card_number_attributes("card-number"),
//!     }
//! }
//! ```
//!
//! The number shows in groups as it is typed, with the caret kept in
//! place, and its type names the security code and sets its length. The
//! expiry date reads `MM / YY`. Each field refuses the keys that type no
//! digit or go past its length. A number or a date that becomes valid
//! sends the focus to the next field, and Backspace in an empty field
//! sends it back. A form without one of the fields skips it.
//!
//! Dioxus writes an input's `value` again each time it draws it, so the
//! hook holds what each field shows and the field takes it as its
//! `value`. It holds nothing until the field is first changed, so the
//! server draws no `value`, as the library leaves the input's value alone
//! until then. Dioxus hands events to a component through its props, so each
//! field also takes the hook's `oninput` and `onkeydown` handlers; its
//! attributes carry its `keypress` listener. The hook finds a field by
//! the id its attributes were given, to focus it and put its caret back
//! through `document::eval`. A field mounted again, as its dialog opens
//! again, starts empty, as an input nobody holds does: its `mount_*`
//! handler empties what the hook holds for it.

use dioxus::prelude::*;
use ndekoui_core::date::CalendarDate;
use ndekoui_core::payment_card::{
    CARD_NUMBER_FIELD, CVC_FIELD, CardType, EXPIRY_DATE_FIELD, FIELD_TYPE, FieldAttributes,
    caret_after_format, card_number_error, card_type_of, cvc_placeholder_of, expiry_date_error,
    format_card_number, format_expiry, refuses_card_number_key, refuses_cvc_key,
    refuses_expiry_date_key, steps_back, without_whitespace,
};

use crate::date::use_today;

/// Puts the caret where it arrives in the input whose id arrives, once
/// the next frame starts, unless the focus has moved on.
const PUT_CARET_BACK: &str = r#"
const [fieldId, caret] = await dioxus.recv();
requestAnimationFrame(() => {
  const field = document.getElementById(fieldId);
  if (!field || document.activeElement !== field) {
    return;
  }
  field.setSelectionRange(caret, caret);
});
"#;

/// Focuses the input whose id arrives.
const FOCUS_FIELD: &str = r#"
const fieldId = await dioxus.recv();
const field = document.getElementById(fieldId);
if (field) {
  field.focus();
}
"#;

/// A field the hook holds: the id of its input, as React's ref finds it,
/// and what it shows, none until it is first changed.
#[derive(Clone, Copy)]
struct TiedField {
    id: CopyValue<Option<String>>,
    value: Signal<Option<String>>,
}

fn use_tied_field() -> TiedField {
    let id = use_hook(|| CopyValue::new(None));
    let value = use_signal(|| None);
    TiedField { id, value }
}

impl TiedField {
    /// Ties the field to the input with id `id`.
    fn tie(self, id: &str) {
        let is_tied = self.id.peek().as_deref() == Some(id);
        if is_tied {
            return;
        }
        let mut tied = self.id;
        tied.set(Some(id.to_string()));
    }

    fn show(self, value: String) {
        let mut shown = self.value;
        shown.set(Some(value));
    }

    fn shown_now(self) -> String {
        let shown = self.value.peek().clone();
        shown.unwrap_or_default()
    }

    /// Focuses the field's input, when the form has it.
    fn focus(self) {
        let id = self.id.peek().clone();
        let Some(id) = id else {
            return;
        };
        let script = document::eval(FOCUS_FIELD);
        let _ = script.send(id);
    }
}

/// The card fields of a payment form, as `usePaymentInputs` wires them.
#[derive(Clone, Copy)]
pub struct PaymentInputs {
    card_type: Signal<Option<CardType>>,
    card_number: TiedField,
    expiry_date: TiedField,
    cvc: TiedField,
    today: Signal<Option<CalendarDate>>,
}

/// react-payment-inputs' `usePaymentInputs`. Give each field its value,
/// its attributes and its handlers.
pub fn use_payment_inputs() -> PaymentInputs {
    let card_type = use_signal(|| None);
    let card_number = use_tied_field();
    let expiry_date = use_tied_field();
    let cvc = use_tied_field();
    let today = use_today();
    PaymentInputs {
        card_type,
        card_number,
        expiry_date,
        cvc,
        today,
    }
}

impl PaymentInputs {
    /// The type of the number typed so far, as `meta.cardType` reads it.
    pub fn card_type(self) -> Option<CardType> {
        self.card_type.cloned()
    }

    /// What the card number input shows, none until it is first changed.
    pub fn card_number(self) -> Option<String> {
        self.card_number.value.cloned()
    }

    /// What the expiry date input shows, none until it is first changed.
    pub fn expiry_date(self) -> Option<String> {
        self.expiry_date.value.cloned()
    }

    /// What the security code input shows, none until it is first changed.
    pub fn cvc(self) -> Option<String> {
        self.cvc.value.cloned()
    }

    /// The attributes `getCardNumberProps` gives the card number input
    /// with id `id`, which ties the hook to it.
    pub fn card_number_attributes(self, id: &str) -> Vec<Attribute> {
        self.card_number.tie(id);
        let key_press = dioxus_elements::events::onkeypress(move |event: KeyboardEvent| {
            self.press_card_number_key(&event);
        });
        let mut attributes = attributes_of(CARD_NUMBER_FIELD, CARD_NUMBER_FIELD.placeholder);
        attributes.push(key_press);
        attributes
    }

    /// The attributes `getExpiryDateProps` gives the expiry date input
    /// with id `id`, which ties the hook to it.
    pub fn expiry_date_attributes(self, id: &str) -> Vec<Attribute> {
        self.expiry_date.tie(id);
        let key_press = dioxus_elements::events::onkeypress(move |event: KeyboardEvent| {
            self.press_expiry_date_key(&event);
        });
        let mut attributes = attributes_of(EXPIRY_DATE_FIELD, EXPIRY_DATE_FIELD.placeholder);
        attributes.push(key_press);
        attributes
    }

    /// The attributes `getCVCProps` gives the security code input with id
    /// `id`, which ties the hook to it. Its placeholder follows the card
    /// type.
    pub fn cvc_attributes(self, id: &str) -> Vec<Attribute> {
        self.cvc.tie(id);
        let key_press = dioxus_elements::events::onkeypress(move |event: KeyboardEvent| {
            self.press_cvc_key(&event);
        });
        let card = self.card_type.cloned();
        let placeholder = cvc_placeholder_of(card);
        let mut attributes = attributes_of(CVC_FIELD, placeholder);
        attributes.push(key_press);
        attributes
    }

    /// The card number input has mounted again, empty.
    pub fn mount_card_number(self) {
        self.card_number.show(String::new());
    }

    /// The expiry date input has mounted again, empty.
    pub fn mount_expiry_date(self) {
        self.expiry_date.show(String::new());
    }

    /// The security code input has mounted again, empty.
    pub fn mount_cvc(self) {
        self.cvc.show(String::new());
    }

    /// The card number input's `oninput`: shows the number in groups,
    /// reads its type, puts the caret back, and sends the focus on once
    /// the number is valid.
    pub fn change_card_number(self, event: FormEvent) {
        let typed = event.value();
        let card_number = without_whitespace(&typed);
        let caret = page::caret_of(&event);
        let card = card_type_of(&card_number);
        let mut card_type = self.card_type;
        card_type.set(card);
        let formatted = format_card_number(&card_number);
        self.card_number.show(formatted.clone());
        if let Some(caret) = caret {
            self.put_caret_back(&formatted, caret);
        }
        let error = card_number_error(&card_number);
        if error.is_none() {
            self.expiry_date.focus();
        }
    }

    /// The expiry date input's `oninput`: shows the date as `MM / YY`, and
    /// sends the focus on once it names a month from this one on.
    pub fn change_expiry_date(self, event: FormEvent) {
        let typed = event.value();
        let before = self.expiry_date.shown_now();
        let inserts = page::inserts_text(&event, &typed, &before);
        let formatted = format_expiry(&typed, inserts);
        self.expiry_date.show(formatted.clone());
        let today = *self.today.peek();
        let Some(today) = today else {
            return;
        };
        let error = expiry_date_error(&formatted, today);
        if error.is_none() {
            self.cvc.focus();
        }
    }

    /// The security code input's `oninput`.
    pub fn change_cvc(self, event: FormEvent) {
        let typed = event.value();
        self.cvc.show(typed);
    }

    /// The expiry date input's `onkeydown`: Backspace in the empty field
    /// goes back to the card number.
    pub fn leave_expiry_date(self, event: KeyboardEvent) {
        let key = event.key().to_string();
        let shown = self.expiry_date.shown_now();
        let goes_back = steps_back(&key, &shown);
        if goes_back {
            self.card_number.focus();
        }
    }

    /// The security code input's `onkeydown`: Backspace in the empty field
    /// goes back to the expiry date.
    pub fn leave_cvc(self, event: KeyboardEvent) {
        let key = event.key().to_string();
        let shown = self.cvc.shown_now();
        let goes_back = steps_back(&key, &shown);
        if goes_back {
            self.expiry_date.focus();
        }
    }

    fn put_caret_back(self, formatted: &str, caret: usize) {
        let id = self.card_number.id.peek().clone();
        let Some(id) = id else {
            return;
        };
        let target = caret_after_format(formatted, caret);
        let script = document::eval(PUT_CARET_BACK);
        let _ = script.send((id, target));
    }

    fn press_card_number_key(self, event: &KeyboardEvent) {
        let key = event.key().to_string();
        let shown = self.card_number.shown_now();
        let refuses = refuses_card_number_key(&key, &shown);
        if refuses {
            event.prevent_default();
        }
    }

    fn press_expiry_date_key(self, event: &KeyboardEvent) {
        let key = event.key().to_string();
        let shown = self.expiry_date.shown_now();
        let refuses = refuses_expiry_date_key(&key, &shown);
        if refuses {
            event.prevent_default();
        }
    }

    fn press_cvc_key(self, event: &KeyboardEvent) {
        let key = event.key().to_string();
        let shown = self.cvc.shown_now();
        let card = *self.card_type.peek();
        let refuses = refuses_cvc_key(&key, &shown, card);
        if refuses {
            event.prevent_default();
        }
    }
}

/// The attributes the library gives a field, with `placeholder`.
fn attributes_of(field: FieldAttributes, placeholder: &'static str) -> Vec<Attribute> {
    vec![
        Attribute::new("aria-label", field.aria_label, None, false),
        Attribute::new("autocomplete", field.autocomplete, None, false),
        Attribute::new("name", field.name, None, false),
        Attribute::new("placeholder", placeholder, None, false),
        Attribute::new("type", FIELD_TYPE, None, false),
    ]
}

/// What the browser's input event tells, read by name.
#[cfg(target_arch = "wasm32")]
mod page {
    use dioxus::prelude::FormEvent;
    use js_sys::Reflect;
    use js_sys::wasm_bindgen::JsValue;

    fn property_of(object: &JsValue, name: &str) -> Option<JsValue> {
        let key = JsValue::from_str(name);
        let value = Reflect::get(object, &key).ok()?;
        let is_missing = value.is_undefined();
        let is_null = value.is_null();
        if is_missing || is_null {
            return None;
        }
        Some(value)
    }

    /// Where the caret is in the input the event went to, in UTF-16
    /// units, before the hook writes the input again.
    pub(super) fn caret_of(event: &FormEvent) -> Option<usize> {
        let page_event = event.downcast::<web_sys::Event>()?;
        let target = property_of(page_event.as_ref(), "target")?;
        let caret = property_of(&target, "selectionStart")?;
        let caret = caret.as_f64()?;
        Some(caret as usize)
    }

    /// Whether the event typed text, as React's `nativeEvent.data` tells
    /// it: a deletion types none, and neither does an event that is no
    /// `InputEvent`, as autofill's.
    pub(super) fn inserts_text(event: &FormEvent, _typed: &str, _before: &str) -> bool {
        let Some(page_event) = event.downcast::<web_sys::Event>() else {
            return false;
        };
        let data = property_of(page_event.as_ref(), "data");
        let text = data.and_then(|data| data.as_string());
        text.is_some_and(|text| !text.is_empty())
    }
}

/// Off the page the browser's event cannot be read.
#[cfg(not(target_arch = "wasm32"))]
mod page {
    use dioxus::prelude::FormEvent;

    /// The caret cannot be read: it stays where the input puts it.
    pub(super) fn caret_of(_event: &FormEvent) -> Option<usize> {
        None
    }

    /// A value no longer than the one shown before was a deletion.
    pub(super) fn inserts_text(_event: &FormEvent, typed: &str, before: &str) -> bool {
        typed.len() > before.len()
    }
}

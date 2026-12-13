//! react-payment-inputs' `usePaymentInputs`, for Leptos: the card number,
//! expiry date and security code fields of a payment form, wired as the
//! library wires them.
//!
//! ```ignore
//! use ndekoui_leptos::payment_inputs::use_payment_inputs;
//!
//! let payment = use_payment_inputs();
//! view! {
//!     <input {..payment.card_number_props()} id="card-number" />
//!     <input {..payment.expiry_date_props()} id="expiry-date" />
//!     <input {..payment.cvc_props()} id="cvc" />
//! }
//! ```
//!
//! Each field keeps what the user types, as an input nobody holds. The
//! number shows in groups as it is typed, with the caret kept in place,
//! and its type names the security code and sets its length. The expiry
//! date reads `MM / YY`. Each field refuses the keys that type no digit or
//! go past its length. A number or a date that becomes valid sends the
//! focus to the next field, and Backspace in an empty field sends it back.
//! A form without one of the fields skips it.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::tachys::html::attribute::Attribute;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::event::on;
use leptos::tachys::html::node_ref::node_ref;
use leptos::wasm_bindgen::JsValue;
use ndekoui_core::date::CalendarDate;
use ndekoui_core::payment_card::{
    CARD_NUMBER_FIELD, CVC_FIELD, CardType, EXPIRY_DATE_FIELD, FIELD_TYPE, caret_after_format,
    card_number_error, card_type_of, cvc_placeholder_of, expiry_date_error, format_card_number,
    format_expiry, refuses_card_number_key, refuses_cvc_key, refuses_expiry_date_key, steps_back,
    without_whitespace,
};
use web_sys::{Element, HtmlInputElement};

use crate::date::use_today;

/// The property of an input event that holds the text it typed.
const INSERTED_DATA: &str = "data";

/// The card fields of a payment form, as `usePaymentInputs` wires them.
#[derive(Clone, Copy)]
pub struct PaymentInputs {
    card_type: RwSignal<Option<CardType>>,
    card_number: NodeRef<html::Input>,
    expiry_date: NodeRef<html::Input>,
    cvc: NodeRef<html::Input>,
    today: Signal<Option<CalendarDate>>,
}

/// react-payment-inputs' `usePaymentInputs`. Spread each field's props
/// onto its input.
pub fn use_payment_inputs() -> PaymentInputs {
    PaymentInputs {
        card_type: RwSignal::new(None),
        card_number: NodeRef::new(),
        expiry_date: NodeRef::new(),
        cvc: NodeRef::new(),
        today: use_today(),
    }
}

impl PaymentInputs {
    /// The type of the number typed so far, as `meta.cardType` reads it.
    pub fn card_type(self) -> Option<CardType> {
        self.card_type.get()
    }

    /// What `getCardNumberProps` hands the card number input: its
    /// attributes, its ref, and the handlers that write the number in
    /// groups and refuse the keys it takes no more of.
    pub fn card_number_props(self) -> impl Attribute {
        let field = CARD_NUMBER_FIELD;
        let change = move |_: ev::Event| self.change_card_number();
        let key_press = move |event: ev::KeyboardEvent| self.press_card_number_key(&event);
        (
            custom_attribute("aria-label", field.aria_label),
            custom_attribute("autocomplete", field.autocomplete),
            custom_attribute("name", field.name),
            custom_attribute("placeholder", field.placeholder),
            custom_attribute("type", FIELD_TYPE),
            node_ref::<html::Input, _>(self.card_number),
            on(ev::input, change),
            on(ev::keypress, key_press),
        )
    }

    /// What `getExpiryDateProps` hands the expiry date input.
    pub fn expiry_date_props(self) -> impl Attribute {
        let field = EXPIRY_DATE_FIELD;
        let change = move |event: ev::Event| self.change_expiry_date(&event);
        let key_down = move |event: ev::KeyboardEvent| {
            step_back(&event, self.expiry_date, self.card_number);
        };
        let key_press = move |event: ev::KeyboardEvent| self.press_expiry_date_key(&event);
        (
            custom_attribute("aria-label", field.aria_label),
            custom_attribute("autocomplete", field.autocomplete),
            custom_attribute("name", field.name),
            custom_attribute("placeholder", field.placeholder),
            custom_attribute("type", FIELD_TYPE),
            node_ref::<html::Input, _>(self.expiry_date),
            on(ev::input, change),
            on(ev::keydown, key_down),
            on(ev::keypress, key_press),
        )
    }

    /// What `getCVCProps` hands the security code input. Its placeholder
    /// follows the card type.
    pub fn cvc_props(self) -> impl Attribute {
        let field = CVC_FIELD;
        let card_type = self.card_type;
        let placeholder = move || cvc_placeholder_of(card_type.get());
        let key_down = move |event: ev::KeyboardEvent| {
            step_back(&event, self.cvc, self.expiry_date);
        };
        let key_press = move |event: ev::KeyboardEvent| self.press_cvc_key(&event);
        (
            custom_attribute("aria-label", field.aria_label),
            custom_attribute("autocomplete", field.autocomplete),
            custom_attribute("name", field.name),
            custom_attribute("placeholder", placeholder),
            custom_attribute("type", FIELD_TYPE),
            node_ref::<html::Input, _>(self.cvc),
            on(ev::keydown, key_down),
            on(ev::keypress, key_press),
        )
    }

    /// Writes the number again in groups, reads its type, puts the caret
    /// back in the next frame, and sends the focus on once the number is
    /// valid.
    fn change_card_number(self) {
        let Some(field) = self.card_number.get_untracked() else {
            return;
        };
        let typed = field.value();
        let card_number = without_whitespace(&typed);
        let caret = field.selection_start().ok().flatten();
        let card = card_type_of(&card_number);
        self.card_type.set(card);
        let formatted = format_card_number(&card_number);
        field.set_value(&formatted);
        if let Some(caret) = caret {
            put_caret_back(field, caret);
        }
        let error = card_number_error(&card_number);
        if error.is_none() {
            focus(self.expiry_date);
        }
    }

    fn press_card_number_key(self, event: &ev::KeyboardEvent) {
        let Some(field) = self.card_number.get_untracked() else {
            return;
        };
        let key = event.key();
        let value = field.value();
        let refuses = refuses_card_number_key(&key, &value);
        if refuses {
            event.prevent_default();
        }
    }

    /// Writes the date again as `MM / YY`, and sends the focus on once it
    /// names a month from this one on.
    fn change_expiry_date(self, event: &ev::Event) {
        let Some(field) = self.expiry_date.get_untracked() else {
            return;
        };
        let typed = field.value();
        let inserts = inserts_text(event);
        let formatted = format_expiry(&typed, inserts);
        field.set_value(&formatted);
        let Some(today) = self.today.get_untracked() else {
            return;
        };
        let error = expiry_date_error(&formatted, today);
        if error.is_none() {
            focus(self.cvc);
        }
    }

    fn press_expiry_date_key(self, event: &ev::KeyboardEvent) {
        let Some(field) = self.expiry_date.get_untracked() else {
            return;
        };
        let key = event.key();
        let value = field.value();
        let refuses = refuses_expiry_date_key(&key, &value);
        if refuses {
            event.prevent_default();
        }
    }

    fn press_cvc_key(self, event: &ev::KeyboardEvent) {
        let Some(field) = self.cvc.get_untracked() else {
            return;
        };
        let key = event.key();
        let value = field.value();
        let card = self.card_type.get_untracked();
        let refuses = refuses_cvc_key(&key, &value, card);
        if refuses {
            event.prevent_default();
        }
    }
}

/// Whether the input event typed text, as React's `nativeEvent.data`
/// tells it: a deletion types none, and neither does an event that is no
/// `InputEvent`, as autofill's.
fn inserts_text(event: &ev::Event) -> bool {
    let key = JsValue::from_str(INSERTED_DATA);
    let data = js_sys::Reflect::get(event, &key).ok();
    let text = data.and_then(|data| data.as_string());
    text.is_some_and(|text| !text.is_empty())
}

fn is_focused(field: &HtmlInputElement) -> bool {
    let active = document().active_element();
    let element: &Element = field.as_ref();
    active.as_ref() == Some(element)
}

/// Puts the caret back where it was once the next frame starts, one
/// further past a space, unless the focus has moved on.
fn put_caret_back(field: HtmlInputElement, caret: u32) {
    request_animation_frame(move || {
        let is_still_focused = is_focused(&field);
        if !is_still_focused {
            return;
        }
        let Ok(caret) = usize::try_from(caret) else {
            return;
        };
        let shown = field.value();
        let target = caret_after_format(&shown, caret);
        let Ok(target) = u32::try_from(target) else {
            return;
        };
        let _ = field.set_selection_range(target, target);
    });
}

/// Focuses the field `node` holds, when the form has it.
fn focus(node: NodeRef<html::Input>) {
    let Some(field) = node.get_untracked() else {
        return;
    };
    let _ = field.focus();
}

/// Backspace in the empty field `from` sends the focus to `to`.
fn step_back(event: &ev::KeyboardEvent, from: NodeRef<html::Input>, to: NodeRef<html::Input>) {
    let Some(field) = from.get_untracked() else {
        return;
    };
    let key = event.key();
    let value = field.value();
    let goes_back = steps_back(&key, &value);
    if goes_back {
        focus(to);
    }
}

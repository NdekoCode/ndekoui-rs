use dioxus::prelude::*;
use ndekoui_core::date::CalendarDate;
use ndekoui_core::payment_card::{
    CARD_NUMBER_FIELD, CVC_FIELD, CardType, EXPIRY_DATE_FIELD, FIELD_TYPE, FieldAttributes,
    card_number_error, card_type_of, caret_after_format, cvc_placeholder_of, expiry_date_error,
    format_card_number, format_expiry, refuses_card_number_key, refuses_cvc_key,
    refuses_expiry_date_key, steps_back, without_whitespace,
};

use crate::date::use_today;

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

const FOCUS_FIELD: &str = r#"
const fieldId = await dioxus.recv();
const field = document.getElementById(fieldId);
if (field) {
  field.focus();
}
"#;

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

    fn focus(self) {
        let id = self.id.peek().clone();
        let Some(id) = id else {
            return;
        };
        let script = document::eval(FOCUS_FIELD);
        let _ = script.send(id);
    }
}

#[derive(Clone, Copy)]
pub struct PaymentInputs {
    card_type: Signal<Option<CardType>>,
    card_number: TiedField,
    expiry_date: TiedField,
    cvc: TiedField,
    today: Signal<Option<CalendarDate>>,
}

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
    pub fn card_type(self) -> Option<CardType> {
        self.card_type.cloned()
    }

    pub fn card_number(self) -> Option<String> {
        self.card_number.value.cloned()
    }

    pub fn expiry_date(self) -> Option<String> {
        self.expiry_date.value.cloned()
    }

    pub fn cvc(self) -> Option<String> {
        self.cvc.value.cloned()
    }

    pub fn card_number_attributes(self, id: &str) -> Vec<Attribute> {
        self.card_number.tie(id);
        let key_press = dioxus_elements::events::onkeypress(move |event: KeyboardEvent| {
            self.press_card_number_key(&event);
        });
        let mut attributes = attributes_of(CARD_NUMBER_FIELD, CARD_NUMBER_FIELD.placeholder);
        attributes.push(key_press);
        attributes
    }

    pub fn expiry_date_attributes(self, id: &str) -> Vec<Attribute> {
        self.expiry_date.tie(id);
        let key_press = dioxus_elements::events::onkeypress(move |event: KeyboardEvent| {
            self.press_expiry_date_key(&event);
        });
        let mut attributes = attributes_of(EXPIRY_DATE_FIELD, EXPIRY_DATE_FIELD.placeholder);
        attributes.push(key_press);
        attributes
    }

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

    pub fn change_cvc(self, event: FormEvent) {
        let typed = event.value();
        self.cvc.show(typed);
    }

    pub fn leave_expiry_date(self, event: KeyboardEvent) {
        let key = event.key().to_string();
        let shown = self.expiry_date.shown_now();
        let goes_back = steps_back(&key, &shown);
        if goes_back {
            self.card_number.focus();
        }
    }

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

fn attributes_of(field: FieldAttributes, placeholder: &'static str) -> Vec<Attribute> {
    vec![
        Attribute::new("aria-label", field.aria_label, None, false),
        Attribute::new("autocomplete", field.autocomplete, None, false),
        Attribute::new("name", field.name, None, false),
        Attribute::new("placeholder", placeholder, None, false),
        Attribute::new("type", FIELD_TYPE, None, false),
    ]
}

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

    pub(super) fn caret_of(event: &FormEvent) -> Option<usize> {
        let page_event = event.downcast::<web_sys::Event>()?;
        let target = property_of(page_event.as_ref(), "target")?;
        let caret = property_of(&target, "selectionStart")?;
        let caret = caret.as_f64()?;
        Some(caret as usize)
    }

    pub(super) fn inserts_text(event: &FormEvent, _typed: &str, _before: &str) -> bool {
        let Some(page_event) = event.downcast::<web_sys::Event>() else {
            return false;
        };
        let data = property_of(page_event.as_ref(), "data");
        let text = data.and_then(|data| data.as_string());
        text.is_some_and(|text| !text.is_empty())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    use dioxus::prelude::FormEvent;

    pub(super) fn caret_of(_event: &FormEvent) -> Option<usize> {
        None
    }

    pub(super) fn inserts_text(_event: &FormEvent, typed: &str, before: &str) -> bool {
        typed.len() > before.len()
    }
}

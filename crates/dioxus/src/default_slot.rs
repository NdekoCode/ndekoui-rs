//! The `data-slot` a styled part writes unless its caller gives one, as
//! React's `<Primitive data-slot='name' {...props} />` lets the caller's
//! `data-slot` win.
//!
//! ```ignore
//! use ndekoui_dioxus::default_slot::with_default_slot;
//!
//! let attributes = with_default_slot(attributes, "collapsible-trigger");
//! rsx! { CollapsibleTriggerPrimitive { attributes, {children} } }
//! ```

use dioxus::prelude::*;

/// The attribute the slot fills.
const SLOT_ATTRIBUTE: &str = "data-slot";

/// Whether `attribute` is a `data-slot`.
fn is_slot(attribute: &Attribute) -> bool {
    attribute.name == SLOT_ATTRIBUTE
}

/// The caller's `attributes`, with the part's own `data-slot` `name` added
/// unless the caller gave one.
pub fn with_default_slot(attributes: Vec<Attribute>, name: &'static str) -> Vec<Attribute> {
    let is_given = attributes.iter().any(is_slot);
    let mut attributes = attributes;
    if is_given {
        return attributes;
    }
    let slot = Attribute::new(SLOT_ATTRIBUTE, name, None, false);
    attributes.push(slot);
    attributes
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::AttributeValue;

    /// The values of the `data-slot` attributes in `attributes`.
    fn slots_of(attributes: Vec<Attribute>) -> Vec<AttributeValue> {
        let slots = attributes.into_iter().filter(is_slot);
        slots.map(|attribute| attribute.value).collect()
    }

    /// A text attribute value.
    fn text(value: &str) -> AttributeValue {
        AttributeValue::Text(value.to_string())
    }

    #[test]
    fn adds_its_own_slot() {
        let other = Attribute::new("data-state", "open", None, false);
        let attributes = with_default_slot(vec![other], "trigger");
        assert_eq!(slots_of(attributes), vec![text("trigger")]);
    }

    #[test]
    fn keeps_the_caller_slot() {
        let given = Attribute::new(SLOT_ATTRIBUTE, "source-trigger", None, false);
        let attributes = with_default_slot(vec![given], "trigger");
        assert_eq!(slots_of(attributes), vec![text("source-trigger")]);
    }
}

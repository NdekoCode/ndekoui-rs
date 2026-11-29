//! The `data-slot` a styled part writes unless its caller gives one, as
//! React's `<Primitive data-slot='name' {...props} />` lets the caller's
//! `data-slot` win.
//!
//! ```ignore
//! use ndekoui_leptos::default_slot::DefaultSlot;
//!
//! let slot = DefaultSlot::new("collapsible-trigger");
//! slot.wrap(view! {
//!     <CollapsibleTriggerPrimitive attr:data-slot=slot.value()>
//!         {children()}
//!     </CollapsibleTriggerPrimitive>
//! })
//! ```

use leptos::prelude::*;
use leptos::tachys::html::attribute::any_attribute::AnyAttribute;
use leptos::tachys::html::attribute::{Attribute, NamedAttributeKey};
use leptos::tachys::hydration::Cursor;
use leptos::tachys::ssr::StreamBuilder;
use leptos::tachys::view::add_attr::AddAnyAttr;
use leptos::tachys::view::{Position, PositionState, Render, RenderHtml};

/// The attribute the slot fills.
const SLOT_ATTRIBUTE: &str = "data-slot";

/// Whether `key` names the `data-slot` attribute.
fn is_slot_key(key: &NamedAttributeKey) -> bool {
    let NamedAttributeKey::Attribute(name) = key else {
        return false;
    };
    name == SLOT_ATTRIBUTE
}

/// Whether `attribute` holds a `data-slot`.
fn gives_slot<A: Attribute>(attribute: &A) -> bool {
    let keys = attribute.keys();
    keys.iter().any(is_slot_key)
}

/// A part's own `data-slot`, which the caller's `attr:data-slot` replaces.
#[derive(Clone, Copy)]
pub struct DefaultSlot {
    name: &'static str,
    is_given: StoredValue<bool>,
}

impl DefaultSlot {
    /// The slot `name`, until the caller gives its own.
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            is_given: StoredValue::new(false),
        }
    }

    /// The value of the part's own `data-slot` attribute: its name, or
    /// none once the caller gave one.
    pub fn value(self) -> impl Fn() -> Option<&'static str> + Clone + Send + Sync + 'static {
        move || {
            let is_given = self.is_given.get_value();
            if is_given {
                return None;
            }
            Some(self.name)
        }
    }

    /// The part's view, which hears the attributes its caller adds.
    pub fn wrap<V>(self, view: V) -> SlotView<V> {
        SlotView { view, slot: self }
    }
}

/// A part's view that notes when its caller gives a `data-slot`.
pub struct SlotView<V> {
    view: V,
    slot: DefaultSlot,
}

impl<V: Render> Render for SlotView<V> {
    type State = V::State;

    fn build(self) -> Self::State {
        self.view.build()
    }

    fn rebuild(self, state: &mut Self::State) {
        self.view.rebuild(state);
    }
}

impl<V: AddAnyAttr> AddAnyAttr for SlotView<V> {
    type Output<SomeNewAttr: Attribute> = SlotView<V::Output<SomeNewAttr>>;

    fn add_any_attr<NewAttr: Attribute>(self, attr: NewAttr) -> Self::Output<NewAttr>
    where
        Self::Output<NewAttr>: RenderHtml,
    {
        let is_slot = gives_slot(&attr);
        if is_slot {
            self.slot.is_given.set_value(true);
        }
        let view = self.view.add_any_attr(attr);
        SlotView {
            view,
            slot: self.slot,
        }
    }
}

impl<V: RenderHtml> RenderHtml for SlotView<V> {
    type AsyncOutput = SlotView<V::AsyncOutput>;
    type Owned = SlotView<V::Owned>;

    const MIN_LENGTH: usize = V::MIN_LENGTH;

    fn dry_resolve(&mut self) {
        self.view.dry_resolve();
    }

    async fn resolve(self) -> Self::AsyncOutput {
        let view = self.view.resolve().await;
        SlotView {
            view,
            slot: self.slot,
        }
    }

    fn html_len(&self) -> usize {
        self.view.html_len()
    }

    fn to_html_with_buf(
        self,
        buf: &mut String,
        position: &mut Position,
        escape: bool,
        mark_branches: bool,
        extra_attrs: Vec<AnyAttribute>,
    ) {
        self.view
            .to_html_with_buf(buf, position, escape, mark_branches, extra_attrs);
    }

    fn to_html_async_with_buf<const OUT_OF_ORDER: bool>(
        self,
        buf: &mut StreamBuilder,
        position: &mut Position,
        escape: bool,
        mark_branches: bool,
        extra_attrs: Vec<AnyAttribute>,
    ) where
        Self: Sized,
    {
        self.view.to_html_async_with_buf::<OUT_OF_ORDER>(
            buf,
            position,
            escape,
            mark_branches,
            extra_attrs,
        );
    }

    fn hydrate<const FROM_SERVER: bool>(
        self,
        cursor: &Cursor,
        position: &PositionState,
    ) -> Self::State {
        self.view.hydrate::<FROM_SERVER>(cursor, position)
    }

    async fn hydrate_async(self, cursor: &Cursor, position: &PositionState) -> Self::State {
        self.view.hydrate_async(cursor, position).await
    }

    fn into_owned(self) -> Self::Owned {
        let view = self.view.into_owned();
        SlotView {
            view,
            slot: self.slot,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use leptos::tachys::html::attribute::custom::custom_attribute;

    #[test]
    fn notes_a_caller_slot() {
        let _owner = crate::owner_probe::start_owner();
        let slot = DefaultSlot::new("trigger");
        let value = slot.value();
        let wrapped = slot.wrap(());
        let given = custom_attribute(SLOT_ATTRIBUTE, "source-trigger");
        let _view = wrapped.add_any_attr(given);
        assert_eq!(value(), None);
    }

    #[test]
    fn keeps_its_own_slot_for_other_attributes() {
        let _owner = crate::owner_probe::start_owner();
        let slot = DefaultSlot::new("trigger");
        let value = slot.value();
        let wrapped = slot.wrap(());
        let other = custom_attribute("data-state", "open");
        let _view = wrapped.add_any_attr(other);
        assert_eq!(value(), Some("trigger"));
    }
}

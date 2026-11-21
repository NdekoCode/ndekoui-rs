//! The headless accordion: Base UI's `Accordion`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::accordion::{
//!     Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger,
//! };
//!
//! rsx! {
//!     Accordion { default_value: vec!["plan".to_owned()],
//!         AccordionItem { value: "plan",
//!             AccordionHeader {
//!                 AccordionTrigger { "Can I change my plan later?" }
//!             }
//!             AccordionPanel { "Yes." }
//!         }
//!     }
//! }
//! ```
//!
//! Each item is a collapsible whose panel is open while the root's value
//! holds the item's value. A single accordion keeps one item open at most;
//! `multiple` lets several stay open. The panel writes
//! `--accordion-panel-height` and `--accordion-panel-width` as it opens and
//! closes, as the collapsible's panel does. Base UI 1.9.0 gives the
//! triggers no arrow keys: Tab moves between them.

use dioxus::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::accordion::{ACCORDION_PANEL_VARIABLES, is_item_open, item_index, next_value};
use ndekoui_core::collapsible::{PartIdState, is_panel_hidden, registered_id};

use crate::button::{Button as ButtonPrimitive, bool_text, presence};
use crate::collapsible::{CollapsibleContext, PanelElement, use_collapsible_root};
use crate::id::use_id;

/// What the root shares with its items.
#[derive(Clone, Copy)]
struct AccordionContext {
    value: Signal<Vec<String>>,
    change_value: Callback<(String, bool)>,
    disabled: Signal<bool>,
    orientation: Signal<Orientation>,
    hidden_until_found: Signal<bool>,
    keep_mounted: Signal<bool>,
    /// The items' ids, in the order they came, for their `data-index`.
    items: Signal<Vec<String>>,
    is_mounted: Signal<bool>,
}

/// What an item shares with its header, trigger and panel, beside the
/// collapsible it opens.
#[derive(Clone, Copy)]
struct AccordionItemContext {
    accordion: AccordionContext,
    collapsible: CollapsibleContext,
    item_id: CopyValue<String>,
    default_trigger_id: CopyValue<String>,
    trigger_ids: Signal<PartIdState>,
}

/// What an item draws in the data attributes its parts share.
struct ItemState {
    orientation: &'static str,
    index: i32,
    is_open: bool,
    is_hidden: bool,
    is_disabled: bool,
}

impl AccordionItemContext {
    fn state(self) -> ItemState {
        let orientation = *self.accordion.orientation.read();
        let has_mounted = *self.accordion.is_mounted.read();
        let id = self.item_id.read();
        let items = self.accordion.items.read();
        let index = item_index(has_mounted, &items, &id);
        let is_open = *self.collapsible.open.read();
        let is_mounted = self.collapsible.transition.is_mounted();
        let is_hidden = is_panel_hidden(is_open, is_mounted);
        let is_disabled = *self.collapsible.disabled.read();
        ItemState {
            orientation: orientation.as_str(),
            index,
            is_open,
            is_hidden,
            is_disabled,
        }
    }

    /// The id the panel's `aria-labelledby` names.
    fn trigger_id(self) -> Option<String> {
        let generated = self.default_trigger_id.read();
        let ids = self.trigger_ids.read();
        ids.id_of(&generated)
    }
}

/// Base UI's `Accordion.Root`: a `<div>` that holds which items are open.
/// `value` holds the state for the caller, and `default_value` gives the
/// first one. Other attributes reach the `<div>` through `attributes`.
#[component]
pub fn Accordion(
    /// The values of the open items, when the caller holds the state.
    value: Option<Vec<String>>,
    /// The values of the items open at first, when the caller does not
    /// hold the state.
    #[props(default)]
    default_value: Vec<String>,
    /// Runs with the new values each time an item opens or closes.
    on_value_change: Option<EventHandler<Vec<String>>>,
    /// Whether several items may stay open at once.
    #[props(default)]
    multiple: bool,
    /// Whether every trigger ignores the user.
    #[props(default)]
    disabled: bool,
    /// Which way the items lie, down the page unless given.
    orientation: Option<Orientation>,
    /// Whether closed panels stay in the page as `hidden="until-found"`,
    /// unless a panel says otherwise.
    #[props(default)]
    hidden_until_found: bool,
    /// Whether closed panels stay in the page, hidden, unless a panel says
    /// otherwise.
    #[props(default)]
    keep_mounted: bool,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut held_value = use_signal(|| default_value);
    let held = held_value.read().clone();
    let open_values = value.unwrap_or(held);
    let lies = orientation.unwrap_or(Orientation::Vertical);
    let value_now = use_signal(|| open_values.clone());
    let multiple_now = use_signal(|| multiple);
    keep_current(value_now, open_values);
    keep_current(multiple_now, multiple);
    // Tells the caller, then keeps the new values, unless the caller holds
    // the state.
    let change_value = use_callback(move |(item, next_open): (String, bool)| {
        let current = value_now.peek().clone();
        let is_multiple = *multiple_now.peek();
        let next = next_value(&current, &item, next_open, is_multiple);
        if let Some(handler) = on_value_change {
            handler.call(next.clone());
        }
        held_value.set(next);
    });
    let context = use_context_provider(|| AccordionContext {
        value: value_now,
        change_value,
        disabled: Signal::new(disabled),
        orientation: Signal::new(lies),
        hidden_until_found: Signal::new(hidden_until_found),
        keep_mounted: Signal::new(keep_mounted),
        items: Signal::new(Vec::new()),
        is_mounted: Signal::new(false),
    });
    keep_current(context.disabled, disabled);
    keep_current(context.orientation, lies);
    keep_current(context.hidden_until_found, hidden_until_found);
    keep_current(context.keep_mounted, keep_mounted);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut is_mounted = context.is_mounted;
        is_mounted.set(true);
    });

    rsx! {
        div {
            "data-orientation": lies.as_str(),
            "data-disabled": presence(disabled),
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Accordion.Item`: a `<div>` around one header and its panel,
/// open while the root's value holds `value`. Other attributes reach the
/// `<div>` through `attributes`.
#[component]
pub fn AccordionItem(
    /// The item's value, in place of a generated one.
    #[props(into)]
    value: Option<String>,
    /// Whether the item's trigger ignores the user.
    #[props(default)]
    disabled: bool,
    /// Runs with the new state each time the item opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let accordion = use_context::<AccordionContext>();
    let fallback_value = use_id();
    let own_value = value.unwrap_or(fallback_value);
    let item_value = use_signal(|| own_value.clone());
    keep_current(item_value, own_value.clone());
    let is_open = is_item_open(&accordion.value.read(), &own_value);
    let root_disabled = *accordion.disabled.read();
    let is_disabled = disabled || root_disabled;
    // Tells the caller, then hands the change to the root.
    let change_open = use_callback(move |next_open: bool| {
        if let Some(handler) = on_open_change {
            handler.call(next_open);
        }
        let item = item_value.peek().clone();
        accordion.change_value.call((item, next_open));
    });
    let collapsible = use_collapsible_root(is_open, change_open, is_disabled);
    let default_trigger_id = use_id();
    let item = use_context_provider(|| AccordionItemContext {
        accordion,
        collapsible,
        // The generated trigger id stands for the item in the root's list.
        item_id: CopyValue::new(default_trigger_id.clone()),
        default_trigger_id: CopyValue::new(default_trigger_id),
        trigger_ids: Signal::new(PartIdState::Initial),
    });
    use_registered_item(item);
    let state = item.state();

    rsx! {
        div {
            "data-orientation": state.orientation,
            "data-disabled": presence(state.is_disabled),
            "data-hidden": presence(state.is_hidden),
            "data-index": state.index,
            "data-open": presence(state.is_open),
            "data-closed": presence(!state.is_open),
            class,
            ..attributes,
            {children}
        }
    }
}

/// Adds the item to the root's list once the page has it, and drops it
/// when it leaves, as Base UI's composite list does.
fn use_registered_item(item: AccordionItemContext) {
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let id = item.item_id.peek().clone();
        let mut items = item.accordion.items;
        items.write().push(id);
    });
    use_drop(move || {
        let Ok(id) = item.item_id.try_peek() else {
            return;
        };
        let id = id.clone();
        let mut items = item.accordion.items;
        let Ok(mut entries) = items.try_write() else {
            return;
        };
        entries.retain(|entry| *entry != id);
    });
}

/// Base UI's `Accordion.Header`: the `<h3>` around an item's trigger.
/// Other attributes reach the `<h3>` through `attributes`.
#[component]
pub fn AccordionHeader(
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let item = use_context::<AccordionItemContext>();
    let state = item.state();

    rsx! {
        h3 {
            "data-orientation": state.orientation,
            "data-disabled": presence(state.is_disabled),
            "data-hidden": presence(state.is_hidden),
            "data-index": state.index,
            "data-open": presence(state.is_open),
            "data-closed": presence(!state.is_open),
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Accordion.Trigger`: a `<button>` that opens and closes its
/// item's panel, with `aria-expanded` and, while open, `aria-controls`.
/// Other attributes reach the `<button>` through `attributes`.
#[component]
pub fn AccordionTrigger(
    /// Whether the trigger ignores the user, beside the item's `disabled`.
    #[props(default)]
    disabled: bool,
    /// The trigger's `id`, in place of the generated one.
    #[props(into)]
    id: Option<String>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let item = use_context::<AccordionItemContext>();
    let collapsible = item.collapsible;
    let state = item.state();
    let is_disabled = disabled || state.is_disabled;
    let own_id = registered_id(id);
    use_trigger_id(item, own_id.clone());
    let generated_id = item.default_trigger_id.peek().clone();
    let trigger_id = own_id.unwrap_or(generated_id);
    let controls = controls_of(state.is_open, collapsible.panel_id());

    rsx! {
        ButtonPrimitive {
            disabled: is_disabled,
            class,
            onclick: move |_| collapsible.toggle(),
            id: trigger_id,
            "aria-expanded": bool_text(state.is_open),
            "aria-controls": controls,
            "data-orientation": state.orientation,
            "data-hidden": presence(state.is_hidden),
            "data-index": state.index,
            "data-panel-open": presence(state.is_open),
            attributes,
            {children}
        }
    }
}

/// What the trigger's `aria-controls` names: the panel while it is open.
fn controls_of(is_open: bool, panel_id: Option<String>) -> Option<String> {
    if !is_open {
        return None;
    }
    panel_id
}

/// Registers the trigger's `id` with its item while the trigger part
/// lives, again each time the `id` changes, as Base UI's trigger does in a
/// layout effect.
fn use_trigger_id(item: AccordionItemContext, own_id: Option<String>) {
    let registered = use_hook(|| CopyValue::new(None::<Option<String>>));
    // Effects run once the page has the render, and never on the server.
    let register = use_reactive((&own_id,), move |(own_id,)| {
        let mut trigger_ids = item.trigger_ids;
        let mut ids = trigger_ids.peek().clone();
        let earlier = registered.peek().clone();
        if let Some(earlier) = earlier {
            ids = ids.left(earlier.as_deref());
        }
        ids = ids.entered(own_id.as_deref());
        let has_changed = *trigger_ids.peek() != ids;
        if has_changed {
            trigger_ids.set(ids);
        }
        let mut kept = registered;
        kept.set(Some(own_id));
    });
    use_effect(register);
    use_drop(move || {
        let Ok(earlier) = registered.try_peek() else {
            return;
        };
        let Some(earlier) = earlier.clone() else {
            return;
        };
        let mut trigger_ids = item.trigger_ids;
        let Ok(current) = trigger_ids.try_peek() else {
            return;
        };
        let next = current.left(earlier.as_deref());
        drop(current);
        trigger_ids.set(next);
    });
}

/// Base UI's `Accordion.Panel`: a `<div>` with the item's content and
/// `role="region"`, in the page while open and while it closes, or always
/// with `keep_mounted` or `hidden_until_found`, which default to the
/// root's. Other attributes reach the `<div>` through `attributes`.
#[component]
pub fn AccordionPanel(
    /// Whether the closed panel stays in the page as
    /// `hidden="until-found"`, in place of the root's choice.
    hidden_until_found: Option<bool>,
    /// Whether the closed panel stays in the page, hidden, in place of the
    /// root's choice.
    keep_mounted: Option<bool>,
    /// The panel's `id`, in place of the generated one.
    #[props(into)]
    id: Option<String>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let item = use_context::<AccordionItemContext>();
    let accordion = item.accordion;
    let state = item.state();
    let root_finds_hidden = *accordion.hidden_until_found.read();
    let root_keeps_mounted = *accordion.keep_mounted.read();
    let finds_hidden = hidden_until_found.unwrap_or(root_finds_hidden);
    let stays_mounted = keep_mounted.unwrap_or(root_keeps_mounted);
    let labelled_by = item.trigger_id();

    rsx! {
        PanelElement {
            variables: ACCORDION_PANEL_VARIABLES,
            hidden_until_found: finds_hidden,
            keep_mounted: stays_mounted,
            id,
            class,
            role: "region",
            "aria-labelledby": labelled_by,
            "data-orientation": state.orientation,
            "data-hidden": presence(state.is_hidden),
            "data-index": state.index,
            attributes,
            {children}
        }
    }
}

/// Writes `value` into `signal` when it differs, so a render that keeps the
/// value wakes nothing.
fn keep_current<T: PartialEq + 'static>(signal: Signal<T>, value: T) {
    let has_changed = *signal.peek() != value;
    if has_changed {
        let mut signal = signal;
        signal.set(value);
    }
}

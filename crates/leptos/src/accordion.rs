use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::accordion::{ACCORDION_PANEL_VARIABLES, is_item_open, item_index, next_value};
use ndekoui_core::collapsible::{PartIdState, is_panel_hidden, registered_id};

use crate::button::{Button as ButtonPrimitive, bool_text, presence};
use crate::collapsible::{CollapsibleContext, PanelElement};
use crate::id::use_id;

#[derive(Clone, Copy)]
struct AccordionContext {
    value: Signal<Vec<String>>,
    change_value: Callback<(String, bool)>,
    disabled: Signal<bool>,
    orientation: Signal<Orientation>,
    hidden_until_found: bool,
    keep_mounted: bool,
    items: RwSignal<Vec<String>>,
    is_mounted: RwSignal<bool>,
}

impl AccordionContext {
    fn orientation_name(self) -> &'static str {
        let orientation = self.orientation.get();
        orientation.as_str()
    }
}

#[derive(Clone, Copy)]
struct AccordionItemContext {
    accordion: AccordionContext,
    collapsible: CollapsibleContext,
    index: Signal<i32>,
    hidden: Signal<bool>,
    default_trigger_id: StoredValue<String>,
    trigger_ids: RwSignal<PartIdState>,
}

impl AccordionItemContext {
    fn hidden_mark(self) -> Option<&'static str> {
        let hidden = self.hidden.get();
        presence(hidden)
    }

    fn open_mark(self) -> Option<&'static str> {
        let is_open = self.collapsible.is_open.get();
        presence(is_open)
    }

    fn closed_mark(self) -> Option<&'static str> {
        let is_open = self.collapsible.is_open.get();
        presence(!is_open)
    }

    fn disabled_mark(self) -> Option<&'static str> {
        let disabled = self.collapsible.disabled.get();
        presence(disabled)
    }

    fn trigger_id(self) -> Option<String> {
        let generated = self.default_trigger_id.get_value();
        self.trigger_ids.with(|ids| ids.id_of(&generated))
    }
}

#[component]
pub fn Accordion(
    #[prop(into, optional)] value: MaybeProp<Vec<String>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] multiple: bool,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    #[prop(optional)] hidden_until_found: bool,
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let held_value = RwSignal::new(default_value);
    let open_values = Signal::derive(move || {
        let given = value.get();
        given.unwrap_or_else(|| held_value.get())
    });
    let lies = Signal::derive(move || {
        let given = orientation.get();
        given.unwrap_or(Orientation::Vertical)
    });
    let change_value = Callback::new(move |(item, next_open): (String, bool)| {
        let current = open_values.get_untracked();
        let next = next_value(&current, &item, next_open, multiple);
        if let Some(callback) = on_value_change {
            callback.run(next.clone());
        }
        held_value.set(next);
    });
    let is_mounted = RwSignal::new(false);
    let context = AccordionContext {
        value: open_values,
        change_value,
        disabled,
        orientation: lies,
        hidden_until_found,
        keep_mounted,
        items: RwSignal::new(Vec::new()),
        is_mounted,
    };
    Effect::new(move |_| is_mounted.set(true));

    view! {
        <div
            data-orientation=move || context.orientation_name()
            data-disabled=move || presence(disabled.get())
            class=move || class.get()
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

#[component]
pub fn AccordionItem(
    #[prop(into, optional)] value: Option<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let accordion = expect_context::<AccordionContext>();
    let fallback_value = use_id();
    let own_value = value.unwrap_or(fallback_value);
    let item_value = StoredValue::new(own_value);
    let is_open = Signal::derive(move || {
        let open_values = accordion.value.get();
        item_value.with_value(|item| is_item_open(&open_values, item))
    });
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let root = accordion.disabled.get();
        own || root
    });
    let change_open = Callback::new(move |next_open: bool| {
        if let Some(callback) = on_open_change {
            callback.run(next_open);
        }
        let item = item_value.get_value();
        accordion.change_value.run((item, next_open));
    });
    let collapsible = CollapsibleContext::new(is_open, change_open, is_disabled);
    let transition = collapsible.transition;
    let hidden = Signal::derive(move || {
        let open = is_open.get();
        let mounted = transition.is_mounted();
        is_panel_hidden(open, mounted)
    });
    let default_trigger_id = StoredValue::new(use_id());
    let index = register_item(accordion, default_trigger_id);
    let item = AccordionItemContext {
        accordion,
        collapsible,
        index,
        hidden,
        default_trigger_id,
        trigger_ids: RwSignal::new(PartIdState::Initial),
    };

    view! {
        <div
            data-orientation=move || accordion.orientation_name()
            data-disabled=move || item.disabled_mark()
            data-hidden=move || item.hidden_mark()
            data-index=move || index.get()
            data-open=move || item.open_mark()
            data-closed=move || item.closed_mark()
            class=move || class.get()
        >
            <Provider value=collapsible>
                <Provider value=item>{children()}</Provider>
            </Provider>
        </div>
    }
}

fn register_item(accordion: AccordionContext, item_id: StoredValue<String>) -> Signal<i32> {
    Effect::new(move |_| {
        let id = item_id.get_value();
        accordion.items.update(|items| items.push(id));
    });
    on_cleanup(move || {
        let Some(id) = item_id.try_get_value() else {
            return;
        };
        let _ = accordion
            .items
            .try_update(|items| items.retain(|entry| *entry != id));
    });
    Signal::derive(move || {
        let has_mounted = accordion.is_mounted.get();
        let id = item_id.get_value();
        accordion
            .items
            .with(|items| item_index(has_mounted, items, &id))
    })
}

#[component]
pub fn AccordionHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let item = expect_context::<AccordionItemContext>();

    view! {
        <h3
            data-orientation=move || item.accordion.orientation_name()
            data-disabled=move || item.disabled_mark()
            data-hidden=move || item.hidden_mark()
            data-index=move || item.index.get()
            data-open=move || item.open_mark()
            data-closed=move || item.closed_mark()
            class=move || class.get()
        >
            {children()}
        </h3>
    }
}

#[component]
pub fn AccordionTrigger(
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let item = expect_context::<AccordionItemContext>();
    let collapsible = item.collapsible;
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let inherited = collapsible.disabled.get();
        own || inherited
    });
    let expanded = move || {
        let is_open = collapsible.is_open.get();
        bool_text(is_open)
    };
    let controls = move || {
        let is_open = collapsible.is_open.get();
        if !is_open {
            return None;
        }
        collapsible.panel_id()
    };
    let trigger_id = move || {
        let own = registered_id(id.get());
        own.unwrap_or_else(|| item.default_trigger_id.get_value())
    };
    let toggle = move |_: ev::MouseEvent| collapsible.toggle();

    register_trigger_id(item, id);

    view! {
        <ButtonPrimitive
            disabled=is_disabled
            class=class
            on_click=toggle
            attr:id=trigger_id
            attr:aria-expanded=expanded
            attr:aria-controls=controls
            attr:data-orientation=move || item.accordion.orientation_name()
            attr:data-hidden=move || item.hidden_mark()
            attr:data-index=move || item.index.get()
            attr:data-panel-open=move || item.open_mark()
        >
            {children()}
        </ButtonPrimitive>
    }
}

fn register_trigger_id(item: AccordionItemContext, id: MaybeProp<String>) {
    let registered = StoredValue::new(None::<String>);
    Effect::new(move |previous: Option<()>| {
        let own_id = registered_id(id.get());
        let has_run = previous.is_some();
        if has_run {
            let earlier = registered.get_value();
            item.trigger_ids
                .update(|ids| *ids = ids.left(earlier.as_deref()));
        }
        item.trigger_ids
            .update(|ids| *ids = ids.entered(own_id.as_deref()));
        registered.set_value(own_id);
    });
    on_cleanup(move || {
        let Some(earlier) = registered.try_get_value() else {
            return;
        };
        let _ = item
            .trigger_ids
            .try_update(|ids| *ids = ids.left(earlier.as_deref()));
    });
}

#[component]
pub fn AccordionPanel(
    #[prop(optional)] hidden_until_found: Option<bool>,
    #[prop(optional)] keep_mounted: Option<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let item = expect_context::<AccordionItemContext>();
    let accordion = item.accordion;
    let finds_hidden = hidden_until_found.unwrap_or(accordion.hidden_until_found);
    let stays_mounted = keep_mounted.unwrap_or(accordion.keep_mounted);

    view! {
        <PanelElement
            variables=ACCORDION_PANEL_VARIABLES
            hidden_until_found=finds_hidden
            keep_mounted=stays_mounted
            id=id
            class=class
            attr:role="region"
            attr:aria-labelledby=move || item.trigger_id()
            attr:data-orientation=move || accordion.orientation_name()
            attr:data-hidden=move || item.hidden_mark()
            attr:data-index=move || item.index.get()
        >
            {children()}
        </PanelElement>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    fn value_seen(probe: OwnerProbe) -> Option<Vec<String>> {
        let seen = probe.read::<AccordionContext>();
        seen.map(|accordion| accordion.value.get_untracked())
    }

    fn item_open_seen(probe: OwnerProbe) -> Option<(bool, bool)> {
        let item = probe.read::<AccordionItemContext>()?;
        let collapsible = probe.read::<CollapsibleContext>()?;
        let item_open = item.collapsible.is_open.get_untracked();
        let panel_open = collapsible.is_open.get_untracked();
        Some((item_open, panel_open))
    }

    fn first_value() -> Vec<String> {
        vec!["a".to_string()]
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <Accordion default_value=first_value()>{first.keep()}</Accordion>
            <Accordion>{second.keep()}</Accordion>
            {after.keep()}
        };
        assert_eq!(value_seen(first), Some(first_value()));
        assert_eq!(value_seen(second), Some(Vec::new()));
        assert_eq!(value_seen(after), None);
    }

    #[test]
    fn sibling_items_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <Accordion default_value=first_value()>
                <AccordionItem value="a">{first.keep()}</AccordionItem>
                <AccordionItem value="b">{second.keep()}</AccordionItem>
                {after.keep()}
            </Accordion>
        };
        assert_eq!(item_open_seen(first), Some((true, true)));
        assert_eq!(item_open_seen(second), Some((false, false)));
        assert_eq!(item_open_seen(after), None);
    }
}

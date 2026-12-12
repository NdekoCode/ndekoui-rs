//! The headless tabs: Base UI's `Tabs`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::tabs::{Tabs, TabsIndicator, TabsList, TabsPanel, TabsTab};
//!
//! view! {
//!     <Tabs default_value="overview">
//!         <TabsList>
//!             <TabsTab value="overview">"Overview"</TabsTab>
//!             <TabsTab value="activity">"Activity"</TabsTab>
//!             <TabsIndicator />
//!         </TabsList>
//!         <TabsPanel value="overview">"The project at a glance."</TabsPanel>
//!         <TabsPanel value="activity">"What changed, newest first."</TabsPanel>
//!     </Tabs>
//! }
//! ```
//!
//! The list moves its highlight with the arrow keys, Home and End, and one
//! tab at a time sits in the tab order. A tab is chosen by a click, by
//! Enter or Space, or on focus with `activate_on_focus`. The indicator
//! measures the chosen tab when the choice changes, and again each time the
//! list or a tab changes size, and writes the CSS variables Base UI writes:
//! `--active-tab-left`, `--active-tab-width` and the others. Tabs and
//! panels match by `value`. A tab's index is its place among the tabs the
//! list has created, which is the page's order for tabs drawn in order.

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::Orientation;
use ndekoui_core::button::{
    self as button_rules, ButtonElement, CompositeButtonState, KeyEvent, KeyResponse,
};
use ndekoui_core::composite::{
    self, CompositeItem, highlight_after_change, initial_highlight, item_tab_index,
};
use ndekoui_core::tabs::{
    ActivationDirection, ChosenTab, CssSize, IndicatorBox, ListReading, TabReading, TabStanding,
    activation_direction, highlight_follows_choice, indicator_box, list_options,
};
use web_sys::{
    CssStyleDeclaration, Element, EventTarget, HtmlElement, KeyboardEvent, ResizeObserver,
};

use crate::button::{Button as ButtonPrimitive, bool_text, presence};
use crate::click::{Modifiers, click_with_modifiers};
use crate::id::use_id;

/// A tab's role does not read text as it is typed, so Space always clicks
/// it.
const NAVIGATES_TEXT: bool = false;
const POINTER_UP: &str = "pointerup";
const POINTER_CANCEL: &str = "pointercancel";
const CHECK_VISIBILITY: &str = "checkVisibility";
const DISABLED_SELECTOR: &str = ":disabled";
const HIDDEN_VISIBILITIES: [&str; 2] = ["hidden", "collapse"];
const UNDRAWN_DISPLAYS: [&str; 2] = ["none", "contents"];
/// The `data-index` of a panel before the page has it, as Base UI's server
/// render writes it.
const NO_INDEX: i32 = -1;
/// The main button of a pointer, as `PointerEvent.button` gives it.
const MAIN_BUTTON: i16 = 0;

/// A tab, as the root knows it.
#[derive(Clone)]
struct TabEntry {
    value: String,
    id: String,
    disabled: Signal<bool>,
}

/// A panel the page has, open or kept mounted.
#[derive(Clone)]
struct PanelEntry {
    value: String,
    id: String,
}

/// What the root shares with its list, tabs, panels and indicator.
#[derive(Clone, Copy)]
struct TabsContext {
    chosen: Signal<Option<String>>,
    choose: Callback<String>,
    orientation: Signal<Orientation>,
    direction: Memo<ActivationDirection>,
    tabs: RwSignal<Vec<TabEntry>>,
    panels: RwSignal<Vec<PanelEntry>>,
    /// Set once the page has the tabs: the attributes Base UI only writes
    /// in the browser wait for it, so the server render matches React's.
    is_mounted: RwSignal<bool>,
}

impl TabsContext {
    fn is_chosen(&self, value: &str) -> bool {
        self.chosen.with(|chosen| chosen.as_deref() == Some(value))
    }

    fn direction_name(&self) -> &'static str {
        let direction = self.direction.get();
        direction.as_str()
    }

    fn orientation_name(&self) -> &'static str {
        let orientation = self.orientation.get();
        orientation.as_str()
    }
}

/// What the list shares with its tabs and its indicator.
#[derive(Clone, Copy)]
struct ListContext {
    node: NodeRef<html::Div>,
    highlighted: RwSignal<usize>,
    activate_on_focus: Signal<bool>,
    /// Notified each time the list or one of its tabs changes size.
    resized: Trigger,
}

/// Whether a pointer is down on a tab, and whether with its main button.
#[derive(Clone, Copy, Default)]
struct Press {
    is_pressing: bool,
    is_main_button: bool,
}

/// Base UI's `Tabs.Root`: a `<div>` that holds the chosen value, with its
/// orientation in `data-orientation` and the way the choice last moved in
/// `data-activation-direction`.
///
/// `value` makes the tabs show the caller's choice, and `default_value`
/// gives the one they start with. Without either, the first tab that is not
/// disabled is chosen once the page has the tabs. Other attributes reach
/// the `<div>` through `attr:`.
#[component]
pub fn Tabs(
    /// The chosen value, held by the caller.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// The value chosen first, when the caller does not hold it.
    #[prop(into, optional)]
    default_value: MaybeProp<String>,
    /// Runs with the new value each time the user chooses a tab.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// Which way the tabs lie.
    #[prop(into, optional)]
    orientation: Signal<Orientation>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let starting_value = default_value.get_untracked();
    let held_choice = RwSignal::new(starting_value);
    let chosen = Signal::derive(move || {
        let given = value.get();
        given.or_else(|| held_choice.get())
    });
    let tabs = RwSignal::new(Vec::new());
    let panels = RwSignal::new(Vec::new());
    let is_mounted = RwSignal::new(false);
    let choose = Callback::new(move |next: String| {
        if let Some(callback) = on_value_change {
            callback.run(next.clone());
        }
        held_choice.set(Some(next));
    });
    let last_choice = StoredValue::new(chosen.get_untracked());
    let direction = Memo::new(move |previous: Option<&ActivationDirection>| {
        let next = chosen.get();
        let kept = previous.copied().unwrap_or_default();
        let last = last_choice.get_value();
        let is_same = next == last;
        if is_same {
            return kept;
        }
        last_choice.set_value(next.clone());
        let current_orientation = orientation.get_untracked();
        let entries = tabs.get_untracked();
        direction_between(
            current_orientation,
            &entries,
            last.as_deref(),
            next.as_deref(),
        )
    });
    let context = TabsContext {
        chosen,
        choose,
        orientation,
        direction,
        tabs,
        panels,
        is_mounted,
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_mounted.set(true));
    Effect::new(move |_| {
        let entries = tabs.get();
        let has_mounted = is_mounted.get();
        let is_held_by_caller = value.with_untracked(Option::is_some);
        let should_check = has_mounted && !is_held_by_caller;
        if !should_check {
            return;
        }
        let current = held_choice.get_untracked();
        let fallback = fallback_choice(&entries, current.as_deref());
        let Some(fallback) = fallback else {
            return;
        };
        held_choice.set(Some(fallback.clone()));
        if let Some(callback) = on_value_change {
            callback.run(fallback);
        }
    });

    // Without a class at mount, the root writes no class attribute, as Base UI's does: Leptos
    // writes an empty `class=""` for a class that reads `None`.
    let has_class = class.with_untracked(Option::is_some);
    if !has_class {
        return view! {
            <div
                data-orientation=move || context.orientation_name()
                data-activation-direction=move || context.direction_name()
            >
                <Provider value=context>{children()}</Provider>
            </div>
        }
        .into_any();
    }
    view! {
        <div
            data-orientation=move || context.orientation_name()
            data-activation-direction=move || context.direction_name()
            class=move || class.get()
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
    .into_any()
}

/// Base UI's `Tabs.List`: a `<div>` with the `tablist` role that moves its
/// highlight with the arrow keys of its orientation, Home and End, wrapping
/// at the ends unless `loop_focus` is false. Other attributes reach the
/// `<div>` through `attr:`.
#[component]
pub fn TabsList(
    /// Whether a tab is chosen as soon as it gets the focus.
    #[prop(into, optional)]
    activate_on_focus: Signal<bool>,
    /// Whether the keys wrap from the last tab to the first, and back.
    #[prop(into, default = Signal::stored(true))]
    loop_focus: Signal<bool>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let tabs = expect_context::<TabsContext>();
    let node = NodeRef::<html::Div>::new();
    let highlighted = RwSignal::new(0);
    let resized = Trigger::new();
    let list = ListContext {
        node,
        highlighted,
        activate_on_focus,
        resized,
    };
    let has_first_highlight = StoredValue::new(false);
    let highlighted_id = StoredValue::new(None::<String>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let position = highlighted.get();
        let id = tabs.tabs.with_untracked(|entries| id_at(entries, position));
        highlighted_id.set_value(id);
    });
    Effect::new(move |_| {
        let has_mounted = tabs.is_mounted.get();
        let entries = tabs.tabs.get();
        let has_tabs = !entries.is_empty();
        let is_due = has_mounted && has_tabs;
        if !is_due {
            return;
        }
        let items = tabs
            .chosen
            .with_untracked(|chosen| composite_items(&entries, chosen.as_deref()));
        let current = highlighted.get_untracked();
        let is_first = !has_first_highlight.get_value();
        has_first_highlight.set_value(true);
        let next = next_tab_stop(&entries, &items, current, is_first, highlighted_id);
        let next_id = id_at(&entries, next);
        highlighted_id.set_value(next_id);
        let has_moved = next != current;
        if has_moved {
            highlighted.set(next);
        }
    });
    let observer = StoredValue::new_local(None::<SizeWatch>);
    Effect::new(move |_| {
        let entries = tabs.tabs.get();
        let has_mounted = tabs.is_mounted.get();
        let list_element = node.get();
        let (true, Some(list_element)) = (has_mounted, list_element) else {
            return;
        };
        let watch = SizeWatch::new(&list_element, &entries, resized);
        observer.set_value(watch);
    });
    on_cleanup(move || {
        let _ = observer.try_set_value(None);
    });
    let orientation_attribute = move || {
        let current = tabs.orientation.get();
        let is_vertical = current == Orientation::Vertical;
        is_vertical.then_some(current.as_str())
    };
    let key_down = move |event: KeyboardEvent| {
        let entries = tabs.tabs.get_untracked();
        let orientation = tabs.orientation.get_untracked();
        let options = list_options(orientation, loop_focus.get_untracked());
        let key = event.key();
        let held = held_keys(&event);
        let items = tabs
            .chosen
            .with_untracked(|chosen| composite_items(&entries, chosen.as_deref()));
        let current = highlighted.get_untracked();
        let next = composite::composite_key_down(options, &key, held, current, &items);
        let Some(next) = next else {
            return;
        };
        event.stop_propagation();
        event.prevent_default();
        highlighted.set(next);
        let Some(entry) = entries.get(next) else {
            return;
        };
        let next_id = entry.id.clone();
        queue_microtask(move || focus_element(&next_id));
    };

    view! {
        <div
            node_ref=node
            data-orientation=move || tabs.orientation_name()
            data-activation-direction=move || tabs.direction_name()
            role="tablist"
            aria-orientation=orientation_attribute
            class=move || class.get()
            on:keydown=key_down
        >
            <Provider value=list>{children()}</Provider>
        </div>
    }
}

/// Base UI's `Tabs.Tab`: a `<button>` with the `tab` role, drawn by the
/// headless `Button`. It stays in the tab order while disabled, announced
/// by `aria-disabled`, as Base UI keeps it. Other attributes reach the
/// `<button>` through `attr:`.
#[component]
pub fn TabsTab(
    /// The value the tab chooses, which its panel shares.
    #[prop(into)]
    value: String,
    /// Whether the tab ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let tabs = expect_context::<TabsContext>();
    let list = expect_context::<ListContext>();
    let fallback_id = use_id();
    let given_id = id.get_untracked();
    let tab_id = given_id.unwrap_or(fallback_id);
    let entry = TabEntry {
        value: value.clone(),
        id: tab_id.clone(),
        disabled,
    };
    tabs.tabs.update(|entries| entries.push(entry));
    let leaving_id = tab_id.clone();
    on_cleanup(move || {
        let _ = tabs
            .tabs
            .try_update(|entries| entries.retain(|entry| entry.id != leaving_id));
    });
    let own_id = tab_id.clone();
    let index = Memo::new(move |_| tabs.tabs.with(|entries| index_of_id(entries, &own_id)));
    let own_value = value.clone();
    let is_active = Memo::new(move |_| tabs.is_chosen(&own_value));
    let press = StoredValue::new(Press::default());
    let press_end = StoredValue::new_local(None::<Closure<dyn Fn()>>);
    on_cleanup(move || stop_watching_press(press_end));

    let chosen_value = value.clone();
    let activate = move || {
        let is_skipped = is_active.get_untracked() || disabled.get_untracked();
        if is_skipped {
            return;
        }
        tabs.choose.run(chosen_value.clone());
    };
    let click_activate = activate.clone();
    let click = Callback::new(move |_event: ev::MouseEvent| click_activate());
    let button_state = Signal::derive(move || CompositeButtonState {
        disabled: disabled.get(),
        focusable_when_disabled: Some(true),
    });
    let key_tab_id = tab_id.clone();
    let key_down = Callback::new(move |event: ev::KeyboardEvent| {
        let state = button_state.get_untracked();
        tab_key_down(&event, &key_tab_id, state);
    });
    let key_up_tab_id = tab_id.clone();
    let key_up = Callback::new(move |event: ev::KeyboardEvent| {
        let state = button_state.get_untracked();
        tab_key_up(&event, &key_up_tab_id, state);
    });
    let pointer_down = Callback::new(move |event: ev::PointerEvent| {
        let is_skipped = is_active.get_untracked() || disabled.get_untracked();
        if is_skipped {
            return;
        }
        let is_main_button = event.button() == MAIN_BUTTON;
        press.set_value(Press {
            is_pressing: true,
            is_main_button,
        });
        watch_press_end(press, press_end);
    });
    let focus_activate = activate.clone();
    let focus = move |_event: ev::FocusEvent| {
        if let Some(position) = index.get_untracked() {
            list.highlighted.set(position);
        }
        let is_skipped = is_active.get_untracked() || disabled.get_untracked();
        if is_skipped {
            return;
        }
        let current = press.get_value();
        let is_keyboard_or_main = !current.is_pressing || current.is_main_button;
        let activates = list.activate_on_focus.get_untracked() && is_keyboard_or_main;
        if activates {
            focus_activate();
        }
    };
    let list_node = list.node;
    Effect::new(move |_| {
        let has_mounted = tabs.is_mounted.get();
        let position = index.get();
        let highlighted = list.highlighted.get();
        let is_chosen = is_active.get();
        let (true, Some(position)) = (has_mounted, position) else {
            return;
        };
        let standing = TabStanding {
            is_chosen,
            is_highlighted: highlighted == position,
            has_focus_in_list: has_focus_in(list_node),
            is_disabled: disabled.get_untracked(),
        };
        let follows = highlight_follows_choice(standing);
        if follows {
            list.highlighted.set(position);
        }
    });

    let tab_index = Signal::derive(move || {
        let has_mounted = tabs.is_mounted.get();
        let position = index.get();
        let highlighted = list.highlighted.get();
        let is_at_highlight = position == Some(highlighted);
        let is_highlighted = has_mounted && is_at_highlight;
        Some(item_tab_index(is_highlighted))
    });
    let controls_value = value.clone();
    let controls = move || {
        let has_mounted = tabs.is_mounted.get();
        if !has_mounted {
            return None;
        }
        tabs.panels
            .with(|entries| panel_id_of(entries, &controls_value))
    };
    let selected = move || bool_text(is_active.get());
    let active_mark = move || presence(is_active.get());

    view! {
        <ButtonPrimitive
            disabled=disabled
            focusable_when_disabled=true
            tabindex=tab_index
            class=class
            on_click=click
            on_key_down=key_down
            on_key_up=key_up
            on_pointer_down=pointer_down
            on:focus=focus
            attr:data-active=active_mark
            attr:data-orientation=move || tabs.orientation_name()
            attr:data-activation-direction=move || tabs.direction_name()
            attr:role="tab"
            attr:aria-selected=selected
            attr:aria-controls=controls
            attr:id=tab_id
            attr:data-composite-item-active=active_mark
        >
            {children()}
        </ButtonPrimitive>
    }
}

/// Base UI's `Tabs.Panel`: a `<div>` with the `tabpanel` role, drawn while
/// its value is chosen, or always with `keep_mounted`, hidden and inert
/// while another is chosen. Other attributes reach the `<div>` through
/// `attr:`.
#[component]
pub fn TabsPanel(
    /// The value of the tab that shows the panel.
    #[prop(into)]
    value: String,
    /// Whether the panel stays in the page while another is chosen.
    #[prop(optional)]
    keep_mounted: bool,
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let tabs = expect_context::<TabsContext>();
    let fallback_id = use_id();
    let given_id = id.get_untracked();
    let panel_id = given_id.unwrap_or(fallback_id);
    let own_value = value.clone();
    let is_open = Memo::new(move |_| tabs.is_chosen(&own_value));
    let should_render = move || keep_mounted || is_open.get();
    let entry = PanelEntry {
        value: value.clone(),
        id: panel_id.clone(),
    };
    let registered_id = panel_id.clone();
    Effect::new(move |_| {
        let is_rendered = should_render();
        let leaving_id = registered_id.clone();
        tabs.panels
            .update(|entries| entries.retain(|panel| panel.id != leaving_id));
        if is_rendered {
            let added = entry.clone();
            tabs.panels.update(|entries| entries.push(added));
        }
    });
    let leaving_id = panel_id.clone();
    on_cleanup(move || {
        let _ = tabs
            .panels
            .try_update(|entries| entries.retain(|panel| panel.id != leaving_id));
    });
    let index_id = panel_id.clone();
    let data_index = move || {
        let has_mounted = tabs.is_mounted.get();
        if !has_mounted {
            return NO_INDEX;
        }
        let position = tabs
            .panels
            .with(|entries| panel_index_of(entries, &index_id));
        position.unwrap_or(NO_INDEX)
    };
    let labelled_value = value.clone();
    let labelled_by = move || {
        let has_mounted = tabs.is_mounted.get();
        if !has_mounted {
            return None;
        }
        tabs.tabs
            .with(|entries| tab_id_of(entries, &labelled_value))
    };
    let is_closed = move || !is_open.get();
    let closed_mark = move || presence(is_closed());
    let tab_index = move || {
        let open = is_open.get();
        if open {
            return 0;
        }
        -1
    };

    view! {
        <Show when=should_render>
            <div
                data-orientation=move || tabs.orientation_name()
                data-activation-direction=move || tabs.direction_name()
                id=panel_id.clone()
                role="tabpanel"
                tabindex=tab_index
                aria-labelledby=labelled_by.clone()
                hidden=is_closed
                data-hidden=closed_mark
                inert=is_closed
                data-index=data_index.clone()
                class=move || class.get()
            >
                {children()}
            </div>
        </Show>
    }
}

/// Base UI's `Tabs.Indicator`: a `<span>` the list draws under the chosen
/// tab, with the CSS variables of that tab's box. It stays `hidden` until
/// the chosen tab has a size. Other attributes reach the `<span>` through
/// `attr:`.
#[component]
pub fn TabsIndicator(
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let tabs = expect_context::<TabsContext>();
    let list = expect_context::<ListContext>();
    let measured = Memo::new(move |_| measure_indicator(tabs, list));
    let style = move || {
        let indicator = measured.get();
        indicator.map(|indicator| indicator.style())
    };
    let is_hidden = move || {
        let indicator = measured.get();
        let is_drawn = indicator.is_some_and(|indicator| indicator.is_drawn());
        !is_drawn
    };
    let has_choice = move || tabs.chosen.with(Option::is_some);

    view! {
        <Show when=has_choice>
            <span
                data-orientation=move || tabs.orientation_name()
                data-activation-direction=move || tabs.direction_name()
                role="presentation"
                hidden=is_hidden
                style=style
                class=move || class.get()
            ></span>
        </Show>
    }
}

/// The box of the indicator under the chosen tab, once the page has both.
fn measure_indicator(tabs: TabsContext, list: ListContext) -> Option<IndicatorBox> {
    list.resized.track();
    let has_mounted = tabs.is_mounted.get();
    if !has_mounted {
        return None;
    }
    let chosen = tabs.chosen.get()?;
    let list_element = list.node.get()?;
    let tab_id = tabs.tabs.with(|entries| tab_id_of(entries, &chosen))?;
    let tab_element = html_element_by_id(&tab_id)?;
    let list_element: &HtmlElement = list_element.as_ref();
    let tab = read_tab(&tab_element, list_element);
    let list_reading = read_list(list_element);
    Some(indicator_box(&tab, &list_reading))
}

/// Watches the list and its tabs for a change of size, as Base UI's list
/// does with a `ResizeObserver`. Dropping it stops the watch.
struct SizeWatch {
    observer: ResizeObserver,
    _callback: Closure<dyn Fn()>,
}

impl SizeWatch {
    fn new(list: &HtmlElement, entries: &[TabEntry], resized: Trigger) -> Option<Self> {
        let callback = Closure::<dyn Fn()>::new(move || resized.notify());
        let function = callback.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(function).ok()?;
        observer.observe(list);
        for entry in entries {
            let Some(tab) = element_by_id(&entry.id) else {
                continue;
            };
            observer.observe(&tab);
        }
        Some(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for SizeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The way the choice moved from `last` to `next`, from the tabs' boxes.
fn direction_between(
    orientation: Orientation,
    entries: &[TabEntry],
    last: Option<&str>,
    next: Option<&str>,
) -> ActivationDirection {
    let last_tab = last.map(|value| chosen_tab(orientation, entries, value));
    let next_tab = next.map(|value| chosen_tab(orientation, entries, value));
    activation_direction(orientation, last_tab, next_tab)
}

fn chosen_tab<'a>(orientation: Orientation, entries: &[TabEntry], value: &'a str) -> ChosenTab<'a> {
    let edge = edge_of(orientation, entries, value);
    ChosenTab { value, edge }
}

/// The left edge of a tab's box in a row, its top edge in a column.
fn edge_of(orientation: Orientation, entries: &[TabEntry], value: &str) -> Option<f64> {
    let tab_id = tab_id_of(entries, value)?;
    let element = element_by_id(&tab_id)?;
    let rect = element.get_bounding_client_rect();
    if orientation == Orientation::Vertical {
        return Some(rect.top());
    }
    Some(rect.left())
}

/// The value the root falls back to once the page has its tabs, when the
/// chosen one names no tab: the first tab that is not disabled.
fn fallback_choice(entries: &[TabEntry], chosen: Option<&str>) -> Option<String> {
    let is_present = chosen.is_some_and(|value| index_of_value(entries, Some(value)).is_some());
    if is_present {
        return None;
    }
    let mut enabled = entries
        .iter()
        .filter(|entry| !entry.disabled.get_untracked());
    let first = enabled.next()?;
    Some(first.value.clone())
}

fn index_of_value(entries: &[TabEntry], value: Option<&str>) -> Option<usize> {
    let value = value?;
    entries.iter().position(|entry| entry.value == value)
}

fn index_of_id(entries: &[TabEntry], id: &str) -> Option<usize> {
    entries.iter().position(|entry| entry.id == id)
}

fn tab_id_of(entries: &[TabEntry], value: &str) -> Option<String> {
    let entry = entries.iter().find(|entry| entry.value == value)?;
    Some(entry.id.clone())
}

fn panel_id_of(entries: &[PanelEntry], value: &str) -> Option<String> {
    let entry = entries.iter().find(|entry| entry.value == value)?;
    Some(entry.id.clone())
}

fn panel_index_of(entries: &[PanelEntry], id: &str) -> Option<i32> {
    let position = entries.iter().position(|entry| entry.id == id)?;
    i32::try_from(position).ok()
}

/// The tabs as the composite reads them: passed over by the keys when the
/// page hides them or they are natively disabled, as Base UI's composite
/// list skips them, and active when chosen.
fn composite_items(entries: &[TabEntry], chosen: Option<&str>) -> Vec<CompositeItem> {
    let mut items = Vec::with_capacity(entries.len());
    for entry in entries {
        let is_chosen = chosen == Some(entry.value.as_str());
        let item = CompositeItem {
            disabled: is_tab_skipped(entry),
            active: is_chosen,
        };
        items.push(item);
    }
    items
}

/// The tab that holds the list's tab stop once the tabs reach the list, or
/// once tabs came or went: the highlight follows the tab it was on, as Base
/// UI's composite does.
fn next_tab_stop(
    entries: &[TabEntry],
    items: &[CompositeItem],
    current: usize,
    is_first: bool,
    highlighted_id: StoredValue<Option<String>>,
) -> usize {
    if is_first {
        return initial_highlight(items, current);
    }
    let kept = highlighted_id.with_value(|id| {
        let id = id.as_deref()?;
        index_of_id(entries, id)
    });
    highlight_after_change(items, current, kept)
}

fn id_at(entries: &[TabEntry], position: usize) -> Option<String> {
    let entry = entries.get(position)?;
    Some(entry.id.clone())
}

fn is_tab_skipped(entry: &TabEntry) -> bool {
    let Some(element) = element_by_id(&entry.id) else {
        return true;
    };
    let is_visible = is_element_visible(&element);
    if !is_visible {
        return true;
    }
    let matches = element.matches(DISABLED_SELECTOR);
    matches.unwrap_or(false)
}

/// Base UI's `isElementVisible`: in the page, not hidden by `visibility`,
/// and drawn, as `checkVisibility` or `display` tells.
fn is_element_visible(element: &Element) -> bool {
    let is_connected = element.is_connected();
    if !is_connected {
        return false;
    }
    let Some(style) = computed_style_of(element) else {
        return false;
    };
    let visibility = property_of(&style, "visibility");
    let is_hidden = HIDDEN_VISIBILITIES.contains(&visibility.as_str());
    if is_hidden {
        return false;
    }
    if let Some(is_visible) = check_visibility(element) {
        return is_visible;
    }
    let display = property_of(&style, "display");
    let is_undrawn = UNDRAWN_DISPLAYS.contains(&display.as_str());
    !is_undrawn
}

/// `element.checkVisibility()`, or `None` on an engine without it.
fn check_visibility(element: &Element) -> Option<bool> {
    let key = JsValue::from_str(CHECK_VISIBILITY);
    let found = js_sys::Reflect::get(element, &key).ok()?;
    let method = found.dyn_ref::<js_sys::Function>()?;
    let answer = method.call0(element).ok()?;
    answer.as_bool()
}

/// The modifier keys the composite reads, as `getModifierState` gives them.
fn held_keys(event: &KeyboardEvent) -> composite::Modifiers {
    composite::Modifiers {
        shift: event.shift_key(),
        control: event.ctrl_key(),
        alt: event.alt_key(),
        meta: event.meta_key(),
    }
}

/// A tab's `keydown`, after the caller's handler, by the rules of a button
/// inside a composite: Space clicks the tab at once.
fn tab_key_down(event: &KeyboardEvent, tab_id: &str, state: CompositeButtonState) {
    let key = event.key();
    let key_event = key_event_of(event, &key, tab_id);
    let element = ButtonElement::Native;
    let response = button_rules::composite_key_down(element, state, key_event, NAVIGATES_TEXT);
    apply_key_response(event, tab_id, response);
}

/// A tab's `keyup`: releasing Space loses its default, so the browser does
/// not click the tab a second time.
fn tab_key_up(event: &KeyboardEvent, tab_id: &str, state: CompositeButtonState) {
    let key = event.key();
    let key_event = key_event_of(event, &key, tab_id);
    let response = button_rules::composite_key_up(ButtonElement::Native, state, key_event);
    apply_key_response(event, tab_id, response);
}

fn key_event_of<'a>(event: &KeyboardEvent, key: &'a str, tab_id: &str) -> KeyEvent<'a> {
    KeyEvent {
        key,
        on_element: starts_on(event, tab_id),
        default_prevented: event.default_prevented(),
    }
}

/// Prevents the key's default and clicks the tab, with the modifier keys of
/// the event, as the rules answer.
fn apply_key_response(event: &KeyboardEvent, tab_id: &str, response: KeyResponse) {
    if response.prevent_default {
        event.prevent_default();
    }
    if !response.click {
        return;
    }
    let Some(tab) = element_by_id(tab_id) else {
        return;
    };
    let modifiers = Modifiers::of_key(event);
    click_with_modifiers(&tab, modifiers);
}

/// Whether the event started on the tab itself. The target is compared
/// with the tab, since `currentTarget` is not the tab when Leptos delegates
/// events.
fn starts_on(event: &KeyboardEvent, tab_id: &str) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Some(tab) = element_by_id(tab_id) else {
        return false;
    };
    let tab_target: &EventTarget = tab.as_ref();
    target == *tab_target
}

fn has_focus_in(list: NodeRef<html::Div>) -> bool {
    let Some(list) = list.get_untracked() else {
        return false;
    };
    let active = document().active_element();
    let Some(active) = active else {
        return false;
    };
    let active_node: &web_sys::Node = active.as_ref();
    list.contains(Some(active_node))
}

/// Keeps the press until the pointer is released or cancelled anywhere on
/// the page, as Base UI listens on the document.
fn watch_press_end(
    press: StoredValue<Press>,
    press_end: StoredValue<Option<Closure<dyn Fn()>>, LocalStorage>,
) {
    let has_listener = press_end.with_value(Option::is_some);
    if !has_listener {
        let listener = Closure::<dyn Fn()>::new(move || {
            press.set_value(Press::default());
            stop_watching_press(press_end);
        });
        press_end.set_value(Some(listener));
    }
    press_end.with_value(|listener| {
        let Some(listener) = listener else {
            return;
        };
        let function = listener.as_ref().unchecked_ref();
        let page = document();
        let _ = page.add_event_listener_with_callback(POINTER_UP, function);
        let _ = page.add_event_listener_with_callback(POINTER_CANCEL, function);
    });
}

fn stop_watching_press(press_end: StoredValue<Option<Closure<dyn Fn()>>, LocalStorage>) {
    let _ = press_end.try_with_value(|listener| {
        let Some(listener) = listener else {
            return;
        };
        let function = listener.as_ref().unchecked_ref();
        let page = document();
        let _ = page.remove_event_listener_with_callback(POINTER_UP, function);
        let _ = page.remove_event_listener_with_callback(POINTER_CANCEL, function);
    });
}

fn element_by_id(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}

fn html_element_by_id(id: &str) -> Option<HtmlElement> {
    let element = element_by_id(id)?;
    element.dyn_into::<HtmlElement>().ok()
}

fn focus_element(id: &str) {
    let Some(element) = html_element_by_id(id) else {
        return;
    };
    let _ = element.focus();
}

fn computed_style_of(element: &Element) -> Option<CssStyleDeclaration> {
    let window = window();
    let style = window.get_computed_style(element);
    style.ok().flatten()
}

fn property_of(style: &CssStyleDeclaration, name: &str) -> String {
    let value = style.get_property_value(name);
    value.unwrap_or_default()
}

/// The size `getCssDimensions` reads: the computed width and height, and
/// the offset size.
fn css_size_of(element: &HtmlElement) -> CssSize {
    let style = computed_style_of(element);
    let css_width = style.as_ref().map(|style| property_of(style, "width"));
    let css_height = style.as_ref().map(|style| property_of(style, "height"));
    CssSize {
        css_width: css_width.unwrap_or_default(),
        css_height: css_height.unwrap_or_default(),
        offset_width: f64::from(element.offset_width()),
        offset_height: f64::from(element.offset_height()),
    }
}

/// The chosen tab, as the indicator reads it.
fn read_tab(tab: &HtmlElement, list: &HtmlElement) -> TabReading {
    let style = computed_style_of(tab);
    let transform = style.as_ref().map(|style| property_of(style, "transform"));
    let translate = style.as_ref().map(|style| property_of(style, "translate"));
    let tab_rect = tab.get_bounding_client_rect();
    let list_rect = list.get_bounding_client_rect();
    let (layout_left, layout_top) = layout_offset(tab, list);
    TabReading {
        layout_left,
        layout_top,
        rect_left: tab_rect.left() - list_rect.left(),
        rect_top: tab_rect.top() - list_rect.top(),
        transform: transform.unwrap_or_default(),
        translate: translate.unwrap_or_default(),
        size: css_size_of(tab),
    }
}

/// The list, as the indicator reads it.
fn read_list(list: &HtmlElement) -> ListReading {
    let rect = list.get_bounding_client_rect();
    ListReading {
        size: css_size_of(list),
        rect_width: rect.width(),
        rect_height: rect.height(),
        scroll_left: f64::from(list.scroll_left()),
        scroll_top: f64::from(list.scroll_top()),
        client_left: f64::from(list.client_left()),
        client_top: f64::from(list.client_top()),
        scroll_width: f64::from(list.scroll_width()),
        scroll_height: f64::from(list.scroll_height()),
    }
}

/// The tab's place in the layout, from the list's padding box, as Base
/// UI's `getLayoutOffset` reads it: the offsets of both up their offset
/// parents, less the scroll of the elements between them.
fn layout_offset(tab: &HtmlElement, list: &HtmlElement) -> (f64, f64) {
    let (tab_left, tab_top) = cumulative_offset(tab);
    let (list_left, list_top) = cumulative_offset(list);
    let mut left = tab_left - list_left - f64::from(list.client_left());
    let mut top = tab_top - list_top - f64::from(list.client_top());
    let list_node: &web_sys::Node = list.as_ref();
    let mut node = tab.parent_element();
    while let Some(current) = node {
        let current_node: &web_sys::Node = current.as_ref();
        let is_list = current_node == list_node;
        let is_last = is_last_traversable(&current);
        let Some(html_element) = current.dyn_ref::<HtmlElement>() else {
            break;
        };
        if is_list || is_last {
            break;
        }
        left -= f64::from(html_element.scroll_left());
        top -= f64::from(html_element.scroll_top());
        node = current.parent_element();
    }
    (left, top)
}

fn is_last_traversable(element: &Element) -> bool {
    let name = element.tag_name();
    let lowered = name.to_lowercase();
    lowered == "html" || lowered == "body"
}

/// An element's offset from the page, through its offset parents and
/// their borders.
fn cumulative_offset(element: &HtmlElement) -> (f64, f64) {
    let mut left = 0.0;
    let mut top = 0.0;
    let mut current = Some(element.clone());
    while let Some(present) = current {
        left += f64::from(present.offset_left());
        top += f64::from(present.offset_top());
        let parent = present.offset_parent();
        let parent = parent.and_then(|parent| parent.dyn_into::<HtmlElement>().ok());
        if let Some(parent) = &parent {
            left += f64::from(parent.client_left());
            top += f64::from(parent.client_top());
        }
        current = parent;
    }
    (left, top)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// The tab chosen in the tabs `probe` sees.
    fn chosen_seen(probe: OwnerProbe) -> Option<Option<String>> {
        let seen = probe.read::<TabsContext>();
        seen.map(|tabs| tabs.chosen.get_untracked())
    }

    /// The highlight of the list `probe` sees.
    fn highlight_seen(probe: OwnerProbe) -> Option<RwSignal<usize>> {
        let seen = probe.read::<ListContext>();
        seen.map(|list| list.highlighted)
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <Tabs default_value="a">{first.keep()}</Tabs>
            <Tabs default_value="b">{second.keep()}</Tabs>
            {after.keep()}
        };
        assert_eq!(chosen_seen(first), Some(Some("a".to_string())));
        assert_eq!(chosen_seen(second), Some(Some("b".to_string())));
        assert_eq!(chosen_seen(after), None);
    }

    #[test]
    fn sibling_lists_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <Tabs>
                <TabsList>{first.keep()}</TabsList>
                <TabsList>{second.keep()}</TabsList>
                {after.keep()}
            </Tabs>
        };
        let first_seen = highlight_seen(first);
        let second_seen = highlight_seen(second);
        assert!(first_seen.is_some());
        assert!(second_seen.is_some());
        assert_ne!(first_seen, second_seen);
        assert_eq!(highlight_seen(after), None);
    }
}

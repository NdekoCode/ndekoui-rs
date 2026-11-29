//! The headless tabs: Base UI's `Tabs`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::tabs::{Tabs, TabsIndicator, TabsList, TabsPanel, TabsTab};
//!
//! rsx! {
//!     Tabs { default_value: "overview",
//!         TabsList {
//!             TabsTab { value: "overview", "Overview" }
//!             TabsTab { value: "activity", "Activity" }
//!             TabsIndicator {}
//!         }
//!         TabsPanel { value: "overview", "The project at a glance." }
//!         TabsPanel { value: "activity", "What changed, newest first." }
//!     }
//! }
//! ```
//!
//! The list moves its highlight with the arrow keys, Home and End, and one
//! tab at a time sits in the tab order. A tab is chosen by a click, by
//! Enter or Space, or on focus with `activate_on_focus`. Tabs and panels
//! match by `value`. A tab's index is its place among the tabs the list
//! has created, which is the page's order for tabs drawn in order.
//!
//! A script reads the boxes of the list's tabs once the list has mounted,
//! and again each time the list or a tab changes size, since Dioxus
//! desktop and mobile run Rust outside the webview. The list carries its
//! `data-ndekoui-tabs` mark once it has mounted, so the script finds it and
//! the server render has none. The indicator then takes the chosen tab's
//! box from those readings in the render that changes the choice, and
//! writes the CSS variables Base UI writes: `--active-tab-left`,
//! `--active-tab-width` and the others.

use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::button::{
    self as button_rules, ButtonElement, ButtonState, CompositeButtonState, KeyEvent, KeyResponse,
};
use ndekoui_core::composite::{
    self, CompositeItem, highlight_after_change, initial_highlight, item_tab_index,
};
use ndekoui_core::tabs::{
    ActivationDirection, ChosenTab, CssSize, IndicatorBox, ListReading, TabReading, TabStanding,
    activation_direction, highlight_follows_choice, indicator_box, list_options,
};
use serde::Deserialize;

use crate::button::{Button as ButtonPrimitive, bool_text, handle_key, presence};
use crate::id::use_id;

/// The script that reads the list's tabs.
const SCRIPT: &str = include_str!("tabs.js");
/// Where the script takes the mark of its list.
const MARK_SLOT: &str = "__MARK__";
/// A tab's role does not read text as it is typed, so Space always clicks
/// it.
const NAVIGATES_TEXT: bool = false;
/// The `data-index` of a panel before the page has it, as Base UI's server
/// render writes it.
const NO_INDEX: i32 = -1;

/// The number of the next list, for its mark.
static NEXT_LIST: AtomicU64 = AtomicU64::new(0);

/// A tab, as the root knows it.
#[derive(Clone)]
struct TabRecord {
    value: String,
    id: String,
    is_disabled: bool,
    element: Option<Rc<MountedData>>,
}

/// A panel the page has, open or kept mounted.
#[derive(Clone, PartialEq)]
struct PanelEntry {
    value: String,
    id: String,
}

/// What the script reads from the page.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct PageReading {
    tabs: Vec<PageTab>,
    list: PageList,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageTab {
    layout_left: f64,
    layout_top: f64,
    rect_left: f64,
    rect_top: f64,
    transform: String,
    translate: String,
    size: PageSize,
    is_skipped: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageSize {
    css_width: String,
    css_height: String,
    offset_width: f64,
    offset_height: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageList {
    size: PageSize,
    rect_width: f64,
    rect_height: f64,
    scroll_left: f64,
    scroll_top: f64,
    client_left: f64,
    client_top: f64,
    scroll_width: f64,
    scroll_height: f64,
}

impl From<&PageSize> for CssSize {
    fn from(size: &PageSize) -> Self {
        CssSize {
            css_width: size.css_width.clone(),
            css_height: size.css_height.clone(),
            offset_width: size.offset_width,
            offset_height: size.offset_height,
        }
    }
}

impl From<&PageTab> for TabReading {
    fn from(tab: &PageTab) -> Self {
        TabReading {
            layout_left: tab.layout_left,
            layout_top: tab.layout_top,
            rect_left: tab.rect_left,
            rect_top: tab.rect_top,
            transform: tab.transform.clone(),
            translate: tab.translate.clone(),
            size: CssSize::from(&tab.size),
        }
    }
}

impl From<&PageList> for ListReading {
    fn from(list: &PageList) -> Self {
        ListReading {
            size: CssSize::from(&list.size),
            rect_width: list.rect_width,
            rect_height: list.rect_height,
            scroll_left: list.scroll_left,
            scroll_top: list.scroll_top,
            client_left: list.client_left,
            client_top: list.client_top,
            scroll_width: list.scroll_width,
            scroll_height: list.scroll_height,
        }
    }
}

/// What the root shares with its list, tabs, panels and indicator.
#[derive(Clone, Copy)]
struct TabsContext {
    chosen: Signal<Option<String>>,
    direction: Signal<ActivationDirection>,
    orientation: Signal<Orientation>,
    /// Whether the caller holds the chosen value, as of the last render.
    is_held_by_caller: CopyValue<bool>,
    on_value_change: CopyValue<Option<EventHandler<String>>>,
    tabs: CopyValue<Vec<TabRecord>>,
    panels: Signal<Vec<PanelEntry>>,
    readings: Signal<Option<PageReading>>,
    /// Set once the page has the tabs: the attributes Base UI only writes
    /// in the browser wait for it, so the server render matches React's.
    is_mounted: Signal<bool>,
}

impl TabsContext {
    /// Chooses `next` as the user does: the caller hears of it, and the
    /// tabs show it unless the caller holds the value.
    fn choose(self, next: String) {
        let on_value_change = *self.on_value_change.peek();
        if let Some(handler) = on_value_change {
            handler.call(next.clone());
        }
        let is_held_by_caller = *self.is_held_by_caller.peek();
        if !is_held_by_caller {
            self.show(Some(next));
        }
    }

    /// Shows `next`, with the way the choice moved.
    fn show(self, next: Option<String>) {
        let last = self.chosen.peek().clone();
        let is_same = last == next;
        if is_same {
            return;
        }
        let orientation = *self.orientation.peek();
        let tabs = self.tabs.peek();
        let readings = self.readings.peek();
        let direction = direction_between(
            orientation,
            &tabs,
            readings.as_ref(),
            last.as_deref(),
            next.as_deref(),
        );
        drop(tabs);
        drop(readings);
        let mut chosen = self.chosen;
        chosen.set(next);
        let mut current_direction = self.direction;
        current_direction.set(direction);
    }

    fn is_chosen(self, value: &str) -> bool {
        let chosen = self.chosen.read();
        chosen.as_deref() == Some(value)
    }

    fn orientation_name(self) -> &'static str {
        let orientation = self.orientation.read();
        orientation.as_str()
    }

    fn direction_name(self) -> &'static str {
        let direction = self.direction.read();
        direction.as_str()
    }
}

/// What the list shares with its tabs and its indicator.
#[derive(Clone, Copy)]
struct ListContext {
    highlighted: Signal<usize>,
    activate_on_focus: CopyValue<bool>,
    has_focus: Signal<bool>,
}

/// Base UI's `Tabs.Root`: a `<div>` that holds the chosen value, with its
/// orientation in `data-orientation` and the way the choice last moved in
/// `data-activation-direction`.
///
/// `value` makes the tabs show the caller's choice, and `default_value`
/// gives the one they start with. Without either, the first tab that is not
/// disabled is chosen once the page has the tabs. Other attributes reach
/// the `<div>` through `attributes`.
#[component]
pub fn Tabs(
    /// The chosen value, held by the caller.
    #[props(into)]
    value: Option<String>,
    /// The value chosen first, when the caller does not hold it.
    #[props(into)]
    default_value: Option<String>,
    /// Runs with the new value each time the user chooses a tab.
    on_value_change: Option<EventHandler<String>>,
    /// Which way the tabs lie.
    #[props(default)]
    orientation: Orientation,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let starting = value.clone().or_else(|| default_value.clone());
    let context = use_context_provider(|| TabsContext {
        chosen: Signal::new(starting),
        direction: Signal::new(ActivationDirection::None),
        orientation: Signal::new(orientation),
        is_held_by_caller: CopyValue::new(false),
        on_value_change: CopyValue::new(None),
        tabs: CopyValue::new(Vec::new()),
        panels: Signal::new(Vec::new()),
        readings: Signal::new(None),
        is_mounted: Signal::new(false),
    });
    let mut is_held_by_caller = context.is_held_by_caller;
    is_held_by_caller.set(value.is_some());
    let mut latest_handler = context.on_value_change;
    latest_handler.set(on_value_change);
    let mut current_orientation = context.orientation;
    let has_new_orientation = *current_orientation.peek() != orientation;
    if has_new_orientation {
        current_orientation.set(orientation);
    }
    if let Some(held) = value {
        context.show(Some(held));
    }
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut is_mounted = context.is_mounted;
        is_mounted.set(true);
    });
    use_effect(move || {
        let has_mounted = (context.is_mounted)();
        let is_held = *context.is_held_by_caller.peek();
        let should_check = has_mounted && !is_held;
        if !should_check {
            return;
        }
        let current = context.chosen.peek().clone();
        let tabs = context.tabs.peek();
        let fallback = fallback_choice(&tabs, current.as_deref());
        drop(tabs);
        let Some(fallback) = fallback else {
            return;
        };
        context.show(Some(fallback.clone()));
        let on_value_change = *context.on_value_change.peek();
        if let Some(handler) = on_value_change {
            handler.call(fallback);
        }
    });

    rsx! {
        div {
            "data-orientation": context.orientation_name(),
            "data-activation-direction": context.direction_name(),
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Tabs.List`: a `<div>` with the `tablist` role that moves its
/// highlight with the arrow keys of its orientation, Home and End, wrapping
/// at the ends unless `loop_focus` is false. Other attributes reach the
/// `<div>` through `attributes`.
#[component]
pub fn TabsList(
    /// Whether a tab is chosen as soon as it gets the focus.
    #[props(default)]
    activate_on_focus: bool,
    /// Whether the keys wrap from the last tab to the first, and back.
    #[props(default = true)]
    loop_focus: bool,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tabs = use_context::<TabsContext>();
    let number = use_hook(|| NEXT_LIST.fetch_add(1, Ordering::Relaxed));
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let list = use_context_provider(|| ListContext {
        highlighted: Signal::new(0),
        activate_on_focus: CopyValue::new(activate_on_focus),
        has_focus: Signal::new(false),
    });
    let mut latest_activation = list.activate_on_focus;
    latest_activation.set(activate_on_focus);
    let has_first_highlight = use_hook(|| CopyValue::new(false));
    let highlighted_id = use_hook(|| CopyValue::new(None::<String>));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = (tabs.is_mounted)();
        if !has_mounted {
            return;
        }
        open_script(number, script, tabs.readings);
    });
    use_effect(move || {
        let position = (list.highlighted)();
        let records = tabs.tabs.peek();
        let id = id_at(&records, position);
        drop(records);
        let mut kept_id = highlighted_id;
        kept_id.set(id);
    });
    // The readings change once the page has the tabs, and again after tabs
    // come or go, so the tab stop is placed, then follows its tab.
    use_effect(move || {
        let has_mounted = (tabs.is_mounted)();
        let readings = tabs.readings.read();
        if !has_mounted {
            return;
        }
        let has_readings = readings.is_some();
        let records = tabs.tabs.peek();
        let chosen = tabs.chosen.peek();
        let items = composite_items(&records, readings.as_ref(), chosen.as_deref());
        drop(chosen);
        drop(readings);
        let mut highlighted = list.highlighted;
        let current = *highlighted.peek();
        let is_first = !*has_first_highlight.peek();
        let next = next_tab_stop(&records, &items, current, is_first, highlighted_id);
        let next_id = id_at(&records, next);
        drop(records);
        if has_readings {
            let mut has_first = has_first_highlight;
            has_first.set(true);
        }
        let mut kept_id = highlighted_id;
        kept_id.set(next_id);
        let has_moved = next != current;
        if has_moved {
            highlighted.set(next);
        }
    });
    use_drop(move || close_script(script));
    let has_mounted = (tabs.is_mounted)();
    let mark = has_mounted.then(|| number.to_string());
    let orientation = *tabs.orientation.read();
    let is_vertical = orientation == Orientation::Vertical;
    let aria_orientation = is_vertical.then_some(orientation.as_str());
    let key_down = move |event: KeyboardEvent| {
        let orientation = *tabs.orientation.peek();
        let options = list_options(orientation, loop_focus);
        let key = event.key().to_string();
        let held = held_keys(&event);
        let records = tabs.tabs.peek();
        let readings = tabs.readings.peek();
        let chosen = tabs.chosen.peek();
        let items = composite_items(&records, readings.as_ref(), chosen.as_deref());
        drop(chosen);
        drop(readings);
        let mut highlighted = list.highlighted;
        let current = *highlighted.peek();
        let next = composite::composite_key_down(options, &key, held, current, &items);
        let Some(next) = next else {
            return;
        };
        event.stop_propagation();
        event.prevent_default();
        let element = records.get(next).and_then(|record| record.element.clone());
        drop(records);
        highlighted.set(next);
        let Some(element) = element else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    };
    let mut has_focus = list.has_focus;

    rsx! {
        div {
            "data-orientation": tabs.orientation_name(),
            "data-activation-direction": tabs.direction_name(),
            role: "tablist",
            "aria-orientation": aria_orientation,
            "data-ndekoui-tabs": mark,
            class,
            onkeydown: key_down,
            onfocusin: move |_| has_focus.set(true),
            onfocusout: move |_| has_focus.set(false),
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Tabs.Tab`: a `<button>` with the `tab` role, drawn by the
/// headless `Button`. It stays in the tab order while disabled, announced
/// by `aria-disabled`, as Base UI keeps it. Other attributes reach the
/// `<button>` through `attributes`.
#[component]
pub fn TabsTab(
    /// The value the tab chooses, which its panel shares.
    #[props(into)]
    value: String,
    /// Whether the tab ignores the user.
    #[props(default)]
    disabled: bool,
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tabs = use_context::<TabsContext>();
    let list = use_context::<ListContext>();
    let fallback_id = use_id();
    let tab_id = use_hook(|| id.clone().unwrap_or(fallback_id));
    let registered_id = tab_id.clone();
    let registered_value = value.clone();
    use_hook(move || {
        let record = TabRecord {
            value: registered_value,
            id: registered_id,
            is_disabled: disabled,
            element: None,
        };
        let mut records = tabs.tabs;
        records.write().push(record);
    });
    let mut records = tabs.tabs;
    if let Some(record) = find_record(&mut records.write(), &tab_id) {
        record.is_disabled = disabled;
    }
    let leaving_id = tab_id.clone();
    use_drop(move || {
        let mut records = tabs.tabs;
        records.write().retain(|record| record.id != leaving_id);
    });
    let mut press = use_hook(|| CopyValue::new(false));
    let index = index_of_id(&tabs.tabs.peek(), &tab_id);
    let is_active = tabs.is_chosen(&value);
    let has_mounted = (tabs.is_mounted)();
    let highlighted = (list.highlighted)();
    let is_at_highlight = index == Some(highlighted);
    let is_highlighted = has_mounted && is_at_highlight;
    let tab_index = item_tab_index(is_highlighted);
    let panels = tabs.panels.read();
    let panel_id = panel_id_of(&panels, &value);
    drop(panels);
    let controls = panel_id.filter(|_| has_mounted);
    let active_mark = presence(is_active);
    let selected = bool_text(is_active);

    let follow_id = tab_id.clone();
    let follow_value = value.clone();
    use_effect(move || {
        let has_mounted = (tabs.is_mounted)();
        let highlighted = (list.highlighted)();
        // Read, not followed: focus leaving the list keeps the tab stop where
        // the keys left it, as Base UI reads the focus only when the choice
        // or the highlight changes.
        let has_focus_in_list = *list.has_focus.peek();
        let is_chosen = tabs.is_chosen(&follow_value);
        let position = index_of_id(&tabs.tabs.peek(), &follow_id);
        let (true, Some(position)) = (has_mounted, position) else {
            return;
        };
        let standing = TabStanding {
            is_chosen,
            is_highlighted: highlighted == position,
            has_focus_in_list,
            is_disabled: disabled,
        };
        let follows = highlight_follows_choice(standing);
        if follows {
            let mut highlighted = list.highlighted;
            highlighted.set(position);
        }
    });

    let click_value = value.clone();
    let click = move |_event: MouseEvent| {
        activate(tabs, &click_value, disabled);
    };
    let button_state = ButtonState {
        disabled,
        focusable_when_disabled: true,
    };
    let key_down = move |event: KeyboardEvent| {
        handle_key(
            ButtonElement::Native,
            button_state,
            event,
            None,
            tab_key_down,
        );
    };
    let key_up = move |event: KeyboardEvent| {
        handle_key(ButtonElement::Native, button_state, event, None, tab_key_up);
    };
    let pointer_value = value.clone();
    let pointer_down = move |event: PointerEvent| {
        let is_skipped = tabs.is_chosen(&pointer_value) || disabled;
        if is_skipped {
            return;
        }
        let is_main_button = event.trigger_button() == Some(MouseButton::Primary);
        let is_pressing_aside = !is_main_button;
        press.set(is_pressing_aside);
    };
    let focus_id = tab_id.clone();
    let focus_value = value.clone();
    let focus = move |_event: FocusEvent| {
        // The tab's focus comes before the list's focusin: the list holds
        // the focus from here, so the choice no longer moves the tab stop.
        let mut has_focus = list.has_focus;
        has_focus.set(true);
        let position = index_of_id(&tabs.tabs.peek(), &focus_id);
        let current = *list.highlighted.peek();
        let moved = position.filter(|position| *position != current);
        // A write of the same value would wake the effects, where React
        // keeps the same state and Base UI runs none.
        if let Some(position) = moved {
            let mut highlighted = list.highlighted;
            highlighted.set(position);
        }
        let is_pressing_aside = *press.peek();
        let activates = *list.activate_on_focus.peek() && !is_pressing_aside;
        if activates {
            activate(tabs, &focus_value, disabled);
        }
    };
    let mounted_id = tab_id.clone();
    let mounted = move |event: MountedEvent| {
        let element = event.data();
        let mut records = tabs.tabs;
        if let Some(record) = find_record(&mut records.write(), &mounted_id) {
            record.element = Some(element);
        }
    };

    rsx! {
        ButtonPrimitive {
            disabled,
            focusable_when_disabled: true,
            tabindex: tab_index,
            class,
            onclick: click,
            onkeydown: key_down,
            onkeyup: key_up,
            onpointerdown: pointer_down,
            onpointerup: move |_| press.set(false),
            onpointercancel: move |_| press.set(false),
            onpointerleave: move |_| press.set(false),
            onfocus: focus,
            onmounted: mounted,
            role: "tab",
            "data-active": active_mark,
            "data-orientation": tabs.orientation_name(),
            "data-activation-direction": tabs.direction_name(),
            "aria-selected": selected,
            "aria-controls": controls,
            id: tab_id,
            "data-composite-item-active": active_mark,
            attributes,
            {children}
        }
    }
}

/// Base UI's `Tabs.Panel`: a `<div>` with the `tabpanel` role, drawn while
/// its value is chosen, or always with `keep_mounted`, hidden and inert
/// while another is chosen. Other attributes reach the `<div>` through
/// `attributes`.
#[component]
pub fn TabsPanel(
    /// The value of the tab that shows the panel.
    #[props(into)]
    value: String,
    /// Whether the panel stays in the page while another is chosen.
    #[props(default)]
    keep_mounted: bool,
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tabs = use_context::<TabsContext>();
    let fallback_id = use_id();
    let panel_id = use_hook(|| id.clone().unwrap_or(fallback_id));
    let is_open = tabs.is_chosen(&value);
    let should_render = keep_mounted || is_open;
    let registered = PanelEntry {
        value: value.clone(),
        id: panel_id.clone(),
    };
    let follow = use_reactive(
        (&should_render, &registered),
        move |(is_rendered, entry)| {
            let mut panels = tabs.panels;
            let is_listed = panels.peek().contains(&entry);
            let needs_change = is_listed != is_rendered;
            if !needs_change {
                return;
            }
            if is_rendered {
                panels.write().push(entry);
                return;
            }
            panels.write().retain(|panel| panel.id != entry.id);
        },
    );
    use_effect(follow);
    let leaving_id = panel_id.clone();
    use_drop(move || {
        let mut panels = tabs.panels;
        let Ok(mut entries) = panels.try_write() else {
            return;
        };
        entries.retain(|panel| panel.id != leaving_id);
    });
    if !should_render {
        return rsx! {};
    }
    let has_mounted = (tabs.is_mounted)();
    let data_index = panel_index_of(has_mounted, &tabs.panels.read(), &panel_id);
    let records = tabs.tabs.peek();
    let tab_id = tab_id_of(&records, &value);
    drop(records);
    let labelled_by = tab_id.filter(|_| has_mounted);
    let is_closed = !is_open;
    let closed_mark = presence(is_closed);
    let inert = inert_of(is_closed);
    let tab_index = panel_tab_index(is_open);

    rsx! {
        div {
            "data-orientation": tabs.orientation_name(),
            "data-activation-direction": tabs.direction_name(),
            id: panel_id,
            role: "tabpanel",
            tabindex: tab_index,
            "aria-labelledby": labelled_by,
            hidden: is_closed,
            "data-hidden": closed_mark,
            inert,
            "data-index": data_index,
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Tabs.Indicator`: a `<span>` the list draws under the chosen
/// tab, with the CSS variables of that tab's box. It stays `hidden` until
/// the chosen tab has a size. Other attributes reach the `<span>` through
/// `attributes`.
#[component]
pub fn TabsIndicator(
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let tabs = use_context::<TabsContext>();
    let chosen = tabs.chosen.read().clone();
    let Some(chosen) = chosen else {
        return rsx! {};
    };
    let has_mounted = (tabs.is_mounted)();
    let readings = tabs.readings.read();
    let records = tabs.tabs.peek();
    let indicator = measured_box(has_mounted, &records, readings.as_ref(), &chosen);
    drop(records);
    drop(readings);
    let style = indicator.map(|indicator| indicator.style());
    let is_drawn = indicator.is_some_and(|indicator| indicator.is_drawn());
    let is_hidden = !is_drawn;

    rsx! {
        span {
            "data-orientation": tabs.orientation_name(),
            "data-activation-direction": tabs.direction_name(),
            role: "presentation",
            hidden: is_hidden,
            style,
            class,
            ..attributes,
        }
    }
}

/// The box of the indicator under the chosen tab, once the script has read
/// the page.
fn measured_box(
    has_mounted: bool,
    records: &[TabRecord],
    readings: Option<&PageReading>,
    chosen: &str,
) -> Option<IndicatorBox> {
    if !has_mounted {
        return None;
    }
    let readings = readings?;
    let position = index_of_value(records, Some(chosen))?;
    let tab = readings.tabs.get(position)?;
    let tab_reading = TabReading::from(tab);
    let list_reading = ListReading::from(&readings.list);
    Some(indicator_box(&tab_reading, &list_reading))
}

/// Chooses the tab's value, unless it is already chosen or disabled.
fn activate(tabs: TabsContext, value: &str, is_disabled: bool) {
    let is_chosen = tabs.is_chosen(value);
    let is_skipped = is_chosen || is_disabled;
    if is_skipped {
        return;
    }
    tabs.choose(value.to_string());
}

/// A tab's `keydown`, by the rules of a button inside a composite: Space
/// clicks the tab at once. The headless `Button` applies the answer.
fn tab_key_down(element: ButtonElement, state: ButtonState, event: KeyEvent) -> KeyResponse {
    let tab_state = composite_state_of(state);
    button_rules::composite_key_down(element, tab_state, event, NAVIGATES_TEXT)
}

/// A tab's `keyup`: releasing Space loses its default, so the browser does
/// not click the tab a second time.
fn tab_key_up(element: ButtonElement, state: ButtonState, event: KeyEvent) -> KeyResponse {
    let tab_state = composite_state_of(state);
    button_rules::composite_key_up(element, tab_state, event)
}

/// A tab's state as a composite button: it always gives
/// `focusableWhenDisabled`.
fn composite_state_of(state: ButtonState) -> CompositeButtonState {
    CompositeButtonState {
        disabled: state.disabled,
        focusable_when_disabled: Some(state.focusable_when_disabled),
    }
}

/// The modifier keys the composite reads, as `getModifierState` gives them.
fn held_keys(event: &KeyboardEvent) -> composite::Modifiers {
    let modifiers = event.modifiers();
    composite::Modifiers {
        shift: modifiers.shift(),
        control: modifiers.ctrl(),
        alt: modifiers.alt(),
        meta: modifiers.meta(),
    }
}

/// Starts the script that reads the list's tabs, once.
fn open_script(
    number: u64,
    script: CopyValue<Option<Eval>>,
    readings: Signal<Option<PageReading>>,
) {
    let is_open = script.peek().is_some();
    if is_open {
        return;
    }
    let mark = number.to_string();
    let source = SCRIPT.replace(MARK_SLOT, &mark);
    let opened = document::eval(&source);
    let mut stored = script;
    stored.set(Some(opened));
    spawn(listen(opened, readings));
}

/// Tells the script to stop watching the page.
fn close_script(script: CopyValue<Option<Eval>>) {
    let opened = script.try_peek();
    let Ok(opened) = opened else {
        return;
    };
    let Some(opened) = *opened else {
        return;
    };
    let _ = opened.send(true);
}

/// Keeps the script's readings for as long as the list lives.
async fn listen(mut script: Eval, mut readings: Signal<Option<PageReading>>) {
    loop {
        let received = script.recv::<PageReading>().await;
        match received {
            Ok(reading) => keep_reading(&mut readings, reading),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// Keeps a reading that differs from the last one, so an unchanged page
/// draws nothing again.
fn keep_reading(readings: &mut Signal<Option<PageReading>>, reading: PageReading) {
    let is_same = readings.peek().as_ref() == Some(&reading);
    if is_same {
        return;
    }
    readings.set(Some(reading));
}

/// The way the choice moved from `last` to `next`, from the tabs' boxes.
fn direction_between(
    orientation: Orientation,
    records: &[TabRecord],
    readings: Option<&PageReading>,
    last: Option<&str>,
    next: Option<&str>,
) -> ActivationDirection {
    let last_tab = last.map(|value| chosen_tab(orientation, records, readings, value));
    let next_tab = next.map(|value| chosen_tab(orientation, records, readings, value));
    activation_direction(orientation, last_tab, next_tab)
}

fn chosen_tab<'a>(
    orientation: Orientation,
    records: &[TabRecord],
    readings: Option<&PageReading>,
    value: &'a str,
) -> ChosenTab<'a> {
    let edge = edge_of(orientation, records, readings, value);
    ChosenTab { value, edge }
}

/// The left edge of a tab's box in a row, its top edge in a column, from
/// the list's box.
fn edge_of(
    orientation: Orientation,
    records: &[TabRecord],
    readings: Option<&PageReading>,
    value: &str,
) -> Option<f64> {
    let readings = readings?;
    let position = index_of_value(records, Some(value))?;
    let tab = readings.tabs.get(position)?;
    if orientation == Orientation::Vertical {
        return Some(tab.rect_top);
    }
    Some(tab.rect_left)
}

/// The value the root falls back to once the page has its tabs, when the
/// chosen one names no tab: the first tab that is not disabled.
fn fallback_choice(records: &[TabRecord], chosen: Option<&str>) -> Option<String> {
    let is_present = index_of_value(records, chosen).is_some();
    if is_present {
        return None;
    }
    let mut enabled = records.iter().filter(|record| !record.is_disabled);
    let first = enabled.next()?;
    Some(first.value.clone())
}

/// The tabs as the composite reads them: passed over by the keys when the
/// script last read them hidden or natively disabled, as Base UI's
/// composite list skips them, and active when chosen.
fn composite_items(
    records: &[TabRecord],
    readings: Option<&PageReading>,
    chosen: Option<&str>,
) -> Vec<CompositeItem> {
    let mut items = Vec::with_capacity(records.len());
    for (position, record) in records.iter().enumerate() {
        let is_chosen = chosen == Some(record.value.as_str());
        let item = CompositeItem {
            disabled: is_skipped_at(readings, position),
            active: is_chosen,
        };
        items.push(item);
    }
    items
}

fn is_skipped_at(readings: Option<&PageReading>, position: usize) -> bool {
    let Some(readings) = readings else {
        return false;
    };
    let tab = readings.tabs.get(position);
    tab.is_some_and(|tab| tab.is_skipped)
}

/// The tab that holds the list's tab stop once the tabs reach the list, or
/// once tabs came or went: the highlight follows the tab it was on, as Base
/// UI's composite does.
fn next_tab_stop(
    records: &[TabRecord],
    items: &[CompositeItem],
    current: usize,
    is_first: bool,
    highlighted_id: CopyValue<Option<String>>,
) -> usize {
    if is_first {
        return initial_highlight(items, current);
    }
    let kept_id = highlighted_id.peek();
    let Some(id) = kept_id.as_deref() else {
        return highlight_after_change(items, current, None);
    };
    let kept = index_of_id(records, id);
    highlight_after_change(items, current, kept)
}

fn id_at(records: &[TabRecord], position: usize) -> Option<String> {
    let record = records.get(position)?;
    Some(record.id.clone())
}

fn find_record<'a>(records: &'a mut [TabRecord], id: &str) -> Option<&'a mut TabRecord> {
    records.iter_mut().find(|record| record.id == id)
}

fn index_of_value(records: &[TabRecord], value: Option<&str>) -> Option<usize> {
    let value = value?;
    records.iter().position(|record| record.value == value)
}

fn index_of_id(records: &[TabRecord], id: &str) -> Option<usize> {
    records.iter().position(|record| record.id == id)
}

fn tab_id_of(records: &[TabRecord], value: &str) -> Option<String> {
    let record = records.iter().find(|record| record.value == value)?;
    Some(record.id.clone())
}

fn panel_id_of(entries: &[PanelEntry], value: &str) -> Option<String> {
    let entry = entries.iter().find(|entry| entry.value == value)?;
    Some(entry.id.clone())
}

/// A panel's `data-index`: its place among the panels the page has, once
/// mounted.
fn panel_index_of(has_mounted: bool, entries: &[PanelEntry], id: &str) -> i32 {
    if !has_mounted {
        return NO_INDEX;
    }
    let position = entries.iter().position(|entry| entry.id == id);
    let Some(position) = position else {
        return NO_INDEX;
    };
    i32::try_from(position).unwrap_or(NO_INDEX)
}

/// A closed panel is inert. The page reads `inert="false"`, which Dioxus
/// writes for `false`, as inert too, so an open panel has no attribute.
fn inert_of(is_closed: bool) -> Option<bool> {
    if is_closed {
        return Some(true);
    }
    None
}

fn panel_tab_index(is_open: bool) -> i32 {
    if is_open {
        return 0;
    }
    -1
}

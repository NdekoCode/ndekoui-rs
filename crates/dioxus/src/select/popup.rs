//! The popup of a select, as Base UI's `Select.Portal`,
//! `Select.Positioner`, `Select.Popup`, `Select.List` and the scroll
//! arrows.

use dioxus::prelude::*;
use ndekoui_core::popup::{InteractionType, closed_attribute, open_attribute};
use ndekoui_core::scroll_area::{
    DISABLE_SCROLLBAR_CLASS, DISABLE_SCROLLBAR_PRECEDENCE, DISABLE_SCROLLBAR_STYLE,
};
use ndekoui_core::select::{
    ItemBox, ListScroll, SCROLL_ARROW_STEP_MS, ScrollArrows, arrow_step_target, scroll_arrows,
};
use serde::Deserialize;

use super::{Select, SelectContext, use_select};
use crate::button::presence;
use crate::focus_trap::FocusGuard;
use crate::id::use_id;
use crate::internal_backdrop::InternalBackdrop;
use crate::motion::use_transition_status;
use crate::portal::Portal;
use crate::position::{
    Align, AnchorPosition, DROPDOWN_COLLISION_AVOIDANCE, PositionerOptions, Side,
    use_anchor_position,
};
use crate::time::wait_ms;

const PRESENTATION: &str = "presentation";
const LISTBOX: &str = "listbox";
const PRESENT: &str = "";
const NONE: &str = "none";
const TRUE: &str = "true";
const UP: &str = "up";
const DOWN: &str = "down";
const ABSOLUTE: &str = "absolute";

/// Reads the scroll of an element and, when asked, the boxes of the items
/// whose marks start with a prefix and the height of an arrow.
const READ_SCROLL: &str = r#"
const [scrollerId, prefix, arrowId] = await dioxus.recv();
const scroller = document.getElementById(scrollerId);
if (!scroller) {
  dioxus.send(null);
} else {
  const items = prefix ? document.querySelectorAll(`[data-ndekoui-select-item^="${prefix}"]`) : [];
  const boxes = Array.from(items, (item) => ({ top: item.offsetTop, height: item.offsetHeight }));
  const arrow = arrowId ? document.getElementById(arrowId) : null;
  dioxus.send({
    scrollTop: scroller.scrollTop,
    scrollHeight: scroller.scrollHeight,
    clientHeight: scroller.clientHeight,
    boxes,
    arrowHeight: arrow ? arrow.offsetHeight : 0,
  });
}
"#;

/// Scrolls an element to an offset.
const SET_SCROLL: &str = r#"
const [id, top] = await dioxus.recv();
const scroller = document.getElementById(id);
if (scroller) {
  scroller.scrollTop = top;
}
"#;

/// An element's scroll, with the items and an arrow when asked for.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageScroll {
    scroll_top: f64,
    scroll_height: f64,
    client_height: f64,
    boxes: Vec<PageBox>,
    arrow_height: f64,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
struct PageBox {
    top: f64,
    height: f64,
}

impl PageScroll {
    fn scroll(&self) -> ListScroll {
        ListScroll {
            scroll_top: self.scroll_top,
            scroll_height: self.scroll_height,
            client_height: self.client_height,
        }
    }

    fn boxes(&self) -> Vec<ItemBox> {
        let mut boxes = Vec::with_capacity(self.boxes.len());
        for page_box in &self.boxes {
            let item_box = ItemBox {
                top: page_box.top,
                height: page_box.height,
            };
            boxes.push(item_box);
        }
        boxes
    }
}

/// Draws its children in a portal while the popup is in the page, as Base
/// UI's `Select.Portal`: open, closing, or hidden while the trigger has
/// the focus.
#[component]
pub fn SelectPortal(children: Element) -> Element {
    let select = use_select().select;
    let is_drawn = select.is_drawn();
    if !is_drawn {
        return rsx! {};
    }
    let is_open = select.is_open();
    rsx! {
        Portal { guards: is_open, {children} }
    }
}

/// Where the positioner placed the popup, which the popup reports.
#[derive(Clone, Copy)]
struct Placement {
    anchored: AnchorPosition,
}

/// Places the popup next to the trigger, as Base UI's
/// `Select.Positioner`, over the transparent layer that catches the
/// presses outside a modal select. Other attributes reach its `<div>`.
#[component]
pub fn SelectPositioner(
    /// The side of the trigger the popup goes on.
    side: Option<Side>,
    /// The gap between the trigger and the popup, in pixels.
    #[props(default)]
    side_offset: f64,
    /// How the popup lines up with the trigger along the side.
    align: Option<Align>,
    /// How far the popup moves along the side, in pixels.
    #[props(default)]
    align_offset: f64,
    /// The positioner's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let select = use_select().select;
    let options = PositionerOptions {
        side: side.unwrap_or(Side::Bottom),
        side_offset,
        align: align.unwrap_or(Align::Center),
        align_offset,
        collision_avoidance: DROPDOWN_COLLISION_AVOIDANCE,
        ..PositionerOptions::default()
    };
    let anchored = use_anchor_position(options, Some(select.anchor));
    use_context_provider(|| Placement { anchored });
    let placed_side = anchored.side().as_str();
    let current_side = *select.side.peek();
    let side_changed = current_side != Some(placed_side);
    if side_changed {
        let mut held = select.side;
        held.set(Some(placed_side));
    }
    use_drop(move || {
        let mut in_page = select.positioner_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
        let mut side = select.side;
        let _ = side.try_write().map(|mut held| *held = None);
    });
    let mounted = move |event: MountedEvent| {
        anchored.on_positioner_mounted(event);
        let mut in_page = select.positioner_in_page;
        in_page.set(true);
    };
    let is_open = select.is_open();
    let is_mounted = select.transition.is_mounted();
    let draws_backdrop = is_mounted && select.modal;
    let trigger_id = select.shown_trigger_id();
    let starting = select.transition.starting_style();
    let is_starting = starting.is_some();
    let pointer_events = (!is_open).then_some(NONE);
    let transition = is_starting.then_some(NONE);
    let anchor_hidden = presence(anchored.anchor_hidden());
    let id = select.positioner_id.cloned();
    rsx! {
        if draws_backdrop {
            InternalBackdrop { inert: !is_open, cutout_id: trigger_id }
        }
        div {
            id,
            role: PRESENTATION,
            hidden: !is_mounted,
            style: anchored.positioner_style(),
            opacity: anchored.positioner_opacity(),
            pointer_events,
            transition,
            class,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-anchor-hidden": anchor_hidden,
            "data-side": placed_side,
            "data-align": anchored.align().as_str(),
            "data-ndekoui-positioner": anchored.positioner_mark(),
            onmounted: mounted,
            ..attributes,
            {children}
        }
    }
}

/// The popup itself, as Base UI's `Select.Popup`: it takes the keys that
/// move the highlight and the characters typed to find an item. Without a
/// `SelectList` it is the list. Other attributes reach its `<div>`.
#[component]
pub fn SelectPopup(
    /// The popup's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_select();
    let select = context.select;
    let placement = try_use_context::<Placement>();
    let placement = placement.expect("SelectPopup is drawn inside SelectPositioner");
    let anchored = placement.anchored;
    let has_list = (select.has_list)();
    let role = role_of(has_list);
    let list_id = (!has_list).then(|| select.list_id());
    let read_only = (!has_list && select.read_only).then_some(TRUE);
    let is_open = select.is_open();
    let transition = select.transition;
    let starting = transition.starting_style();
    let is_starting = starting.is_some();
    let transition_style = is_starting.then_some(NONE);
    let popup_id = select.popup_id.cloned();
    let id = list_id.unwrap_or(popup_id);
    use_drop(move || {
        let mut in_page = select.popup_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
    });
    let mounted = move |_event: MountedEvent| {
        transition.on_mounted();
        let mut in_page = select.popup_in_page;
        in_page.set(true);
    };
    let key_down = move |event: KeyboardEvent| popup_key_down(context, &event);
    let focus_in = move |_event: FocusEvent| {
        select.spend_tab_stop();
        context.typeahead.focus_in();
    };
    let focus_out = move |_event: FocusEvent| {
        select.note_focus_leaving();
        context.typeahead.focus_out();
    };
    let pointer_move = move |_event: PointerEvent| context.navigation.popup_pointer_move();
    let scroll = move |event: ScrollEvent| {
        let has_list = *select.has_list.peek();
        if has_list {
            return;
        }
        show_arrows_of(select, &event);
    };
    follow_arrows(select, is_open);
    let has_arrows = (select.arrow_count)() > 0;
    rsx! {
        if has_arrows {
            style {
                "data-precedence": DISABLE_SCROLLBAR_PRECEDENCE,
                "data-href": DISABLE_SCROLLBAR_CLASS,
                {DISABLE_SCROLLBAR_STYLE}
            }
        }
        FocusGuard {}
        div {
            id,
            role,
            "aria-readonly": read_only,
            tabindex: -1,
            "data-base-ui-focusable": PRESENT,
            transition: transition_style,
            class,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-starting-style": starting,
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: mounted,
            onkeydown: key_down,
            onfocusin: focus_in,
            onfocusout: focus_out,
            onpointermove: pointer_move,
            onscroll: scroll,
            ..attributes,
            {children}
        }
        FocusGuard {}
    }
}

fn role_of(has_list: bool) -> &'static str {
    if has_list {
        return PRESENTATION;
    }
    LISTBOX
}

/// A key on the popup: the navigation and the typeahead take it.
fn popup_key_down(context: SelectContext, event: &KeyboardEvent) {
    context.navigation.popup_key_down(event, false);
    context.typeahead.key_down(event);
}

/// The arrows follow the list as it opens: Base UI checks them in the
/// frame after the popup is placed.
fn follow_arrows(select: Select, is_open: bool) {
    let is_ending = select.transition.ending_style().is_some();
    let checks = is_open && !is_ending;
    let popup_in_page = (select.popup_in_page)();
    let has_list = (select.has_list)();
    let watched = (checks, popup_in_page, has_list);
    // Effects run once the page has the render, and never on the server.
    let check = use_reactive((&watched,), move |((checks, in_page, _),)| {
        let ready = checks && in_page;
        if !ready {
            return;
        }
        spawn(async move {
            let scroll = read_scroll(select, None).await;
            let Some(scroll) = scroll else {
                return;
            };
            set_arrows(select, scroll_arrows(scroll.scroll()));
        });
    });
    use_effect(check);
}

/// Shows the arrows the scrolled element can scroll toward, Base UI's
/// `handleScrollArrowVisibility`.
fn show_arrows_of(select: Select, event: &ScrollEvent) {
    let scroll = ListScroll {
        scroll_top: event.scroll_top(),
        scroll_height: f64::from(event.scroll_height()),
        client_height: f64::from(event.client_height()),
    };
    set_arrows(select, scroll_arrows(scroll));
}

fn set_arrows(select: Select, arrows: ScrollArrows) {
    let current = select.arrows.try_peek().map(|held| *held);
    let is_same = current == Ok(arrows);
    if is_same {
        return;
    }
    let mut held = select.arrows;
    let _ = held.try_write().map(|mut current| *current = arrows);
}

/// Reads the scroll of the list, with the items and the arrow `arrow_id`
/// when one steps.
async fn read_scroll(select: Select, arrow_id: Option<String>) -> Option<PageScroll> {
    let scroller_id = select.scroller_id();
    let prefix = arrow_id.as_ref().map(|_| format!("{}-", select.number));
    let mut script = document::eval(READ_SCROLL);
    let _ = script.send((scroller_id, prefix, arrow_id));
    let read = script.recv::<Option<PageScroll>>().await;
    read.ok().flatten()
}

/// The list of the items, as Base UI's `Select.List`: it scrolls inside
/// the popup, without a scroll bar while the popup draws scroll arrows.
/// Other attributes reach its `<div>`.
#[component]
pub fn SelectList(
    /// The list's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let select = use_select().select;
    use_hook(move || {
        let mut has_list = select.has_list;
        has_list.set(true);
    });
    use_drop(move || {
        let mut has_list = select.has_list;
        let _ = has_list.try_write().map(|mut held| *held = false);
    });
    let id = select.list_id();
    let read_only = select.read_only.then_some(TRUE);
    let has_arrows = (select.arrow_count)() > 0;
    let method = (select.open_method)();
    let is_touch = method == Some(InteractionType::Touch);
    let hides_scrollbar = has_arrows && !is_touch;
    let classes = list_classes(class, hides_scrollbar);
    let scroll = move |event: ScrollEvent| show_arrows_of(select, &event);
    rsx! {
        div {
            id,
            role: LISTBOX,
            "aria-readonly": read_only,
            class: classes,
            onscroll: scroll,
            ..attributes,
            {children}
        }
    }
}

fn list_classes(caller: Option<String>, hides_scrollbar: bool) -> Option<String> {
    if !hides_scrollbar {
        return caller;
    }
    let Some(caller) = caller else {
        return Some(DISABLE_SCROLLBAR_CLASS.to_string());
    };
    Some(format!("{caller} {DISABLE_SCROLLBAR_CLASS}"))
}

/// Scrolls the list up while the pointer rests on it, as Base UI's
/// `Select.ScrollUpArrow`; it shows once the list leaves its top.
#[component]
pub fn SelectScrollUpArrow(
    /// The arrow's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the arrow stays in the page while it cannot scroll.
    #[props(default)]
    keep_mounted: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    draw_arrow(true, class, keep_mounted, attributes, children)
}

/// Scrolls the list down while the pointer rests on it, as Base UI's
/// `Select.ScrollDownArrow`; it shows until the list reaches its bottom.
#[component]
pub fn SelectScrollDownArrow(
    /// The arrow's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the arrow stays in the page while it cannot scroll.
    #[props(default)]
    keep_mounted: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    draw_arrow(false, class, keep_mounted, attributes, children)
}

/// What an arrow keeps while the pointer rests on it.
#[derive(Clone, Copy)]
struct ArrowSteps {
    /// Counts the runs of steps, so leaving the arrow stops the run.
    run: CopyValue<u64>,
    /// Whether a run is under way.
    running: CopyValue<bool>,
}

/// One scroll arrow, as Base UI's `SelectScrollArrow`: the pointer moving
/// over it scrolls the list an item at a time, every 40 ms.
fn draw_arrow(
    is_up: bool,
    class: Option<String>,
    keep_mounted: bool,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let select = use_select().select;
    let placement = try_use_context::<Placement>();
    let placement = placement.expect("a scroll arrow is drawn inside SelectPositioner");
    let anchored = placement.anchored;
    let id = use_id();
    use_hook(move || {
        let mut count = select.arrow_count;
        let current = *count.peek();
        count.set(current + 1);
    });
    use_drop(move || {
        let mut count = select.arrow_count;
        let _ = count
            .try_write()
            .map(|mut held| *held = held.saturating_sub(1));
    });
    let steps = use_hook(|| ArrowSteps {
        run: CopyValue::new(0),
        running: CopyValue::new(false),
    });
    let arrows = (select.arrows)();
    let method = (select.open_method)();
    let is_touch = method == Some(InteractionType::Touch);
    let can_scroll = arrow_side(arrows, is_up);
    let visible = can_scroll && !is_touch;
    let transition = use_transition_status(visible);
    let is_mounted = transition.is_mounted();
    let shows = keep_mounted || is_mounted;
    if !shows {
        return rsx! {};
    }
    let arrow_id = id.clone();
    let mouse_move = move |_event: MouseEvent| {
        let is_running = steps.running.cloned();
        if is_running {
            return;
        }
        select.highlight(None);
        start_steps(select, is_up, arrow_id.clone(), steps);
    };
    let mouse_leave = move |_event: MouseEvent| stop_steps(steps);
    rsx! {
        div {
            id,
            "aria-hidden": TRUE,
            position: ABSOLUTE,
            class,
            "data-direction": direction_of(is_up),
            "data-visible": presence(visible),
            "data-side": anchored.side().as_str(),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: move |_| transition.on_mounted(),
            onmousemove: mouse_move,
            onmouseleave: mouse_leave,
            ..attributes,
            {children}
        }
    }
}

fn arrow_side(arrows: ScrollArrows, is_up: bool) -> bool {
    if is_up {
        return arrows.up;
    }
    arrows.down
}

fn direction_of(is_up: bool) -> &'static str {
    if is_up {
        return UP;
    }
    DOWN
}

fn stop_steps(steps: ArrowSteps) {
    let mut run = steps.run;
    let current = run.cloned();
    run.set(current + 1);
    let mut running = steps.running;
    running.set(false);
}

/// Scrolls the list a step every 40 ms, Base UI's `scrollNextItem`, until
/// it reaches its edge or the pointer leaves the arrow.
fn start_steps(select: Select, is_up: bool, arrow_id: String, steps: ArrowSteps) {
    let mut run = steps.run;
    let this_run = run.cloned() + 1;
    run.set(this_run);
    let mut running = steps.running;
    running.set(true);
    spawn(async move {
        loop {
            wait_ms(SCROLL_ARROW_STEP_MS.into()).await;
            let current = steps.run.try_peek().map(|count| *count);
            let is_current = current == Ok(this_run);
            if !is_current {
                return;
            }
            let goes_on = step(select, is_up, arrow_id.clone()).await;
            if !goes_on {
                let mut running = steps.running;
                let _ = running.try_write().map(|mut held| *held = false);
                return;
            }
        }
    });
}

/// One step: the list scrolls to the next item past the arrow. Tells
/// whether the list can go on.
async fn step(select: Select, is_up: bool, arrow_id: String) -> bool {
    let Some(page) = read_scroll(select, Some(arrow_id)).await else {
        return false;
    };
    select.highlight(None);
    let scroll = page.scroll();
    set_arrows(select, scroll_arrows(scroll));
    let max = scroll.max_scroll_top();
    let top = scroll.normalized_top();
    let reached_top = is_up && top == 0.0;
    let reached_bottom = !is_up && top == max;
    let at_edge = reached_top || reached_bottom;
    let scroller_id = select.scroller_id();
    if at_edge {
        let differs = top != scroll.scroll_top;
        if differs {
            set_scroll(scroller_id, top);
        }
        return false;
    }
    let boxes = page.boxes();
    let has_items = !boxes.is_empty();
    if has_items {
        let target = arrow_step_target(&boxes, is_up, scroll, page.arrow_height);
        set_scroll(scroller_id, target);
    }
    true
}

fn set_scroll(id: String, top: f64) {
    let script = document::eval(SET_SCROLL);
    let _ = script.send((id, top));
}

use std::time::Duration;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::event::on;
use leptos::wasm_bindgen::JsCast;
pub use ndekoui_core::aria_calendar::CalendarRange;
use ndekoui_core::aria_calendar::{
    AriaCalendarOptions, CalendarCells, CalendarKey, CalendarValue, CalendarView, CellState,
    KeyModifiers, LABEL_NEXT, LABEL_PREVIOUS, RangeAnchor, RangeChoice, calendar_key,
    calendar_label, nearest_available_date, single_choice, weekday_headers,
};
pub use ndekoui_core::date::{CalendarDate, WeekdayIndex};
use web_sys::{Element, Event, EventTarget, Node};

use crate::aria_interactions::{
    Modality, PressOptions, PressPointer, focus_without_scrolling, interaction_modality,
    use_aria_id, use_focus_ring, use_hover, use_press,
};
use crate::date::use_today;
use crate::description::use_description;
use crate::listener::{BUBBLE, CAPTURE, Listener};
use crate::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};

const TRUE: &str = "true";

const VISUALLY_HIDDEN: &str = "border:0;clip:rect(0 0 0 0);clip-path:inset(50%);height:1px;margin:-1px;overflow:hidden;padding:0;position:absolute;width:1px;white-space:nowrap";

const SELECTION_TIMEOUT_MS: u64 = 4000;

const TOUCH_DRAG_DELAY_MS: u64 = 200;

const CALENDAR_CLASS: &str = "react-aria-Calendar";
const RANGE_CALENDAR_CLASS: &str = "react-aria-RangeCalendar";
const BUTTON_CLASS: &str = "react-aria-Button";
const HEADING_CLASS: &str = "react-aria-Heading";
const GRID_CLASS: &str = "react-aria-CalendarGrid";
const GRID_HEADER_CLASS: &str = "react-aria-CalendarGridHeader";
const HEADER_CELL_CLASS: &str = "react-aria-CalendarHeaderCell";
const GRID_BODY_CLASS: &str = "react-aria-CalendarGridBody";
const CELL_CLASS: &str = "react-aria-CalendarCell";

const BUTTON_SELECTOR: &str = "button, [role=\"button\"]";

fn flag(is_set: bool) -> Option<&'static str> {
    if is_set {
        return Some(TRUE);
    }
    None
}

fn class_or(class: MaybeProp<String>, own: &'static str) -> String {
    let given = class.get();
    given.unwrap_or_else(|| own.to_string())
}

#[derive(Clone, Copy)]
struct Chosen<T: Copy + Send + Sync + 'static> {
    given: Option<Signal<Option<T>>>,
    own: RwSignal<Option<T>>,
    on_change: Option<Callback<T>>,
}

impl<T: Copy + PartialEq + Send + Sync + 'static> Chosen<T> {
    fn get(&self) -> Option<T> {
        if let Some(given) = self.given {
            return given.get();
        }
        self.own.get()
    }

    fn get_untracked(&self) -> Option<T> {
        untrack(|| self.get())
    }

    fn set(&self, next: T) {
        let current = self.get_untracked();
        let is_same = current == Some(next);
        if is_same {
            return;
        }
        let is_own = self.given.is_none();
        if is_own {
            self.own.set(Some(next));
        }
        if let Some(on_change) = self.on_change {
            on_change.run(next);
        }
    }
}

#[derive(Clone, Copy)]
enum Choice {
    Single(Chosen<CalendarDate>),
    Range(Chosen<CalendarRange>),
}

#[derive(Clone, Copy)]
struct Limits {
    min_value: MaybeProp<CalendarDate>,
    max_value: MaybeProp<CalendarDate>,
    is_disabled: Signal<bool>,
    is_read_only: Signal<bool>,
    is_invalid: Signal<bool>,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
}

fn is_unavailable_by(check: Option<Callback<CalendarDate, bool>>, date: CalendarDate) -> bool {
    let Some(check) = check else {
        return false;
    };
    check.run(date)
}

#[derive(Clone, Copy)]
struct CalendarState {
    is_range: bool,
    choice: Choice,
    limits: Limits,
    options: Memo<AriaCalendarOptions>,
    bounded: Memo<AriaCalendarOptions>,
    view: RwSignal<CalendarView>,
    is_focused: RwSignal<bool>,
    anchor: RwSignal<RangeAnchor>,
    value: Memo<CalendarValue>,
    is_dragging: RwSignal<bool>,
    title: Memo<String>,
    root_label: Memo<String>,
    next_focused: RwSignal<bool>,
    previous_focused: RwSignal<bool>,
    root: NodeRef<html::Div>,
    held_blur: StoredValue<Option<Element>, LocalStorage>,
}

impl CalendarState {
    fn is_unavailable(&self, date: CalendarDate) -> bool {
        is_unavailable_by(self.limits.is_date_unavailable, date)
    }

    fn with_cells<R>(&self, read: impl FnOnce(&CalendarCells<'_>) -> R) -> R {
        let check = |date| self.is_unavailable(date);
        let cells = CalendarCells {
            options: self.bounded.get(),
            view: self.view.get(),
            is_focused: self.is_focused.get(),
            value: self.value.get(),
            is_unavailable: &check,
        };
        read(&cells)
    }

    fn is_read_only(&self) -> bool {
        self.options.with_untracked(|options| options.is_read_only)
    }

    fn anchor_date(&self) -> Option<CalendarDate> {
        self.anchor.with_untracked(|anchor| anchor.date)
    }

    fn set_view(&self, next: CalendarView) {
        let current = self.view.get_untracked();
        let is_same = current == next;
        if is_same {
            return;
        }
        self.view.set(next);
    }

    fn set_focused_date(&self, date: CalendarDate) {
        let options = self.bounded.get_untracked();
        let current = self.view.get_untracked();
        let next = current.focus_cell(date, &options);
        self.set_view(next);
    }

    fn set_focused(&self, is_focused: bool) {
        let current = self.is_focused.get_untracked();
        let is_same = current == is_focused;
        if is_same {
            return;
        }
        self.is_focused.set(is_focused);
    }

    fn set_anchor(&self, date: Option<CalendarDate>) {
        let next = RangeAnchor { date };
        let current = self.anchor.get_untracked();
        let is_same = current == next;
        if is_same {
            return;
        }
        self.anchor.set(next);
    }

    fn select_date(&self, date: CalendarDate) {
        let view = self.view.get_untracked();
        let check = |day| self.is_unavailable(day);
        match self.choice {
            Choice::Single(chosen) => {
                let options = self.options.get_untracked();
                let picked = single_choice(date, view, &options, &check);
                if let Some(picked) = picked {
                    chosen.set(picked);
                }
            }
            Choice::Range(chosen) => {
                let options = self.bounded.get_untracked();
                let anchor = self.anchor.get_untracked();
                let picked = anchor.choose(date, view, &options, &check);
                self.apply_range_choice(chosen, picked);
            }
        }
    }

    fn apply_range_choice(&self, chosen: Chosen<CalendarRange>, picked: Option<RangeChoice>) {
        match picked {
            Some(RangeChoice::Anchored(day)) => self.set_anchor(Some(day)),
            Some(RangeChoice::Chosen(range)) => {
                chosen.set(range);
                self.set_anchor(None);
            }
            None => {}
        }
    }

    fn select_focused_date(&self) {
        let focused = self.view.with_untracked(|view| view.focused_date);
        let is_unavailable = self.is_unavailable(focused);
        if is_unavailable {
            return;
        }
        self.select_date(focused);
    }

    fn commit_selection(&self) {
        let focused = self.view.with_untracked(|view| view.focused_date);
        self.select_date(focused);
    }

    fn focus_nearest_available_date(&self, anchor: CalendarDate) {
        let options = self.options.get_untracked();
        let check = |day| self.is_unavailable(day);
        let new_anchor = RangeAnchor { date: Some(anchor) };
        let bounded = new_anchor.bounded(&options, &check);
        let nearest = nearest_available_date(anchor, &bounded);
        let Some(nearest) = nearest else {
            return;
        };
        self.set_focused_date(nearest);
        self.set_focused(true);
    }

    fn focus_next_page(&self) {
        let options = self.bounded.get_untracked();
        let current = self.view.get_untracked();
        let next = current.next_page(&options);
        self.set_view(next);
    }

    fn focus_previous_page(&self) {
        let options = self.bounded.get_untracked();
        let current = self.view.get_untracked();
        let next = current.previous_page(&options);
        self.set_view(next);
    }

    fn is_slot_disabled(&self, slot: CalendarSlot) -> bool {
        let is_disabled = self.options.with(|options| options.is_disabled);
        if is_disabled {
            return true;
        }
        let view = self.view.get();
        let options = self.bounded.get();
        match slot {
            CalendarSlot::Previous => view.is_previous_page_invalid(&options),
            CalendarSlot::Next => view.is_next_page_invalid(&options),
        }
    }

    fn slot_focus(&self, slot: CalendarSlot) -> RwSignal<bool> {
        match slot {
            CalendarSlot::Previous => self.previous_focused,
            CalendarSlot::Next => self.next_focused,
        }
    }

    fn turn(&self, slot: CalendarSlot) {
        match slot {
            CalendarSlot::Previous => self.focus_previous_page(),
            CalendarSlot::Next => self.focus_next_page(),
        }
    }

    fn press_key(&self, event: &ev::KeyboardEvent) {
        let modifiers = KeyModifiers {
            shift: event.shift_key(),
            alt: event.alt_key(),
            ctrl: event.ctrl_key(),
            meta: event.meta_key(),
        };
        let key = event.key();
        let action = calendar_key(&key, modifiers, event.repeat(), false);
        let Some(action) = action else {
            return;
        };
        match action {
            CalendarKey::Move(step) => {
                let options = self.bounded.get_untracked();
                let current = self.view.get_untracked();
                let next = current.step(step, &options);
                self.set_view(next);
            }
            CalendarKey::Select => self.select_focused_date(),
            CalendarKey::Cancel => {
                if self.is_range {
                    self.set_anchor(None);
                }
                return;
            }
        }
        event.prevent_default();
        event.stop_propagation();
    }

    fn grid_focus_in(&self) {
        self.settle_blur();
        self.set_focused(true);
    }

    fn grid_focus_out(&self, event: &ev::FocusEvent) {
        let target = event.target();
        let element = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(element) = element else {
            return;
        };
        self.held_blur.set_value(Some(element));
        let state = *self;
        queue_microtask(move || state.settle_blur());
    }

    fn settle_blur(&self) {
        let held = self.held_blur.try_update_value(Option::take).flatten();
        let Some(element) = held else {
            return;
        };
        let is_on_page = element.is_connected();
        if is_on_page {
            self.set_focused(false);
        }
    }

    fn root_focus_out(&self, event: &ev::FocusEvent) {
        if !self.is_range {
            return;
        }
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        let related = event.related_target();
        let related = related.and_then(|related| related.dyn_into::<Node>().ok());
        let stays_inside = related.is_some_and(|related| root.contains(Some(&related)));
        if stays_inside {
            return;
        }
        let target = event.target();
        let element = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(element) = element else {
            return;
        };
        let state = *self;
        queue_microtask(move || {
            let is_on_page = element.is_connected();
            let is_picking = state.anchor_date().is_some();
            let commits = is_on_page && is_picking;
            if commits {
                state.commit_selection();
            }
        });
    }

    fn end_dragging(&self, event: &Event, is_virtual_click: StoredValue<bool>) {
        let was_virtual = is_virtual_click.get_value();
        if was_virtual {
            is_virtual_click.set_value(false);
            return;
        }
        let is_dragging = self.is_dragging.get_untracked();
        if is_dragging {
            self.is_dragging.set(false);
        }
        let is_picking = self.anchor_date().is_some();
        if !is_picking {
            return;
        }
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        let root: Element = root.into();
        let has_focus = holds_focus(&root);
        if !has_focus {
            return;
        }
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(target) = target else {
            return;
        };
        let target_node: &Node = &target;
        let is_inside = root.contains(Some(target_node));
        let button = target.closest(BUTTON_SELECTOR).ok().flatten();
        let is_on_button = button.is_some();
        let stays = is_inside && is_on_button;
        if !stays {
            self.commit_selection();
        }
    }

    fn is_value_invalid(&self) -> bool {
        self.with_cells(|cells| cells.is_value_invalid())
    }
}

fn holds_focus(element: &Element) -> bool {
    let active = document().active_element();
    let Some(active) = active else {
        return false;
    };
    let active: &Node = &active;
    element.contains(Some(active))
}

#[derive(Clone)]
struct Setup {
    is_range: bool,
    choice: Choice,
    limits: Limits,
    label: MaybeProp<String>,
    class: MaybeProp<String>,
    today: Option<CalendarDate>,
    children: ChildrenFn,
}

fn calendar_when_known(setup: Setup) -> impl IntoView {
    let page_today = use_today();
    let given_today = setup.today;
    let known_today = Memo::new(move |_| {
        let page_day = page_today.get();
        given_today.or(page_day)
    });
    let is_known = Memo::new(move |_| known_today.with(Option::is_some));
    move || {
        let ready = is_known.get();
        if !ready {
            return None;
        }
        let today = known_today.get_untracked()?;
        Some(calendar_root(setup.clone(), today))
    }
}

fn opening_day(choice: Choice) -> Option<CalendarDate> {
    match choice {
        Choice::Single(chosen) => chosen.get_untracked(),
        Choice::Range(chosen) => chosen.get_untracked().map(|range| range.start),
    }
}

fn calendar_root(setup: Setup, today: CalendarDate) -> impl IntoView {
    let limits = setup.limits;
    let options = Memo::new(move |_| {
        let mut options = AriaCalendarOptions::new(today);
        options.min = limits.min_value.get();
        options.max = limits.max_value.get();
        options.is_disabled = limits.is_disabled.get();
        options.is_read_only = limits.is_read_only.get();
        options.is_invalid = limits.is_invalid.get();
        options.first_day_of_week = limits.first_day_of_week;
        options
    });
    let anchor = RwSignal::new(RangeAnchor::default());
    let bounded = Memo::new(move |_| {
        let options = options.get();
        let anchor = anchor.get();
        let check = |date| is_unavailable_by(limits.is_date_unavailable, date);
        anchor.bounded(&options, &check)
    });
    let choice = setup.choice;
    let opening_options = options.get_untracked();
    let opening = CalendarView::opening(None, opening_day(choice), &opening_options);
    let view = RwSignal::new(opening);
    let value = Memo::new(move |_| match choice {
        Choice::Single(chosen) => CalendarValue::Single(chosen.get()),
        Choice::Range(chosen) => CalendarValue::Range {
            value: chosen.get(),
            anchor: anchor.get(),
        },
    });
    let title = Memo::new(move |_| view.with(|view| view.title()));
    let label = setup.label;
    let root_label = Memo::new(move |_| {
        let label = label.get();
        title.with(|title| calendar_label(label.as_deref(), title))
    });
    let state = CalendarState {
        is_range: setup.is_range,
        choice,
        limits,
        options,
        bounded,
        view,
        is_focused: RwSignal::new(false),
        anchor,
        value,
        is_dragging: RwSignal::new(false),
        title,
        root_label,
        next_focused: RwSignal::new(false),
        previous_focused: RwSignal::new(false),
        root: NodeRef::new(),
        held_blur: StoredValue::new_local(None),
    };
    keep_focus_in_bounds(state);
    announce_changes(state);
    refocus_after_disabled_buttons(state);
    if state.is_range {
        listen_for_drag_end(state);
        hold_touches_while_dragging(state);
    }
    provide_context(state);
    let own_class = match setup.is_range {
        true => RANGE_CALENDAR_CLASS,
        false => CALENDAR_CLASS,
    };
    let class = setup.class;
    let children = setup.children;
    let id = use_aria_id();
    let is_disabled = move || options.with(|options| options.is_disabled);
    let is_next_disabled = move || state.is_slot_disabled(CalendarSlot::Next);

    view! {
        <div
            node_ref=state.root
            class=move || class_or(class, own_class)
            data-rac=""
            id=id
            role="application"
            aria-label=move || root_label.get()
            data-disabled=move || flag(is_disabled())
            data-invalid=move || flag(state.is_value_invalid())
            on:focusout=move |event| state.root_focus_out(&event)
        >
            <div style=VISUALLY_HIDDEN>
                <h2>{move || root_label.get()}</h2>
            </div>
            {children()}
            <div style=VISUALLY_HIDDEN>
                <button
                    aria-label=LABEL_NEXT
                    disabled=is_next_disabled
                    tabindex="-1"
                    on:click=move |_| state.focus_next_page()
                ></button>
            </div>
        </div>
    }
}

fn keep_focus_in_bounds(state: CalendarState) {
    Effect::new(move |_| {
        let options = state.bounded.get();
        let current = state.view.get_untracked();
        let settled = current.settled(&options);
        state.set_view(settled);
    });
}

fn announce_changes(state: CalendarState) {
    Effect::new(move |previous: Option<String>| {
        let current = state.title.get();
        let Some(previous) = previous else {
            return current;
        };
        let changed = previous != current;
        let is_focused = state.is_focused.get_untracked();
        let announces = changed && !is_focused;
        if announces {
            announce(&current, Politeness::Assertive, DEFAULT_TIMEOUT_MS);
        }
        current
    });
    let description =
        Memo::new(move |_| state.with_cells(|cells| cells.selected_date_description()));
    Effect::new(move |previous: Option<String>| {
        let current = description.get();
        let Some(previous) = previous else {
            return current;
        };
        let changed = previous != current;
        let has_text = !current.is_empty();
        let announces = changed && has_text;
        if announces {
            announce(&current, Politeness::Polite, SELECTION_TIMEOUT_MS);
        }
        current
    });
}

fn refocus_after_disabled_buttons(state: CalendarState) {
    for slot in [CalendarSlot::Previous, CalendarSlot::Next] {
        let focused = state.slot_focus(slot);
        Effect::new(move |_| {
            let is_disabled = state.is_slot_disabled(slot);
            let is_focused = focused.get();
            let hands_over = is_disabled && is_focused;
            if !hands_over {
                return;
            }
            focused.set(false);
            state.set_focused(true);
        });
    }
}

fn listen_for_drag_end(state: CalendarState) {
    let is_virtual_click = StoredValue::new(false);
    let listeners = StoredValue::new_local(None);
    Effect::new(move |_| {
        let window: EventTarget = window().into();
        let down = Listener::new(&window, "pointerdown", BUBBLE, move |event| {
            let Some(event) = event.dyn_ref::<web_sys::PointerEvent>() else {
                return;
            };
            let has_no_width = event.width() == 0;
            let has_no_height = event.height() == 0;
            let is_virtual = has_no_width && has_no_height;
            is_virtual_click.set_value(is_virtual);
        });
        let up = Listener::new(&window, "pointerup", BUBBLE, move |event| {
            state.end_dragging(&event, is_virtual_click);
        });
        listeners.set_value(Some((down, up)));
    });
    on_cleanup(move || {
        let listeners = listeners.try_update_value(Option::take).flatten();
        let Some(listeners) = listeners else {
            return;
        };
        queue_microtask(move || drop(listeners));
    });
}

fn hold_touches_while_dragging(state: CalendarState) {
    let listener = StoredValue::new_local(None::<Listener>);
    Effect::new(move |_| {
        let Some(root) = state.root.get() else {
            return;
        };
        let root: EventTarget = root.into();
        let touch = Listener::new(&root, "touchmove", CAPTURE, move |event| {
            let is_dragging = state.is_dragging.get_untracked();
            if is_dragging {
                event.prevent_default();
            }
        });
        listener.set_value(Some(touch));
    });
    on_cleanup(move || {
        let touch = listener.try_update_value(Option::take).flatten();
        let Some(touch) = touch else {
            return;
        };
        queue_microtask(move || drop(touch));
    });
}

#[component]
pub fn Calendar(
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] value: Option<Signal<Option<CalendarDate>>>,
    #[prop(optional)] default_value: Option<CalendarDate>,
    #[prop(into, optional)] on_change: Option<Callback<CalendarDate>>,
    #[prop(into, optional)] min_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] max_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] is_disabled: Signal<bool>,
    #[prop(into, optional)] is_read_only: Signal<bool>,
    #[prop(into, optional)] is_invalid: Signal<bool>,
    #[prop(optional)] first_day_of_week: Option<WeekdayIndex>,
    #[prop(into, optional)] is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] today: Option<CalendarDate>,
    children: ChildrenFn,
) -> impl IntoView {
    let limits = Limits {
        min_value,
        max_value,
        is_disabled,
        is_read_only,
        is_invalid,
        first_day_of_week,
        is_date_unavailable,
    };
    let chosen = Chosen {
        given: value,
        own: RwSignal::new(default_value),
        on_change,
    };
    let setup = Setup {
        is_range: false,
        choice: Choice::Single(chosen),
        limits,
        label: aria_label,
        class,
        today,
        children,
    };
    calendar_when_known(setup)
}

#[component]
pub fn RangeCalendar(
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] value: Option<Signal<Option<CalendarRange>>>,
    #[prop(optional)] default_value: Option<CalendarRange>,
    #[prop(into, optional)] on_change: Option<Callback<CalendarRange>>,
    #[prop(into, optional)] min_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] max_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] is_disabled: Signal<bool>,
    #[prop(into, optional)] is_read_only: Signal<bool>,
    #[prop(into, optional)] is_invalid: Signal<bool>,
    #[prop(optional)] first_day_of_week: Option<WeekdayIndex>,
    #[prop(into, optional)] is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] today: Option<CalendarDate>,
    children: ChildrenFn,
) -> impl IntoView {
    let limits = Limits {
        min_value,
        max_value,
        is_disabled,
        is_read_only,
        is_invalid,
        first_day_of_week,
        is_date_unavailable,
    };
    let chosen = Chosen {
        given: value,
        own: RwSignal::new(default_value),
        on_change,
    };
    let setup = Setup {
        is_range: true,
        choice: Choice::Range(chosen),
        limits,
        label: aria_label,
        class,
        today,
        children,
    };
    calendar_when_known(setup)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarSlot {
    Previous,
    Next,
}

impl CalendarSlot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Previous => "previous",
            Self::Next => "next",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Previous => LABEL_PREVIOUS,
            Self::Next => LABEL_NEXT,
        }
    }
}

fn button_tab_index(is_disabled: bool) -> Option<&'static str> {
    if is_disabled {
        return None;
    }
    Some("0")
}

#[component]
pub fn CalendarButton(
    which: CalendarSlot,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let state = expect_context::<CalendarState>();
    let id = use_aria_id();
    let is_disabled = Signal::derive(move || state.is_slot_disabled(which));
    let ring = use_focus_ring();
    let hover = use_hover(is_disabled);
    let on_press = Callback::new(move |_| state.turn(which));
    let press = use_press(PressOptions {
        is_disabled,
        on_press: Some(on_press),
        ..PressOptions::default()
    });
    let focused = state.slot_focus(which);
    let focus = move |_: ev::FocusEvent| {
        ring.focus();
        focused.set(true);
    };
    let blur = move |_: ev::FocusEvent| {
        ring.blur();
        focused.set(false);
    };
    let enter = move |event: ev::PointerEvent| {
        press.pointer_enter(&event);
        hover.pointer_enter(&event);
    };
    let leave = move |event: ev::PointerEvent| {
        press.pointer_leave(&event);
        hover.pointer_leave(&event);
    };

    view! {
        <button
            class=move || class_or(class, BUTTON_CLASS)
            data-rac=""
            type="button"
            id=id
            slot=which.as_str()
            aria-label=which.label()
            tabindex=move || button_tab_index(is_disabled.get())
            disabled=move || is_disabled.get()
            data-react-aria-pressable="true"
            data-disabled=move || flag(is_disabled.get())
            data-pressed=move || flag(press.is_pressed())
            data-hovered=move || flag(hover.is_hovered())
            data-focused=move || flag(ring.is_focused())
            data-focus-visible=move || flag(ring.is_focus_visible())
            on:pointerdown=move |event| press.pointer_down(&event)
            on:pointerup=move |event| press.pointer_up(&event)
            on:pointerenter=enter
            on:pointerleave=leave
            on:mousedown=move |event| press.mouse_down(&event)
            on:click=move |event| press.click(&event)
            on:keydown=move |event| press.key_down(&event)
            on:dragstart=move |_| press.drag_start()
            on:focus=focus
            on:blur=blur
        >
            {children()}
        </button>
    }
}

#[component]
pub fn CalendarHeading(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let state = expect_context::<CalendarState>();
    view! {
        <h2 class=move || class_or(class, HEADING_CLASS) aria-hidden="true">
            {move || state.title.get()}
        </h2>
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarCellDay {
    pub date: CalendarDate,
    pub is_today: bool,
}

#[derive(Clone, Copy)]
struct GridContext {
    state: CalendarState,
    start: Memo<CalendarDate>,
    weeks: Memo<Vec<[CalendarDate; 7]>>,
    cell_class: Option<Callback<CalendarCellDay, String>>,
}

#[component]
pub fn CalendarGrid(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] header_class: MaybeProp<String>,
    #[prop(into, optional)] header_cell_class: MaybeProp<String>,
    #[prop(into, optional)] body_class: MaybeProp<String>,
    #[prop(into, optional)] cell_class: Option<Callback<CalendarCellDay, String>>,
) -> impl IntoView {
    let state = expect_context::<CalendarState>();
    let start = Memo::new(move |_| state.view.with(|view| view.start));
    let weeks = Memo::new(move |_| {
        let start = start.get();
        let month = CalendarView {
            focused_date: start,
            start,
        };
        state.options.with(|options| month.weeks(options))
    });
    let grid = GridContext {
        state,
        start,
        weeks,
        cell_class,
    };
    let id = use_aria_id();
    let week_count = Memo::new(move |_| weeks.with(Vec::len));
    let is_read_only = move || state.options.with(|options| options.is_read_only);
    let is_disabled = move || state.options.with(|options| options.is_disabled);
    let headers = move || {
        let names = state.options.with(weekday_headers);
        names
            .into_iter()
            .map(|name| {
                view! { <th class=move || class_or(header_cell_class, HEADER_CELL_CLASS)>{name}</th> }
            })
            .collect_view()
    };

    view! {
        <table
            id=id
            role="grid"
            aria-label=move || state.root_label.get()
            aria-readonly=move || flag(is_read_only())
            aria-disabled=move || flag(is_disabled())
            aria-multiselectable=flag(state.is_range)
            {..custom_attribute("cellpadding", "0")}
            class=move || class_or(class, GRID_CLASS)
            on:focusin=move |_| state.grid_focus_in()
            on:focusout=move |event| state.grid_focus_out(&event)
            on:keydown=move |event| state.press_key(&event)
        >
            <thead aria-hidden="true" class=move || class_or(header_class, GRID_HEADER_CLASS)>
                <tr>{headers}</tr>
            </thead>
            <tbody class=move || class_or(body_class, GRID_BODY_CLASS)>
                <For
                    each=move || 0..week_count.get()
                    key=|week| *week
                    children=move |week| {
                        view! { <tr>{(0..7).map(|day| cell_view(grid, week, day)).collect_view()}</tr> }
                    }
                />
            </tbody>
        </table>
    }
}

fn release_pointer_capture(event: &ev::PointerEvent) {
    let target = event.target();
    let target = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(target) = target else {
        return;
    };
    let pointer_id = event.pointer_id();
    let is_captured = target.has_pointer_capture(pointer_id);
    if is_captured {
        let _ = target.release_pointer_capture(pointer_id);
    }
}

fn boundary_anchor(
    highlighted: Option<CalendarRange>,
    date: CalendarDate,
    is_invalid: bool,
) -> Option<CalendarDate> {
    if is_invalid {
        return None;
    }
    let range = highlighted?;
    if date == range.start {
        return Some(range.end);
    }
    if date == range.end {
        return Some(range.start);
    }
    None
}

#[derive(Clone, Copy)]
struct CellPress {
    is_anchor_pressed: StoredValue<bool>,
    is_boundary_pressed: StoredValue<bool>,
    touch_timer: StoredValue<Option<TimeoutHandle>, LocalStorage>,
}

impl CellPress {
    fn new() -> Self {
        Self {
            is_anchor_pressed: StoredValue::new(false),
            is_boundary_pressed: StoredValue::new(false),
            touch_timer: StoredValue::new_local(None),
        }
    }

    fn clear_timer(&self) {
        let timer = self.touch_timer.try_update_value(Option::take).flatten();
        if let Some(timer) = timer {
            timer.clear();
        }
    }
}

fn focus_day(state: CalendarState, date: CalendarDate) {
    state.set_focused_date(date);
    state.set_focused(true);
}

fn press_start(
    state: CalendarState,
    cell: Memo<CellState>,
    flags: CellPress,
    pointer: PressPointer,
) {
    let (date, is_invalid) = cell.with_untracked(|cell| (cell.date, cell.is_invalid));
    let is_read_only = state.is_read_only();
    if is_read_only {
        focus_day(state, date);
        return;
    }
    let is_picking = state.anchor_date().is_some();
    let is_mouse_or_touch = matches!(pointer, PressPointer::Mouse | PressPointer::Touch);
    let can_drag = state.is_range && !is_picking && is_mouse_or_touch;
    if !can_drag {
        return;
    }
    let highlighted = untrack(|| state.with_cells(|cells| cells.highlighted()));
    let boundary = boundary_anchor(highlighted, date, is_invalid);
    if let Some(other_end) = boundary {
        focus_day(state, date);
        state.set_anchor(Some(other_end));
        state.is_dragging.set(true);
        flags.is_boundary_pressed.set_value(true);
        return;
    }
    let start_dragging = move || {
        state.is_dragging.set(true);
        flags.touch_timer.set_value(None);
        focus_day(state, date);
        state.select_date(date);
        flags.is_anchor_pressed.set_value(true);
    };
    let is_touch = pointer == PressPointer::Touch;
    if !is_touch {
        start_dragging();
        return;
    }
    let delay = Duration::from_millis(TOUCH_DRAG_DELAY_MS);
    let timer = set_timeout_with_handle(start_dragging, delay).ok();
    flags.touch_timer.set_value(timer);
}

fn press_up(state: CalendarState, cell: Memo<CellState>, flags: CellPress, pointer: PressPointer) {
    let is_read_only = state.is_read_only();
    let is_single = !state.is_range;
    if is_read_only || is_single {
        return;
    }
    let date = cell.with_untracked(|cell| cell.date);
    let anchor = state.anchor_date();
    let is_timer_pending = flags.touch_timer.with_value(Option::is_some);
    if is_timer_pending {
        focus_day(state, date);
        state.select_date(date);
    }
    let is_boundary_pressed = flags.is_boundary_pressed.get_value();
    if is_boundary_pressed {
        state.set_anchor(Some(date));
        return;
    }
    let is_anchor_pressed = flags.is_anchor_pressed.get_value();
    let ends_range = anchor.is_some() && !is_anchor_pressed;
    if ends_range {
        focus_day(state, date);
        state.select_date(date);
        return;
    }
    let is_keyboard_start = pointer == PressPointer::Keyboard && anchor.is_none();
    if is_keyboard_start {
        state.select_date(date);
        state.focus_nearest_available_date(date);
        return;
    }
    let is_virtual = pointer == PressPointer::Virtual;
    if is_virtual {
        focus_day(state, date);
        state.select_date(date);
    }
}

fn press_day(state: CalendarState, cell: Memo<CellState>) {
    let is_read_only = state.is_read_only();
    let is_choosing = !state.is_range && !is_read_only;
    if !is_choosing {
        return;
    }
    let date = cell.with_untracked(|cell| cell.date);
    state.select_date(date);
    focus_day(state, date);
}

fn highlight(state: CalendarState, cell: Memo<CellState>, event: &ev::PointerEvent) {
    let is_touch = event.pointer_type() == "touch";
    let is_dragging = state.is_dragging.get_untracked();
    let follows = !is_touch || is_dragging;
    let is_selectable = cell.with_untracked(CellState::is_selectable);
    let reaches = state.is_range && follows && is_selectable;
    if !reaches {
        return;
    }
    let is_picking = state.anchor_date().is_some();
    if !is_picking {
        return;
    }
    let date = cell.with_untracked(|cell| cell.date);
    state.set_focused_date(date);
}

fn scroll_into_viewport(target: &Element) {
    let is_connected = target.is_connected();
    if !is_connected {
        return;
    }
    let document = document();
    let root = document.scrolling_element();
    let root = root.or_else(|| document.document_element());
    let Some(root) = root else {
        return;
    };
    let root_overflow = computed_value(&root, "overflow");
    let is_locked = root_overflow == "hidden";
    if is_locked {
        return;
    }
    let before = target.get_bounding_client_rect();
    scroll_into_view(target, "nearest", None);
    let after = target.get_bounding_client_rect();
    let moved_left = (before.left() - after.left()).abs() > 1.0;
    let moved_top = (before.top() - after.top()).abs() > 1.0;
    let moved = moved_left || moved_top;
    if !moved {
        return;
    }
    let containing = scroll_parent(target);
    if let Some(containing) = containing {
        scroll_into_view(&containing, "center", Some("center"));
    }
    scroll_into_view(target, "nearest", None);
}

fn scroll_into_view(element: &Element, block: &str, inline: Option<&str>) {
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"block".into(), &block.into());
    if let Some(inline) = inline {
        let _ = js_sys::Reflect::set(&options, &"inline".into(), &inline.into());
    }
    let method = js_sys::Reflect::get(element, &"scrollIntoView".into());
    let Ok(method) = method else {
        return;
    };
    let Some(method) = method.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let _ = method.call1(element, &options);
}

fn computed_value(element: &Element, property: &str) -> String {
    let style = window().get_computed_style(element).ok().flatten();
    let Some(style) = style else {
        return String::new();
    };
    style.get_property_value(property).unwrap_or_default()
}

fn is_scrollable(element: &Element) -> bool {
    let overflow = computed_value(element, "overflow");
    let overflow_x = computed_value(element, "overflow-x");
    let overflow_y = computed_value(element, "overflow-y");
    let joined = format!("{overflow}{overflow_x}{overflow_y}");
    let scrolls_auto = joined.contains("auto");
    let scrolls_always = joined.contains("scroll");
    scrolls_auto || scrolls_always
}

fn scroll_parent(element: &Element) -> Option<Element> {
    let mut current = element.parent_element();
    while let Some(node) = current {
        let scrolls = is_scrollable(&node);
        if scrolls {
            return Some(node);
        }
        current = node.parent_element();
    }
    let document = document();
    let root = document.scrolling_element();
    root.or_else(|| document.document_element())
}

fn follow_focus(cell: Memo<CellState>, element: NodeRef<html::Div>) {
    let is_focused = Memo::new(move |_| cell.with(|cell| cell.is_focused));
    Effect::new(move |_| {
        let should_focus = is_focused.get();
        if !should_focus {
            return;
        }
        let Some(element) = element.get() else {
            return;
        };
        focus_without_scrolling(&element);
        let is_pointer = interaction_modality() == Some(Modality::Pointer);
        if is_pointer {
            return;
        }
        let element: Element = element.into();
        let active = document().active_element();
        let is_active = active.is_some_and(|active| active == element);
        if is_active {
            scroll_into_viewport(&element);
        }
    });
}

fn cell_view(grid: GridContext, week: usize, day: usize) -> impl IntoView {
    let state = grid.state;
    let date = Memo::new(move |_| {
        let found = grid
            .weeks
            .with(|weeks| weeks.get(week).map(|days| days[day]));
        found.unwrap_or_else(|| grid.start.get())
    });
    let cell = Memo::new(move |_| {
        let date = date.get();
        let month_start = grid.start.get();
        state.with_cells(|cells| cells.cell(date, month_start))
    });
    let is_press_disabled = Signal::derive(move || {
        let is_selectable = cell.with(CellState::is_selectable);
        let is_read_only = state.options.with(|options| options.is_read_only);
        !is_selectable || is_read_only
    });
    let cancels_on_exit = Signal::derive(move || {
        let is_picking = state.anchor.with(|anchor| anchor.date.is_some());
        state.is_range && is_picking
    });
    let flags = CellPress::new();
    let press = use_press(PressOptions {
        is_disabled: is_press_disabled,
        prevent_focus_on_press: true,
        cancels_on_exit,
        on_press_start: Some(Callback::new(move |pointer| {
            press_start(state, cell, flags, pointer);
        })),
        on_press_up: Some(Callback::new(move |pointer| {
            press_up(state, cell, flags, pointer);
        })),
        on_press_end: Some(Callback::new(move |_| {
            flags.is_boundary_pressed.set_value(false);
            flags.is_anchor_pressed.set_value(false);
            flags.clear_timer();
        })),
        on_press: Some(Callback::new(move |_| press_day(state, cell))),
    });
    let is_hover_disabled =
        Signal::derive(move || cell.with(|cell| cell.is_disabled || cell.is_unavailable));
    let hover = use_hover(is_hover_disabled);
    let ring = use_focus_ring();
    let prompt = Signal::derive(move || {
        let prompt = cell.with(|cell| cell.range_prompt);
        prompt.unwrap_or_default().to_string()
    });
    let described_by = use_description(prompt);
    let element = NodeRef::<html::Div>::new();
    follow_focus(cell, element);
    let class = move || {
        let date = date.get();
        let is_today = state.options.with(|options| options.today == date);
        let day = CalendarCellDay { date, is_today };
        let Some(cell_class) = grid.cell_class else {
            return CELL_CLASS.to_string();
        };
        cell_class.run(day)
    };
    let data = move |read: fn(&CellState) -> bool| move || flag(cell.with(read));
    let is_not_selectable = move || flag(!cell.with(CellState::is_selectable));
    let is_focus_visible = move || {
        let is_cell_focused = cell.with(|cell| cell.is_focused);
        let shows_ring = ring.is_focus_visible() && is_cell_focused;
        flag(shows_ring)
    };
    let focus = move |_: ev::FocusEvent| {
        let (date, is_disabled) = cell.with_untracked(|cell| (cell.date, cell.is_disabled));
        if !is_disabled {
            focus_day(state, date);
        }
        ring.focus();
    };
    let pointer_down = move |event: ev::PointerEvent| {
        press.pointer_down(&event);
        release_pointer_capture(&event);
    };
    let enter = move |event: ev::PointerEvent| {
        press.pointer_enter(&event);
        highlight(state, cell, &event);
        hover.pointer_enter(&event);
    };
    let leave = move |event: ev::PointerEvent| {
        press.pointer_leave(&event);
        hover.pointer_leave(&event);
    };

    let day_button = view! {
        <div
            node_ref=element
            class=class
            data-rac=""
            role="button"
            tabindex=move || cell.with(|cell| cell.tab_index.map(|index| index.to_string()))
            aria-disabled=is_not_selectable
            aria-label=move || cell.with(|cell| cell.label.clone())
            aria-invalid=data(|cell| cell.is_invalid)
            aria-describedby=move || described_by.get()
            data-react-aria-pressable="true"
            data-focused=data(|cell| cell.is_focused)
            data-hovered=move || flag(hover.is_hovered())
            data-pressed=move || flag(press.is_pressed())
            data-unavailable=data(|cell| cell.is_unavailable)
            data-disabled=data(|cell| cell.is_disabled)
            data-focus-visible=is_focus_visible
            data-outside-visible-range=data(|cell| cell.is_outside_visible_range)
            data-outside-month=data(|cell| cell.is_outside_month)
            data-selected=data(|cell| cell.is_selected)
            data-selection-start=data(|cell| cell.is_selection_start)
            data-selection-end=data(|cell| cell.is_selection_end)
            data-invalid=data(|cell| cell.is_invalid)
            data-today=data(|cell| cell.is_today)
        >
            {move || cell.with(CellState::text)}
        </div>
    };
    let day_button = day_button.add_any_attr((
        on(ev::pointerdown, pointer_down),
        on(ev::pointerup, move |event| press.pointer_up(&event)),
        on(ev::pointerenter, enter),
        on(ev::pointerleave, leave),
        on(ev::mousedown, move |event| press.mouse_down(&event)),
        on(ev::click, move |event| press.click(&event)),
        on(ev::keydown, move |event| press.key_down(&event)),
        on(ev::dragstart, move |_| press.drag_start()),
        on(ev::contextmenu, move |event: ev::MouseEvent| {
            event.prevent_default()
        }),
        on(ev::focus, focus),
        on(ev::blur, move |_| ring.blur()),
    ));
    view! {
        <td
            role="gridcell"
            aria-disabled=is_not_selectable
            aria-selected=data(|cell| cell.is_selected)
            aria-invalid=data(|cell| cell.is_invalid)
        >
            {day_button}
        </td>
    }
}

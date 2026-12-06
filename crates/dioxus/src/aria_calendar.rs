//! React Aria Components' `Calendar` and `RangeCalendar` for Dioxus: a
//! month grid whose days are buttons, with the buttons that turn the month
//! and its heading. The arrow keys, Page Up, Page Down, Home and End move
//! the focus from day to day, Enter and Space choose the focused day, and a
//! range calendar takes its range in two presses or one drag. The parts
//! write React Aria's attributes, and screen readers hear the month turn
//! and each new choice as React Aria announces them.
//!
//! The calendar draws nothing until it knows today's date, which the
//! browser gives once the page is mounted. A page script per calendar
//! follows the grid's focus and the end of a range drag, since Dioxus
//! desktop and mobile run Rust outside the webview.
//!
//! ```ignore
//! use dioxus::prelude::*;
//! use ndekoui_dioxus::aria_calendar::{
//!     Calendar, CalendarButton, CalendarGrid, CalendarHeading, CalendarSlot,
//! };
//!
//! let mut day = use_signal(|| None);
//! rsx! {
//!     Calendar { aria_label: "Due date", value: day, on_change: move |next| day.set(Some(next)),
//!         header {
//!             CalendarButton { which: CalendarSlot::Previous, "Back" }
//!             CalendarHeading {}
//!             CalendarButton { which: CalendarSlot::Next, "On" }
//!         }
//!         CalendarGrid {}
//!     }
//! }
//! ```
//!
//! Ported from `react-aria-components` 1.22.1 (`Calendar`, `RangeCalendar`,
//! `CalendarGrid`, `CalendarCell`, `Button`, `Heading`) and `react-aria`
//! 3.53.1 (`useCalendarBase`, `useRangeCalendar`, `useCalendarGrid`,
//! `useCalendarCell`), Apache License 2.0, Copyright 2019 Adobe.

use dioxus::document::Eval;
use dioxus::prelude::*;
pub use ndekoui_core::aria_calendar::CalendarRange;
use ndekoui_core::aria_calendar::{
    AriaCalendarOptions, CalendarCells, CalendarKey, CalendarValue, CalendarView, CellState,
    KeyModifiers, LABEL_NEXT, LABEL_PREVIOUS, RangeAnchor, RangeChoice, calendar_key,
    calendar_label, nearest_available_date, single_choice, weekday_headers,
};
pub use ndekoui_core::date::{CalendarDate, WeekdayIndex};
use serde::{Deserialize, Serialize};

use crate::aria_interactions::{
    Modality, PressOptions, PressPointer, focus_into_view, focus_without_scrolling,
    interaction_modality, shown_mark, use_aria_id, use_aria_mark, use_focus_ring, use_hover,
    use_press,
};
use crate::date::use_today;
use crate::description::use_description;
use crate::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};

/// The value of an attribute that is set.
const TRUE: &str = "true";

/// React Aria's visually hidden style, as React's server writes it.
const VISUALLY_HIDDEN: &str = "border:0;clip:rect(0 0 0 0);clip-path:inset(50%);height:1px;margin:-1px;overflow:hidden;padding:0;position:absolute;width:1px;white-space:nowrap";

/// How long a selection's announcement stays, in milliseconds.
const SELECTION_TIMEOUT_MS: u64 = 4000;

/// How long a finger rests on a day before a range drag starts, in
/// milliseconds.
const TOUCH_DRAG_DELAY_MS: u64 = 200;

/// React Aria Components' default class names.
const CALENDAR_CLASS: &str = "react-aria-Calendar";
const RANGE_CALENDAR_CLASS: &str = "react-aria-RangeCalendar";
const BUTTON_CLASS: &str = "react-aria-Button";
const HEADING_CLASS: &str = "react-aria-Heading";
const GRID_CLASS: &str = "react-aria-CalendarGrid";
const GRID_HEADER_CLASS: &str = "react-aria-CalendarGridHeader";
const HEADER_CELL_CLASS: &str = "react-aria-CalendarHeaderCell";
const GRID_BODY_CLASS: &str = "react-aria-CalendarGridBody";
const CELL_CLASS: &str = "react-aria-CalendarCell";

/// The page side of one calendar.
const SCRIPT: &str = include_str!("aria_calendar.js");

/// Waits `ms` milliseconds on the page's clock.
const SLEEP: &str = "const ms = await dioxus.recv(); await new Promise((done) => setTimeout(done, ms)); dioxus.send(true);";

/// `"true"` when `is_set`, else no attribute.
fn flag(is_set: bool) -> Option<&'static str> {
    if is_set {
        return Some(TRUE);
    }
    None
}

/// The caller's class, or React Aria Components' own.
fn class_or(class: Option<String>, own: &'static str) -> String {
    class.unwrap_or_else(|| own.to_string())
}

/// A value chosen by the caller, or held by the calendar itself.
#[derive(Clone, Copy)]
struct Chosen<T: 'static> {
    given: Option<ReadSignal<Option<T>>>,
    own: Signal<Option<T>>,
    on_change: Option<EventHandler<T>>,
}

impl<T: Copy + PartialEq + 'static> Chosen<T> {
    fn get(&self) -> Option<T> {
        if let Some(given) = self.given {
            return given();
        }
        (self.own)()
    }

    fn peek(&self) -> Option<T> {
        if let Some(given) = self.given {
            return *given.peek();
        }
        *self.own.peek()
    }

    fn set(&self, next: T) {
        let current = self.peek();
        let is_same = current == Some(next);
        if is_same {
            return;
        }
        let is_own = self.given.is_none();
        if is_own {
            let mut own = self.own;
            own.set(Some(next));
        }
        if let Some(on_change) = self.on_change {
            on_change.call(next);
        }
    }
}

/// What the calendar chooses: one day or a range.
#[derive(Clone, Copy)]
enum Choice {
    Single(Chosen<CalendarDate>),
    Range(Chosen<CalendarRange>),
}

/// What the page script reports.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageEvent {
    GridFocus,
    GridBlur,
    Commit,
    #[serde(rename_all = "camelCase")]
    DragEnd {
        has_focus: bool,
        stays: bool,
    },
}

/// What Rust tells the page script while it runs.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ScriptMessage {
    Dragging { dragging: bool },
    Stop,
}

/// What Rust tells the page script first.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScriptSetup {
    mark: String,
    is_range: bool,
}

/// The calendar's state, shared by its parts.
#[derive(Clone, Copy)]
struct CalendarState {
    is_range: bool,
    choice: Choice,
    is_date_unavailable: CopyValue<Option<Callback<CalendarDate, bool>>>,
    options: Memo<AriaCalendarOptions>,
    bounded: Memo<AriaCalendarOptions>,
    view: Signal<CalendarView>,
    is_focused: Signal<bool>,
    anchor: Signal<RangeAnchor>,
    value: Memo<CalendarValue>,
    is_dragging: Signal<bool>,
    title: Memo<String>,
    root_label: Memo<String>,
    next_focused: Signal<bool>,
    previous_focused: Signal<bool>,
    /// Whether the calendar is in the page: its parts write their marks
    /// for the page script from then on.
    is_mounted: Signal<bool>,
}

/// Whether `check` marks `date` unavailable.
fn is_unavailable_by(check: Option<Callback<CalendarDate, bool>>, date: CalendarDate) -> bool {
    let Some(check) = check else {
        return false;
    };
    check.call(date)
}

impl CalendarState {
    fn is_unavailable(&self, date: CalendarDate) -> bool {
        let check = *self.is_date_unavailable.peek();
        is_unavailable_by(check, date)
    }

    fn with_cells<R>(&self, read: impl FnOnce(&CalendarCells<'_>) -> R) -> R {
        let check = |date| self.is_unavailable(date);
        let cells = CalendarCells {
            options: (self.bounded)(),
            view: (self.view)(),
            is_focused: (self.is_focused)(),
            value: (self.value)(),
            is_unavailable: &check,
        };
        read(&cells)
    }

    fn is_read_only(&self) -> bool {
        self.options.peek().is_read_only
    }

    fn anchor_date(&self) -> Option<CalendarDate> {
        self.anchor.peek().date
    }

    fn set_view(&self, next: CalendarView) {
        let current = *self.view.peek();
        let is_same = current == next;
        if is_same {
            return;
        }
        let mut view = self.view;
        view.set(next);
    }

    fn set_focused_date(&self, date: CalendarDate) {
        let options = *self.bounded.peek();
        let current = *self.view.peek();
        let next = current.focus_cell(date, &options);
        self.set_view(next);
    }

    fn set_focused(&self, is_focused: bool) {
        let current = *self.is_focused.peek();
        let is_same = current == is_focused;
        if is_same {
            return;
        }
        let mut focused = self.is_focused;
        focused.set(is_focused);
    }

    fn set_anchor(&self, date: Option<CalendarDate>) {
        let next = RangeAnchor { date };
        let current = *self.anchor.peek();
        let is_same = current == next;
        if is_same {
            return;
        }
        let mut anchor = self.anchor;
        anchor.set(next);
    }

    fn set_dragging(&self, is_dragging: bool) {
        let current = *self.is_dragging.peek();
        let is_same = current == is_dragging;
        if is_same {
            return;
        }
        let mut dragging = self.is_dragging;
        dragging.set(is_dragging);
    }

    fn select_date(&self, date: CalendarDate) {
        let view = *self.view.peek();
        let check = |day| self.is_unavailable(day);
        match self.choice {
            Choice::Single(chosen) => {
                let options = *self.options.peek();
                let picked = single_choice(date, view, &options, &check);
                if let Some(picked) = picked {
                    chosen.set(picked);
                }
            }
            Choice::Range(chosen) => {
                let options = *self.bounded.peek();
                let anchor = *self.anchor.peek();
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
        let focused = self.view.peek().focused_date;
        let is_unavailable = self.is_unavailable(focused);
        if is_unavailable {
            return;
        }
        self.select_date(focused);
    }

    fn commit_selection(&self) {
        let focused = self.view.peek().focused_date;
        self.select_date(focused);
    }

    fn focus_nearest_available_date(&self, anchor: CalendarDate) {
        let options = *self.options.peek();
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
        let options = *self.bounded.peek();
        let current = *self.view.peek();
        let next = current.next_page(&options);
        self.set_view(next);
    }

    fn focus_previous_page(&self) {
        let options = *self.bounded.peek();
        let current = *self.view.peek();
        let next = current.previous_page(&options);
        self.set_view(next);
    }

    fn is_slot_disabled(&self, slot: CalendarSlot) -> bool {
        let is_disabled = self.options.read().is_disabled;
        if is_disabled {
            return true;
        }
        let view = (self.view)();
        let options = self.bounded.read();
        match slot {
            CalendarSlot::Previous => view.is_previous_page_invalid(&options),
            CalendarSlot::Next => view.is_next_page_invalid(&options),
        }
    }

    fn slot_focus(&self, slot: CalendarSlot) -> Signal<bool> {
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

    fn press_key(&self, event: &KeyboardEvent) {
        let held = event.modifiers();
        let modifiers = KeyModifiers {
            shift: held.shift(),
            alt: held.alt(),
            ctrl: held.ctrl(),
            meta: held.meta(),
        };
        let key = event.key().to_string();
        let is_repeat = event.is_auto_repeating();
        let action = calendar_key(&key, modifiers, is_repeat, false);
        let Some(action) = action else {
            return;
        };
        match action {
            CalendarKey::Move(step) => {
                let options = *self.bounded.peek();
                let current = *self.view.peek();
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

    /// A range being picked is committed when the focus leaves.
    fn commit_on_leave(&self) {
        let is_picking = self.anchor_date().is_some();
        if is_picking {
            self.commit_selection();
        }
    }

    fn end_dragging(&self, has_focus: bool, stays: bool) {
        self.set_dragging(false);
        let is_picking = self.anchor_date().is_some();
        if !is_picking {
            return;
        }
        if !has_focus {
            return;
        }
        if !stays {
            self.commit_selection();
        }
    }

    fn is_value_invalid(&self) -> bool {
        self.with_cells(|cells| cells.is_value_invalid())
    }

    fn handle(&self, event: PageEvent) {
        match event {
            PageEvent::GridFocus => self.set_focused(true),
            PageEvent::GridBlur => self.set_focused(false),
            PageEvent::Commit => self.commit_on_leave(),
            PageEvent::DragEnd { has_focus, stays } => self.end_dragging(has_focus, stays),
        }
    }
}

/// What the root reads from the calendar's props.
#[derive(Clone, PartialEq)]
struct Setup {
    is_range: bool,
    single: Option<ReadSignal<Option<CalendarDate>>>,
    default_single: Option<CalendarDate>,
    on_single_change: Option<EventHandler<CalendarDate>>,
    range: Option<ReadSignal<Option<CalendarRange>>>,
    default_range: Option<CalendarRange>,
    on_range_change: Option<EventHandler<CalendarRange>>,
    label: Option<String>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    is_disabled: bool,
    is_read_only: bool,
    is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    class: Option<String>,
    today: Option<CalendarDate>,
    children: Element,
}

impl Setup {
    fn options(&self, today: CalendarDate) -> AriaCalendarOptions {
        let mut options = AriaCalendarOptions::new(today);
        options.min = self.min_value;
        options.max = self.max_value;
        options.is_disabled = self.is_disabled;
        options.is_read_only = self.is_read_only;
        options.is_invalid = self.is_invalid;
        options.first_day_of_week = self.first_day_of_week;
        options
    }

    fn choice(&self) -> Choice {
        if self.is_range {
            return Choice::Range(Chosen {
                given: self.range,
                own: Signal::new(self.default_range),
                on_change: self.on_range_change,
            });
        }
        Choice::Single(Chosen {
            given: self.single,
            own: Signal::new(self.default_single),
            on_change: self.on_single_change,
        })
    }
}

/// The calendar once today's date is known: the caller's, else the page's.
fn calendar_when_known(setup: Setup) -> Element {
    let page_today = use_today();
    let page_day = page_today();
    let known_today = setup.today.or(page_day);
    let Some(today) = known_today else {
        return rsx! {};
    };
    rsx! {
        CalendarRoot { setup, today }
    }
}

fn opening_day(choice: Choice) -> Option<CalendarDate> {
    match choice {
        Choice::Single(chosen) => chosen.peek(),
        Choice::Range(chosen) => chosen.peek().map(|range| range.start),
    }
}

/// The value the cells read.
fn value_of(choice: Choice, anchor: Signal<RangeAnchor>) -> CalendarValue {
    match choice {
        Choice::Single(chosen) => CalendarValue::Single(chosen.get()),
        Choice::Range(chosen) => CalendarValue::Range {
            value: chosen.get(),
            anchor: anchor(),
        },
    }
}

#[component]
fn CalendarRoot(setup: Setup, today: CalendarDate) -> Element {
    let given_options = setup.options(today);
    let options = use_memo(use_reactive((&given_options,), |(given,)| given));
    let given_label = setup.label.clone();
    let label = use_memo(use_reactive((&given_label,), |(given,)| given));
    let is_date_unavailable = use_hook(|| CopyValue::new(None));
    let mut stored_check = is_date_unavailable;
    stored_check.set(setup.is_date_unavailable);
    let choice = use_hook(|| setup.choice());
    let anchor = use_signal(RangeAnchor::default);
    let bounded = use_memo(move || {
        let options = options();
        let anchor = anchor();
        let check = *is_date_unavailable.peek();
        let is_unavailable = |date| is_unavailable_by(check, date);
        anchor.bounded(&options, &is_unavailable)
    });
    let view = use_signal(|| {
        let opening_options = *options.peek();
        CalendarView::opening(None, opening_day(choice), &opening_options)
    });
    let value = use_memo(move || value_of(choice, anchor));
    let title = use_memo(move || view().title());
    let root_label = use_memo(move || {
        let label = label();
        let title = title();
        calendar_label(label.as_deref(), &title)
    });
    let mut is_mounted = use_signal(|| false);
    let state = CalendarState {
        is_range: setup.is_range,
        choice,
        is_date_unavailable,
        options,
        bounded,
        view,
        is_focused: use_signal(|| false),
        anchor,
        value,
        is_dragging: use_signal(|| false),
        title,
        root_label,
        next_focused: use_signal(|| false),
        previous_focused: use_signal(|| false),
        is_mounted,
    };
    use_context_provider(|| state);
    keep_focus_in_bounds(state);
    announce_changes(state);
    refocus_after_disabled_buttons(state);
    let mark = use_aria_mark();
    follow_page(state, mark.value());
    // The effects of one render run in a row: this one comes after the page
    // script's, which then waits for the render that writes the mark.
    use_effect(move || is_mounted.set(true));
    let own_class = match setup.is_range {
        true => RANGE_CALENDAR_CLASS,
        false => CALENDAR_CLASS,
    };
    let id = use_aria_id();
    let is_disabled = options.read().is_disabled;
    let is_next_disabled = state.is_slot_disabled(CalendarSlot::Next);
    let is_invalid = state.is_value_invalid();
    let label_text = root_label();
    let heading_text = label_text.clone();
    let is_root_mounted = is_mounted();
    let root_mark = shown_mark(&mark, is_root_mounted);
    rsx! {
        div {
            class: class_or(setup.class.clone(), own_class),
            "data-rac": "",
            id,
            role: "application",
            aria_label: label_text,
            "data-disabled": flag(is_disabled),
            "data-invalid": flag(is_invalid),
            "data-ndekoui-aria": root_mark,
            div { style: VISUALLY_HIDDEN,
                h2 { {heading_text} }
            }
            {setup.children}
            div { style: VISUALLY_HIDDEN,
                button {
                    aria_label: LABEL_NEXT,
                    disabled: is_next_disabled,
                    tabindex: "-1",
                    onclick: move |_| state.focus_next_page(),
                }
            }
        }
    }
}

/// Starts the root's page script once mounted, follows its reports and
/// tells it when a range drag holds the page's touches. The script looks
/// for the root's mark, which the root writes once mounted.
fn follow_page(state: CalendarState, mark: String) {
    let page = use_hook(|| CopyValue::new(None::<Eval>));
    use_effect(move || {
        let is_mounted = (state.is_mounted)();
        if !is_mounted {
            return;
        }
        let mut stored = page;
        let started = document::eval(SCRIPT);
        let _ = started.send(ScriptSetup {
            mark: mark.clone(),
            is_range: state.is_range,
        });
        stored.set(Some(started));
        spawn(listen(started, state));
    });
    use_effect(move || {
        let is_dragging = (state.is_dragging)();
        let started = *page.peek();
        let Some(started) = started else {
            return;
        };
        let _ = started.send(ScriptMessage::Dragging {
            dragging: is_dragging,
        });
    });
    use_drop(move || {
        let started = *page.peek();
        if let Some(started) = started {
            let _ = started.send(ScriptMessage::Stop);
        }
    });
}

async fn listen(mut page: Eval, state: CalendarState) {
    loop {
        let received = page.recv::<PageEvent>().await;
        let Ok(event) = received else {
            return;
        };
        state.handle(event);
    }
}

/// The focused day stays inside the bounds a range's anchor leaves.
fn keep_focus_in_bounds(state: CalendarState) {
    use_effect(move || {
        let options = (state.bounded)();
        let current = *state.view.peek();
        let settled = current.settled(&options);
        state.set_view(settled);
    });
}

/// Screen readers hear the month turn while the grid has no focus, and
/// each new selection.
fn announce_changes(state: CalendarState) {
    let last_title = use_hook(|| CopyValue::new(None::<String>));
    use_effect(move || {
        let current = (state.title)();
        let mut stored = last_title;
        let previous = stored.replace(Some(current.clone()));
        let Some(previous) = previous else {
            return;
        };
        let changed = previous != current;
        let is_focused = *state.is_focused.peek();
        let announces = changed && !is_focused;
        if announces {
            announce(&current, Politeness::Assertive, DEFAULT_TIMEOUT_MS);
        }
    });
    let description = use_memo(move || state.with_cells(|cells| cells.selected_date_description()));
    let last_description = use_hook(|| CopyValue::new(None::<String>));
    use_effect(move || {
        let current = description();
        let mut stored = last_description;
        let previous = stored.replace(Some(current.clone()));
        let Some(previous) = previous else {
            return;
        };
        let changed = previous != current;
        let has_text = !current.is_empty();
        let announces = changed && has_text;
        if announces {
            announce(&current, Politeness::Polite, SELECTION_TIMEOUT_MS);
        }
    });
}

/// A month button that becomes disabled while focused hands the focus to
/// the grid.
fn refocus_after_disabled_buttons(state: CalendarState) {
    for slot in [CalendarSlot::Previous, CalendarSlot::Next] {
        let mut focused = state.slot_focus(slot);
        use_effect(move || {
            let is_disabled = state.is_slot_disabled(slot);
            let is_focused = focused();
            let hands_over = is_disabled && is_focused;
            if !hands_over {
                return;
            }
            focused.set(false);
            state.set_focused(true);
        });
    }
}

/// A calendar to choose one day: React Aria Components' `Calendar`.
#[component]
pub fn Calendar(
    /// `aria-label`; the month's title follows it.
    aria_label: Option<String>,
    /// The chosen day, held by the caller.
    value: Option<ReadSignal<Option<CalendarDate>>>,
    /// The chosen day at first, held by the calendar.
    default_value: Option<CalendarDate>,
    /// Called with each day chosen.
    on_change: Option<EventHandler<CalendarDate>>,
    /// The first day that can be chosen.
    min_value: Option<CalendarDate>,
    /// The last day that can be chosen.
    max_value: Option<CalendarDate>,
    /// The calendar takes no input.
    #[props(default)]
    is_disabled: bool,
    /// The calendar shows its value and moves its focus, but chooses nothing.
    #[props(default)]
    is_read_only: bool,
    /// The value shows as invalid.
    #[props(default)]
    is_invalid: bool,
    /// The weekday the weeks start on, else Sunday.
    first_day_of_week: Option<WeekdayIndex>,
    /// Days that cannot be chosen.
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    /// The root's class, else `react-aria-Calendar`.
    class: Option<String>,
    /// Today, the page's when left out. Given, the server's render draws
    /// the month, as React Aria's does.
    today: Option<CalendarDate>,
    /// The parts: buttons, heading and grid.
    children: Element,
) -> Element {
    calendar_when_known(Setup {
        is_range: false,
        single: value,
        default_single: default_value,
        on_single_change: on_change,
        range: None,
        default_range: None,
        on_range_change: None,
        label: aria_label,
        min_value,
        max_value,
        is_disabled,
        is_read_only,
        is_invalid,
        first_day_of_week,
        is_date_unavailable,
        class,
        today,
        children,
    })
}

/// A calendar to choose a range of days: React Aria Components'
/// `RangeCalendar`.
#[component]
pub fn RangeCalendar(
    /// `aria-label`; the month's title follows it.
    aria_label: Option<String>,
    /// The chosen range, held by the caller.
    value: Option<ReadSignal<Option<CalendarRange>>>,
    /// The chosen range at first, held by the calendar.
    default_value: Option<CalendarRange>,
    /// Called with each range chosen.
    on_change: Option<EventHandler<CalendarRange>>,
    /// The first day that can be chosen.
    min_value: Option<CalendarDate>,
    /// The last day that can be chosen.
    max_value: Option<CalendarDate>,
    /// The calendar takes no input.
    #[props(default)]
    is_disabled: bool,
    /// The calendar shows its value and moves its focus, but chooses nothing.
    #[props(default)]
    is_read_only: bool,
    /// The value shows as invalid.
    #[props(default)]
    is_invalid: bool,
    /// The weekday the weeks start on, else Sunday.
    first_day_of_week: Option<WeekdayIndex>,
    /// Days that cannot be chosen.
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    /// The root's class, else `react-aria-RangeCalendar`.
    class: Option<String>,
    /// Today, the page's when left out. Given, the server's render draws
    /// the month, as React Aria's does.
    today: Option<CalendarDate>,
    /// The parts: buttons, heading and grid.
    children: Element,
) -> Element {
    calendar_when_known(Setup {
        is_range: true,
        single: None,
        default_single: None,
        on_single_change: None,
        range: value,
        default_range: default_value,
        on_range_change: on_change,
        label: aria_label,
        min_value,
        max_value,
        is_disabled,
        is_read_only,
        is_invalid,
        first_day_of_week,
        is_date_unavailable,
        class,
        today,
        children,
    })
}

/// The month button a [`CalendarButton`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarSlot {
    /// Turns to the previous month.
    Previous,
    /// Turns to the next month.
    Next,
}

impl CalendarSlot {
    /// The button's `slot`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Previous => "previous",
            Self::Next => "next",
        }
    }

    /// The button's `aria-label`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Previous => LABEL_PREVIOUS,
            Self::Next => LABEL_NEXT,
        }
    }
}

/// A month button's `tabindex`: none while disabled.
fn button_tab_index(is_disabled: bool) -> Option<&'static str> {
    if is_disabled {
        return None;
    }
    Some("0")
}

/// A button that turns the month: React Aria Components' `Button` in a
/// calendar's `previous` or `next` slot.
#[component]
pub fn CalendarButton(
    /// Which month it turns to.
    which: CalendarSlot,
    /// The button's class, else `react-aria-Button`.
    class: Option<String>,
    /// The button's content.
    children: Element,
) -> Element {
    let state = use_context::<CalendarState>();
    let id = use_aria_id();
    let mark = use_aria_mark();
    let is_disabled = state.is_slot_disabled(which);
    let ring = use_focus_ring();
    let hover = use_hover(&mark, is_disabled);
    let on_press = use_callback(move |_: PressPointer| state.turn(which));
    let press = use_press(
        &mark,
        PressOptions {
            is_disabled,
            on_press: Some(on_press),
            ..PressOptions::default()
        },
    );
    let mut focused = state.slot_focus(which);
    let is_button_mounted = (state.is_mounted)();
    let button_mark = shown_mark(&mark, is_button_mounted);
    rsx! {
        button {
            class: class_or(class, BUTTON_CLASS),
            "data-rac": "",
            r#type: "button",
            id,
            "slot": which.as_str(),
            aria_label: which.label(),
            tabindex: button_tab_index(is_disabled),
            disabled: is_disabled,
            "data-react-aria-pressable": TRUE,
            "data-disabled": flag(is_disabled),
            "data-pressed": flag(press.is_pressed()),
            "data-hovered": flag(hover.is_hovered()),
            "data-focused": flag(ring.is_focused()),
            "data-focus-visible": flag(ring.is_focus_visible()),
            "data-ndekoui-aria": button_mark,
            onfocus: move |_| {
                ring.focus();
                focused.set(true);
            },
            onblur: move |_| {
                ring.blur();
                focused.set(false);
            },
            {children}
        }
    }
}

/// The month's title, hidden from screen readers, which hear the root's
/// label: React Aria Components' `Heading` in a calendar.
#[component]
pub fn CalendarHeading(
    /// The heading's class, else `react-aria-Heading`.
    class: Option<String>,
) -> Element {
    let state = use_context::<CalendarState>();
    let title = (state.title)();
    rsx! {
        h2 { class: class_or(class, HEADING_CLASS), aria_hidden: TRUE, {title} }
    }
}

/// A day as a cell's class sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarCellDay {
    /// The cell's day.
    pub date: CalendarDate,
    /// The day is today.
    pub is_today: bool,
}

/// What the cells of a grid share.
#[derive(Clone, Copy)]
struct GridContext {
    state: CalendarState,
    start: Memo<CalendarDate>,
    weeks: Memo<Vec<[CalendarDate; 7]>>,
    cell_class: CopyValue<Option<Callback<CalendarCellDay, String>>>,
}

/// The month's grid of days: React Aria Components' `CalendarGrid`, with
/// its header, body and cells.
#[component]
pub fn CalendarGrid(
    /// The grid's class, else `react-aria-CalendarGrid`.
    class: Option<String>,
    /// The header's class, else `react-aria-CalendarGridHeader`.
    header_class: Option<String>,
    /// Each weekday's class, else `react-aria-CalendarHeaderCell`.
    header_cell_class: Option<String>,
    /// The body's class, else `react-aria-CalendarGridBody`.
    body_class: Option<String>,
    /// Each day's class, else `react-aria-CalendarCell`.
    cell_class: Option<Callback<CalendarCellDay, String>>,
) -> Element {
    let state = use_context::<CalendarState>();
    let start = use_memo(move || state.view.read().start);
    let weeks = use_memo(move || {
        let start = start();
        let month = CalendarView {
            focused_date: start,
            start,
        };
        month.weeks(&state.options.read())
    });
    let stored_class = use_hook(|| CopyValue::new(None));
    let mut class_holder = stored_class;
    class_holder.set(cell_class);
    use_context_provider(|| GridContext {
        state,
        start,
        weeks,
        cell_class: stored_class,
    });
    let id = use_aria_id();
    let options = *state.options.read();
    let headers = weekday_headers(&options);
    let week_count = weeks.read().len();
    let header_cell = class_or(header_cell_class, HEADER_CELL_CLASS);
    rsx! {
        table {
            id,
            role: "grid",
            aria_label: (state.root_label)(),
            aria_readonly: flag(options.is_read_only),
            aria_disabled: flag(options.is_disabled),
            aria_multiselectable: flag(state.is_range),
            "cellpadding": "0",
            class: class_or(class, GRID_CLASS),
            onkeydown: move |event| state.press_key(&event),
            thead {
                aria_hidden: TRUE,
                class: class_or(header_class, GRID_HEADER_CLASS),
                tr {
                    for name in headers {
                        th { class: header_cell.clone(), {name} }
                    }
                }
            }
            tbody { class: class_or(body_class, GRID_BODY_CLASS),
                for week in 0..week_count {
                    tr { key: "{week}",
                        for day in 0..7 {
                            CalendarCell { key: "{day}", week, day }
                        }
                    }
                }
            }
        }
    }
}

/// When a range's end is pressed, the other end, which becomes the
/// anchor of a drag.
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

/// What one cell's press remembers between its callbacks.
#[derive(Clone, Copy)]
struct CellPress {
    is_anchor_pressed: CopyValue<bool>,
    is_boundary_pressed: CopyValue<bool>,
    /// The touch drag waiting to start, by its number.
    touch_timer: CopyValue<Option<u64>>,
    timer_count: CopyValue<u64>,
}

impl CellPress {
    fn new() -> Self {
        Self {
            is_anchor_pressed: CopyValue::new(false),
            is_boundary_pressed: CopyValue::new(false),
            touch_timer: CopyValue::new(None),
            timer_count: CopyValue::new(0),
        }
    }

    fn clear_timer(&self) {
        let mut timer = self.touch_timer;
        timer.set(None);
    }

    fn set_anchor_pressed(&self, is_pressed: bool) {
        let mut flag = self.is_anchor_pressed;
        flag.set(is_pressed);
    }

    fn set_boundary_pressed(&self, is_pressed: bool) {
        let mut flag = self.is_boundary_pressed;
        flag.set(is_pressed);
    }

    /// Runs `start` after the touch delay, unless the timer is cleared.
    fn start_after_delay(&self, start: impl FnOnce() + 'static) {
        let number = *self.timer_count.peek() + 1;
        let mut count = self.timer_count;
        count.set(number);
        let mut timer = self.touch_timer;
        timer.set(Some(number));
        let flags = *self;
        spawn(async move {
            let mut sleep = document::eval(SLEEP);
            let _ = sleep.send(TOUCH_DRAG_DELAY_MS);
            let _ = sleep.recv::<bool>().await;
            let pending = *flags.touch_timer.peek();
            let is_current = pending == Some(number);
            if is_current {
                start();
            }
        });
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
    let date = cell.peek().date;
    let is_invalid = cell.peek().is_invalid;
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
    let highlighted = state.with_cells(|cells| cells.highlighted());
    let boundary = boundary_anchor(highlighted, date, is_invalid);
    if let Some(other_end) = boundary {
        focus_day(state, date);
        state.set_anchor(Some(other_end));
        state.set_dragging(true);
        flags.set_boundary_pressed(true);
        return;
    }
    let start_dragging = move || {
        state.set_dragging(true);
        flags.clear_timer();
        focus_day(state, date);
        state.select_date(date);
        flags.set_anchor_pressed(true);
    };
    let is_touch = pointer == PressPointer::Touch;
    if !is_touch {
        start_dragging();
        return;
    }
    flags.start_after_delay(start_dragging);
}

fn press_up(state: CalendarState, cell: Memo<CellState>, flags: CellPress, pointer: PressPointer) {
    let is_read_only = state.is_read_only();
    let is_single = !state.is_range;
    if is_read_only || is_single {
        return;
    }
    let date = cell.peek().date;
    let anchor = state.anchor_date();
    let is_timer_pending = flags.touch_timer.peek().is_some();
    if is_timer_pending {
        focus_day(state, date);
        state.select_date(date);
    }
    let is_boundary_pressed = *flags.is_boundary_pressed.peek();
    if is_boundary_pressed {
        state.set_anchor(Some(date));
        return;
    }
    let is_anchor_pressed = *flags.is_anchor_pressed.peek();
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
    let date = cell.peek().date;
    state.select_date(date);
    focus_day(state, date);
}

/// A pointer over a day moves a range being picked to it; a finger only
/// while it drags.
fn highlight(state: CalendarState, cell: Memo<CellState>, pointer_type: &str) {
    let is_touch = pointer_type == "touch";
    let is_dragging = *state.is_dragging.peek();
    let follows = !is_touch || is_dragging;
    let is_selectable = cell.peek().is_selectable();
    let reaches = state.is_range && follows && is_selectable;
    if !reaches {
        return;
    }
    let is_picking = state.anchor_date().is_some();
    if !is_picking {
        return;
    }
    let date = cell.peek().date;
    state.set_focused_date(date);
}

/// The focused day takes the page's focus, and comes into view unless the
/// page was last used with a pointer.
fn follow_focus(cell: Memo<CellState>, mark: String) {
    let is_focused = use_memo(move || cell.read().is_focused);
    use_effect(move || {
        let should_focus = is_focused();
        if !should_focus {
            return;
        }
        let is_pointer = interaction_modality() == Some(Modality::Pointer);
        if is_pointer {
            focus_without_scrolling(&mark);
            return;
        }
        focus_into_view(&mark);
    });
}

/// The class a day's cell takes.
fn cell_class_of(grid: GridContext, date: CalendarDate) -> String {
    let is_today = grid.state.options.read().today == date;
    let day = CalendarCellDay { date, is_today };
    let cell_class = *grid.cell_class.peek();
    let Some(cell_class) = cell_class else {
        return CELL_CLASS.to_string();
    };
    cell_class.call(day)
}

/// One day: React Aria Components' `CalendarCell`.
#[component]
fn CalendarCell(week: usize, day: usize) -> Element {
    let grid = use_context::<GridContext>();
    let state = grid.state;
    let date = use_memo(move || {
        let found = grid.weeks.read().get(week).map(|days| days[day]);
        found.unwrap_or_else(|| (grid.start)())
    });
    let cell = use_memo(move || {
        let date = date();
        let month_start = (grid.start)();
        state.with_cells(|cells| cells.cell(date, month_start))
    });
    let current = cell();
    let is_read_only = state.options.read().is_read_only;
    let is_selectable = current.is_selectable();
    let is_press_disabled = !is_selectable || is_read_only;
    let is_picking = state.anchor.read().date.is_some();
    let cancels_on_exit = state.is_range && is_picking;
    let flags = use_hook(CellPress::new);
    let on_press_start =
        use_callback(move |pointer: PressPointer| press_start(state, cell, flags, pointer));
    let on_press_up =
        use_callback(move |pointer: PressPointer| press_up(state, cell, flags, pointer));
    let on_press_end = use_callback(move |_: PressPointer| {
        flags.set_boundary_pressed(false);
        flags.set_anchor_pressed(false);
        flags.clear_timer();
    });
    let on_press = use_callback(move |_: PressPointer| press_day(state, cell));
    let mark = use_aria_mark();
    let press = use_press(
        &mark,
        PressOptions {
            is_disabled: is_press_disabled,
            prevent_focus_on_press: true,
            cancels_on_exit,
            on_press_start: Some(on_press_start),
            on_press_up: Some(on_press_up),
            on_press_end: Some(on_press_end),
            on_press: Some(on_press),
        },
    );
    let is_hover_disabled = current.is_disabled || current.is_unavailable;
    let hover = use_hover(&mark, is_hover_disabled);
    let ring = use_focus_ring();
    let prompt = current.range_prompt.unwrap_or_default().to_string();
    let described_by = use_description(prompt);
    follow_focus(cell, mark.value());
    let class = cell_class_of(grid, current.date);
    let is_not_selectable = flag(!is_selectable);
    let shows_ring = ring.is_focus_visible() && current.is_focused;
    let tab_index = current.tab_index.map(|index| index.to_string());
    let text = current.text();
    let focused_date = current.date;
    let is_cell_disabled = current.is_disabled;
    let is_cell_mounted = (state.is_mounted)();
    let cell_mark = shown_mark(&mark, is_cell_mounted);
    rsx! {
        td {
            role: "gridcell",
            aria_disabled: is_not_selectable,
            aria_selected: flag(current.is_selected),
            aria_invalid: flag(current.is_invalid),
            div {
                class,
                "data-rac": "",
                role: "button",
                tabindex: tab_index,
                aria_disabled: is_not_selectable,
                aria_label: current.label.clone(),
                aria_invalid: flag(current.is_invalid),
                aria_describedby: described_by,
                "data-react-aria-pressable": TRUE,
                "data-focused": flag(current.is_focused),
                "data-hovered": flag(hover.is_hovered()),
                "data-pressed": flag(press.is_pressed()),
                "data-unavailable": flag(current.is_unavailable),
                "data-disabled": flag(current.is_disabled),
                "data-focus-visible": flag(shows_ring),
                "data-outside-visible-range": flag(current.is_outside_visible_range),
                "data-outside-month": flag(current.is_outside_month),
                "data-selected": flag(current.is_selected),
                "data-selection-start": flag(current.is_selection_start),
                "data-selection-end": flag(current.is_selection_end),
                "data-invalid": flag(current.is_invalid),
                "data-today": flag(current.is_today),
                "data-ndekoui-aria": cell_mark,
                onpointerenter: move |event| highlight(state, cell, &event.data().pointer_type()),
                oncontextmenu: move |event| event.prevent_default(),
                onfocus: move |_| {
                    if !is_cell_disabled {
                        focus_day(state, focused_date);
                    }
                    ring.focus();
                },
                onblur: move |_| ring.blur(),
                {text}
            }
        }
    }
}

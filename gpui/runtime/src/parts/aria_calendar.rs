//! A calendar of one month, for a day or for a range of days.

use std::rc::Rc;

use gpui::{
    ClickEvent, FocusHandle, KeyDownEvent, Modifiers, MouseButton, MouseUpEvent, Role, canvas,
};
pub use ndekoui_core::aria_calendar::*;
pub use ndekoui_core::date::{CalendarDate, WeekdayIndex};

use crate::component;
use crate::component::Key;
use crate::date::use_today;
use crate::keyboard::web_key;
use crate::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use crate::look::Boxed;
use crate::prelude::*;

const SELECTION_TIMEOUT_MS: u64 = 4000;

pub(crate) fn modifiers_of(modifiers: Modifiers) -> KeyModifiers {
    KeyModifiers {
        shift: modifiers.shift,
        alt: modifiers.alt,
        ctrl: modifiers.control,
        meta: modifiers.platform,
    }
}

/// The focus of an element, and whether it came or went since the last draw.
pub(crate) struct FocusWatch {
    pub handle: FocusHandle,
    pub has_focus: bool,
    had_focus: bool,
}

impl FocusWatch {
    /// An element that is given a handle reads its place in the tab order from the handle alone.
    pub fn in_order(&self, is_tab_stop: bool) -> FocusHandle {
        let handle = self.handle.clone();
        handle.tab_index(0).tab_stop(is_tab_stop)
    }

    pub fn is_gained(&self) -> bool {
        self.has_focus && !self.had_focus
    }

    pub fn is_lost(&self) -> bool {
        self.had_focus && !self.has_focus
    }
}

#[track_caller]
pub(crate) fn use_focus_watch(window: &mut Window, cx: &mut App) -> FocusWatch {
    let new_handle = cx.focus_handle();
    let handle = use_hook(window, cx, || new_handle);
    let kept = use_hook(window, cx, || CopyValue::new(false));
    let has_focus = handle.is_focused(window);
    let had_focus = kept.get();
    kept.set(has_focus);
    FocusWatch {
        handle,
        has_focus,
        had_focus,
    }
}

/// The pointer over an element: `hovered` and `pressed`, by name, for its look.
#[derive(Clone, Copy)]
pub(crate) struct Contact {
    is_hovered: Signal<bool>,
    is_pressed: Signal<bool>,
}

#[track_caller]
pub(crate) fn use_contact(window: &mut Window, cx: &mut App) -> Contact {
    Contact {
        is_hovered: use_signal(window, cx, || false),
        is_pressed: use_signal(window, cx, || false),
    }
}

impl Contact {
    pub fn follow(
        self,
        element: Boxed,
        is_disabled: bool,
        on_hover: impl Fn(bool) + 'static,
    ) -> Boxed {
        let is_hovered = self.is_hovered.get() && !is_disabled;
        let is_pressed = self.is_pressed.get() && !is_disabled;
        element
            .on_hover(move |is_over, _, _| {
                self.is_hovered.set(*is_over);
                if !is_over {
                    self.is_pressed.set(false);
                }
                on_hover(*is_over);
            })
            .on_mouse_down(MouseButton::Left, move |_, _, _| self.is_pressed.set(true))
            .on_mouse_up(MouseButton::Left, move |_, _, _| self.is_pressed.set(false))
            .data("hovered", is_hovered)
            .data("pressed", is_pressed)
    }
}

/// A value held by the caller, or by the calendar when the caller gives none.
#[derive(Clone)]
struct Chosen<T: 'static> {
    given: Option<ReadSignal<Option<T>>>,
    own: Signal<Option<T>>,
    on_change: Option<EventHandler<T>>,
}

impl<T: Copy + PartialEq + 'static> Chosen<T> {
    fn get(&self) -> Option<T> {
        self.given.unwrap_or(self.own).get()
    }

    fn set(&self, next: T) {
        let is_same = self.get() == Some(next);
        if is_same {
            return;
        }
        let is_own = self.given.is_none();
        if is_own {
            self.own.set(Some(next));
        }
        if let Some(on_change) = &self.on_change {
            on_change.call(next);
        }
    }
}

struct Given<T: 'static> {
    value: Option<ReadSignal<Option<T>>>,
    default_value: Option<T>,
    on_change: Option<EventHandler<T>>,
}

impl<T: Copy + PartialEq + 'static> Given<T> {
    #[track_caller]
    fn follow(self, window: &mut Window, cx: &mut App) -> Chosen<T> {
        Chosen {
            given: self.value,
            own: use_signal(window, cx, || self.default_value),
            on_change: self.on_change,
        }
    }
}

#[derive(Clone)]
enum Choice {
    Single(Chosen<CalendarDate>),
    Range(Chosen<CalendarRange>),
}

impl Choice {
    fn opening_day(&self) -> Option<CalendarDate> {
        match self {
            Self::Single(chosen) => chosen.get(),
            Self::Range(chosen) => chosen.get().map(|range| range.start),
        }
    }
}

#[derive(Clone)]
struct CalendarState {
    choice: Rc<Choice>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    options: AriaCalendarOptions,
    label: Option<SharedString>,
    view: Signal<CalendarView>,
    is_focused: Signal<bool>,
    anchor: Signal<RangeAnchor>,
    /// Whether the pointer is over a day or a button: a range let go anywhere else ends there.
    is_over_button: CopyValue<bool>,
}

impl CalendarState {
    fn is_range(&self) -> bool {
        matches!(*self.choice, Choice::Range(_))
    }

    fn is_unavailable(&self, date: CalendarDate) -> bool {
        let Some(check) = &self.is_date_unavailable else {
            return false;
        };
        check.call(date)
    }

    fn bounded(&self) -> AriaCalendarOptions {
        let check = |date| self.is_unavailable(date);
        self.anchor.get().bounded(&self.options, &check)
    }

    fn value(&self) -> CalendarValue {
        match &*self.choice {
            Choice::Single(chosen) => CalendarValue::Single(chosen.get()),
            Choice::Range(chosen) => CalendarValue::Range {
                value: chosen.get(),
                anchor: self.anchor.get(),
            },
        }
    }

    fn with_cells<R>(&self, read: impl FnOnce(&CalendarCells<'_>) -> R) -> R {
        let check = |date| self.is_unavailable(date);
        let cells = CalendarCells {
            options: self.bounded(),
            view: self.view.get(),
            is_focused: self.is_focused.get(),
            value: self.value(),
            is_unavailable: &check,
        };
        read(&cells)
    }

    fn root_label(&self) -> String {
        let title = self.view.get().title();
        calendar_label(self.label.as_deref(), &title)
    }

    fn is_picking(&self) -> bool {
        self.anchor.get().date.is_some()
    }

    fn set_view(&self, next: CalendarView) {
        let is_same = self.view.get() == next;
        if !is_same {
            self.view.set(next);
        }
    }

    fn set_focused_date(&self, date: CalendarDate) {
        let next = self.view.get().focus_cell(date, &self.bounded());
        self.set_view(next);
    }

    fn set_focused(&self, is_focused: bool) {
        let is_same = self.is_focused.get() == is_focused;
        if !is_same {
            self.is_focused.set(is_focused);
        }
    }

    fn focus_day(&self, date: CalendarDate) {
        self.set_focused_date(date);
        self.set_focused(true);
    }

    /// Another day may already be on its way to the focus: only the day that held it lets go.
    fn leave_day(&self, date: CalendarDate) {
        let is_held = self.view.get().focused_date == date;
        if is_held {
            self.set_focused(false);
        }
    }

    fn set_anchor(&self, date: Option<CalendarDate>) {
        let next = RangeAnchor { date };
        let is_same = self.anchor.get() == next;
        if !is_same {
            self.anchor.set(next);
        }
    }

    fn select_date(&self, date: CalendarDate) {
        let view = self.view.get();
        let check = |day| self.is_unavailable(day);
        match &*self.choice {
            Choice::Single(chosen) => {
                let picked = single_choice(date, view, &self.options, &check);
                if let Some(picked) = picked {
                    chosen.set(picked);
                }
            }
            Choice::Range(chosen) => {
                let anchor = self.anchor.get();
                let picked = anchor.choose(date, view, &self.bounded(), &check);
                self.apply_range_choice(chosen, picked);
            }
        }
    }

    fn apply_range_choice(&self, chosen: &Chosen<CalendarRange>, picked: Option<RangeChoice>) {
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
        let focused = self.view.get().focused_date;
        let is_unavailable = self.is_unavailable(focused);
        if !is_unavailable {
            self.select_date(focused);
        }
    }

    fn commit_selection(&self) {
        if self.is_picking() {
            self.select_date(self.view.get().focused_date);
        }
    }

    fn focus_nearest_available_date(&self, anchor: CalendarDate) {
        let check = |day| self.is_unavailable(day);
        let new_anchor = RangeAnchor { date: Some(anchor) };
        let bounded = new_anchor.bounded(&self.options, &check);
        if let Some(nearest) = nearest_available_date(anchor, &bounded) {
            self.focus_day(nearest);
        }
    }

    fn is_slot_disabled(&self, slot: CalendarSlot) -> bool {
        if self.options.is_disabled {
            return true;
        }
        let view = self.view.get();
        match slot {
            CalendarSlot::Previous => view.is_previous_page_invalid(&self.bounded()),
            CalendarSlot::Next => view.is_next_page_invalid(&self.bounded()),
        }
    }

    fn turn(&self, slot: CalendarSlot) {
        let view = self.view.get();
        let next = match slot {
            CalendarSlot::Previous => view.previous_page(&self.bounded()),
            CalendarSlot::Next => view.next_page(&self.bounded()),
        };
        self.set_view(next);
    }

    fn press_key(&self, event: &KeyDownEvent, cx: &mut App) {
        let key = web_key(&event.keystroke);
        let modifiers = modifiers_of(event.keystroke.modifiers);
        let Some(action) = calendar_key(&key, modifiers, event.is_held, false) else {
            return;
        };
        match action {
            CalendarKey::Move(step) => {
                let next = self.view.get().step(step, &self.bounded());
                self.set_view(next);
            }
            CalendarKey::Select => self.select_focused_date(),
            CalendarKey::Cancel => {
                self.set_anchor(None);
                return;
            }
        }
        cx.stop_propagation();
    }
}

struct Setup {
    label: Option<SharedString>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    is_disabled: bool,
    is_read_only: bool,
    is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    look: Look,
    children: Vec<AnyElement>,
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
}

/// Says a text when it changes, and nothing the first time.
#[track_caller]
fn use_spoken(
    window: &mut Window,
    cx: &mut App,
    text: String,
    is_silent: bool,
    politeness: Politeness,
    timeout_ms: u64,
) {
    let kept = use_hook(window, cx, || CopyValue::new(text.clone()));
    let has_changed = kept.get() != text;
    if !has_changed {
        return;
    }
    kept.set(text.clone());
    if !is_silent {
        announce(&text, politeness, timeout_ms);
    }
}

/// A range being picked ends on the day it has reached when the focus leaves the calendar.
#[track_caller]
fn use_commit_on_leave(
    window: &mut Window,
    cx: &mut App,
    state: &CalendarState,
    focus: &FocusHandle,
) {
    let was_inside = use_hook(window, cx, || CopyValue::new(false));
    // The day that takes the focus next may not be drawn yet.
    let is_moving = state.is_focused.get();
    let is_inside = is_moving || focus.contains_focused(window, cx);
    let has_left = was_inside.get() && !is_inside;
    was_inside.set(is_inside);
    if has_left {
        state.commit_selection();
    }
}

/// The same when the pointer that drags the range lets go away from the days.
fn release_probe(state: CalendarState, focus: FocusHandle) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                let is_left = event.button == MouseButton::Left;
                let is_release = phase.bubble() && is_left;
                let is_on_button = state.is_over_button.get();
                let has_focus = focus.contains_focused(window, cx);
                let ends_there = is_release && has_focus && !is_on_button;
                if ends_there {
                    state.commit_selection();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

#[track_caller]
fn calendar_root(
    window: &mut Window,
    cx: &mut App,
    choice: Choice,
    setup: Setup,
    today: CalendarDate,
) -> AnyElement {
    let options = setup.options(today);
    let opening_day = choice.opening_day();
    let new_focus = cx.focus_handle();
    let focus = use_hook(window, cx, || new_focus);
    let state = CalendarState {
        choice: Rc::new(choice),
        is_date_unavailable: setup.is_date_unavailable,
        options,
        label: setup.label,
        view: use_signal(window, cx, || {
            CalendarView::opening(None, opening_day, &options)
        }),
        is_focused: use_signal(window, cx, || false),
        anchor: use_signal(window, cx, RangeAnchor::default),
        is_over_button: use_hook(window, cx, || CopyValue::new(false)),
    };
    let settled = state.view.get().settled(&state.bounded());
    state.set_view(settled);
    let is_focused = state.is_focused.get();
    let title = state.view.get().title();
    use_spoken(
        window,
        cx,
        title,
        is_focused,
        Politeness::Assertive,
        DEFAULT_TIMEOUT_MS,
    );
    let description = state.with_cells(|cells| cells.selected_date_description());
    use_spoken(
        window,
        cx,
        description,
        false,
        Politeness::Polite,
        SELECTION_TIMEOUT_MS,
    );
    let is_range = state.is_range();
    if is_range {
        use_commit_on_leave(window, cx, &state, &focus);
    }
    let release = is_range.then(|| release_probe(state.clone(), focus.clone()));
    let is_invalid = state.with_cells(|cells| cells.is_value_invalid());
    let root = div()
        .id("calendar")
        .role(Role::Application)
        .aria_label(state.root_label())
        .track_focus(&focus)
        .look(setup.look)
        .data("disabled", options.is_disabled)
        .data("invalid", is_invalid)
        .children(setup.children)
        .children(release);
    provide(state, root).into_any_element()
}

pub struct Calendar {
    key: Key,
    aria_label: Option<SharedString>,
    value: Option<ReadSignal<Option<CalendarDate>>>,
    default_value: Option<CalendarDate>,
    on_change: Option<EventHandler<CalendarDate>>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    is_disabled: bool,
    is_read_only: bool,
    is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    today: Option<CalendarDate>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Calendar);
crate::default_new!(Calendar);

impl Calendar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            aria_label: None,
            value: None,
            default_value: None,
            on_change: None,
            min_value: None,
            max_value: None,
            is_disabled: false,
            is_read_only: false,
            is_invalid: false,
            first_day_of_week: None,
            is_date_unavailable: None,
            today: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn value(mut self, value: ReadSignal<Option<CalendarDate>>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: CalendarDate) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(CalendarDate) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn min_value(mut self, min_value: CalendarDate) -> Self {
        self.min_value = Some(min_value);
        self
    }

    pub fn max_value(mut self, max_value: CalendarDate) -> Self {
        self.max_value = Some(max_value);
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn is_read_only(mut self, is_read_only: bool) -> Self {
        self.is_read_only = is_read_only;
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn first_day_of_week(mut self, first_day_of_week: WeekdayIndex) -> Self {
        self.first_day_of_week = Some(first_day_of_week);
        self
    }

    pub fn is_date_unavailable(
        mut self,
        is_date_unavailable: impl Fn(CalendarDate) -> bool + 'static,
    ) -> Self {
        self.is_date_unavailable = Some(Callback::new(is_date_unavailable));
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Calendar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let clock_day = use_today(window, cx);
        let Some(today) = self.today.or(clock_day.get()) else {
            return div().into_any_element();
        };
        let given = Given {
            value: self.value,
            default_value: self.default_value,
            on_change: self.on_change,
        };
        let choice = Choice::Single(given.follow(window, cx));
        let setup = Setup {
            label: self.aria_label,
            min_value: self.min_value,
            max_value: self.max_value,
            is_disabled: self.is_disabled,
            is_read_only: self.is_read_only,
            is_invalid: self.is_invalid,
            first_day_of_week: self.first_day_of_week,
            is_date_unavailable: self.is_date_unavailable,
            look: self.look,
            children: self.children,
        };
        calendar_root(window, cx, choice, setup, today)
    }
}

pub struct RangeCalendar {
    key: Key,
    aria_label: Option<SharedString>,
    value: Option<ReadSignal<Option<CalendarRange>>>,
    default_value: Option<CalendarRange>,
    on_change: Option<EventHandler<CalendarRange>>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    is_disabled: bool,
    is_read_only: bool,
    is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    today: Option<CalendarDate>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(RangeCalendar);
crate::default_new!(RangeCalendar);

impl RangeCalendar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            aria_label: None,
            value: None,
            default_value: None,
            on_change: None,
            min_value: None,
            max_value: None,
            is_disabled: false,
            is_read_only: false,
            is_invalid: false,
            first_day_of_week: None,
            is_date_unavailable: None,
            today: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn value(mut self, value: ReadSignal<Option<CalendarRange>>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: CalendarRange) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(CalendarRange) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn min_value(mut self, min_value: CalendarDate) -> Self {
        self.min_value = Some(min_value);
        self
    }

    pub fn max_value(mut self, max_value: CalendarDate) -> Self {
        self.max_value = Some(max_value);
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn is_read_only(mut self, is_read_only: bool) -> Self {
        self.is_read_only = is_read_only;
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn first_day_of_week(mut self, first_day_of_week: WeekdayIndex) -> Self {
        self.first_day_of_week = Some(first_day_of_week);
        self
    }

    pub fn is_date_unavailable(
        mut self,
        is_date_unavailable: impl Fn(CalendarDate) -> bool + 'static,
    ) -> Self {
        self.is_date_unavailable = Some(Callback::new(is_date_unavailable));
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for RangeCalendar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for RangeCalendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let clock_day = use_today(window, cx);
        let Some(today) = self.today.or(clock_day.get()) else {
            return div().into_any_element();
        };
        let given = Given {
            value: self.value,
            default_value: self.default_value,
            on_change: self.on_change,
        };
        let choice = Choice::Range(given.follow(window, cx));
        let setup = Setup {
            label: self.aria_label,
            min_value: self.min_value,
            max_value: self.max_value,
            is_disabled: self.is_disabled,
            is_read_only: self.is_read_only,
            is_invalid: self.is_invalid,
            first_day_of_week: self.first_day_of_week,
            is_date_unavailable: self.is_date_unavailable,
            look: self.look,
            children: self.children,
        };
        calendar_root(window, cx, choice, setup, today)
    }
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

pub struct CalendarButton {
    key: Key,
    which: CalendarSlot,
    look: Look,
    children: Vec<AnyElement>,
}

component!(CalendarButton);
crate::default_new!(CalendarButton);

impl CalendarButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            which: CalendarSlot::Previous,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn which(mut self, which: CalendarSlot) -> Self {
        self.which = which;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for CalendarButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CalendarButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CalendarState>(window, cx);
        let focus = use_focus_watch(window, cx);
        let contact = use_contact(window, cx);
        let which = self.which;
        let is_disabled = state.is_slot_disabled(which);
        // At the last month the button can no longer hold the focus: the days take it.
        let hands_over = is_disabled && focus.has_focus;
        if hands_over {
            state.set_focused(true);
        }
        let shows_ring = focus.has_focus && window.last_input_was_keyboard();
        let is_over_button = state.is_over_button;
        let button = div()
            .id(which.as_str())
            .role(Role::Button)
            .aria_label(which.label())
            .track_focus(&focus.in_order(!is_disabled))
            .on_click(move |_, _, _| {
                if !is_disabled {
                    state.turn(which);
                }
            })
            .look(self.look)
            .data("disabled", is_disabled)
            .data("focused", focus.has_focus)
            .data("focus-visible", shows_ring)
            .children(self.children);
        contact.follow(button, is_disabled, move |is_over| {
            is_over_button.set(is_over)
        })
    }
}

pub struct CalendarHeading {
    key: Key,
    look: Look,
}

component!(CalendarHeading);
crate::default_new!(CalendarHeading);

impl CalendarHeading {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CalendarHeading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CalendarState>(window, cx);
        let title = state.view.get().title();
        div().look(self.look).child(title)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarCellDay {
    pub date: CalendarDate,
    pub is_today: bool,
}

/// The rows are `tr` and the places of the days are `td` for the looks above them.
pub struct CalendarGrid {
    key: Key,
    header_look: Look,
    header_cell_look: Look,
    body_look: Look,
    cell_look: Option<Callback<CalendarCellDay, Look>>,
    look: Look,
}

component!(CalendarGrid);
crate::default_new!(CalendarGrid);

impl CalendarGrid {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            header_look: Look::new(),
            header_cell_look: Look::new(),
            body_look: Look::new(),
            cell_look: None,
            look: Look::new(),
        }
    }

    pub fn header_look(mut self, header_look: Look) -> Self {
        self.header_look = header_look;
        self
    }

    pub fn header_cell_look(mut self, header_cell_look: Look) -> Self {
        self.header_cell_look = header_cell_look;
        self
    }

    pub fn body_look(mut self, body_look: Look) -> Self {
        self.body_look = body_look;
        self
    }

    pub fn cell_look(mut self, cell_look: impl Fn(CalendarCellDay) -> Look + 'static) -> Self {
        self.cell_look = Some(Callback::new(cell_look));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CalendarGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CalendarState>(window, cx);
        let start = state.view.get().start;
        let month = CalendarView {
            focused_date: start,
            start,
        };
        let options = state.options;
        let centered = Look::new().flex().items_center().justify_center();
        let header_cell = cn([centered, self.header_cell_look]);
        let headers = weekday_headers(&options)
            .map(|name| div().look(header_cell.clone()).tag("th").child(name));
        let header = div().flex().look(self.header_look).children(headers);
        let cell_look = self.cell_look;
        let weeks = month.weeks(&options);
        let rows = weeks.into_iter().enumerate().map(|(index, week)| {
            let cells = week.map(|date| CalendarCell {
                key: Key::here().named(date.iso_string()),
                state: state.clone(),
                date,
                month_start: start,
                look: look_of_day(cell_look.as_ref(), date, options.today),
            });
            div()
                .id(("week", index))
                .role(Role::Row)
                .flex()
                .look(Look::new())
                .tag("tr")
                .children(cells)
        });
        let rows: Vec<Boxed> = rows.collect();
        let body = div().flex().flex_col().look(self.body_look).children(rows);
        let keys = state.clone();
        div()
            .id("grid")
            .role(Role::Grid)
            .aria_label(state.root_label())
            .on_key_down(move |event, _, cx| keys.press_key(event, cx))
            .flex()
            .flex_col()
            .look(self.look)
            .child(header)
            .child(body)
    }
}

fn look_of_day(
    cell_look: Option<&Callback<CalendarCellDay, Look>>,
    date: CalendarDate,
    today: CalendarDate,
) -> Look {
    let Some(cell_look) = cell_look else {
        return Look::new();
    };
    let is_today = date == today;
    cell_look.call(CalendarCellDay { date, is_today })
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

/// What the press in progress began with, on the day it began on.
#[derive(Clone, Copy)]
struct CellPress {
    is_anchor: CopyValue<bool>,
    is_boundary: CopyValue<bool>,
    is_by_mouse: CopyValue<bool>,
}

impl CellPress {
    fn new() -> Self {
        Self {
            is_anchor: CopyValue::new(false),
            is_boundary: CopyValue::new(false),
            is_by_mouse: CopyValue::new(false),
        }
    }

    fn end(self) {
        self.is_anchor.set(false);
        self.is_boundary.set(false);
    }
}

#[derive(Clone)]
struct Day {
    state: CalendarState,
    date: CalendarDate,
    is_invalid: bool,
    is_press_disabled: bool,
    is_selectable: bool,
    press: CellPress,
}

impl Day {
    fn focus_and_select(&self) {
        self.state.focus_day(self.date);
        self.state.select_date(self.date);
    }

    fn mouse_down(&self) {
        self.press.is_by_mouse.set(true);
        let is_picking = self.state.is_picking();
        let can_drag = self.state.is_range() && !is_picking && !self.is_press_disabled;
        if !can_drag {
            return;
        }
        let highlighted = self.state.with_cells(|cells| cells.highlighted());
        let boundary = boundary_anchor(highlighted, self.date, self.is_invalid);
        if let Some(other_end) = boundary {
            self.state.focus_day(self.date);
            self.state.set_anchor(Some(other_end));
            self.press.is_boundary.set(true);
            return;
        }
        self.focus_and_select();
        self.press.is_anchor.set(true);
    }

    /// Also runs for a press that began on another day.
    fn mouse_up(&self) {
        let is_open = self.state.is_range() && !self.is_press_disabled;
        if is_open {
            self.end_range();
        }
        self.press.end();
    }

    fn end_range(&self) {
        if self.press.is_boundary.get() {
            self.state.set_anchor(Some(self.date));
            return;
        }
        let is_picking = self.state.is_picking();
        let ends_here = is_picking && !self.press.is_anchor.get();
        if ends_here {
            self.focus_and_select();
        }
    }

    fn click(&self, event: &ClickEvent) {
        let is_by_mouse = self.press.is_by_mouse.get();
        self.press.is_by_mouse.set(false);
        let is_handled = event.is_keyboard() || self.is_press_disabled;
        if is_handled {
            return;
        }
        // A range already followed the mouse: only a screen reader still has to be served.
        let is_done = self.state.is_range() && is_by_mouse;
        if !is_done {
            self.focus_and_select();
        }
    }

    fn press_key(&self, event: &KeyDownEvent, cx: &mut App) {
        let key = web_key(&event.keystroke);
        let is_press = key == "Enter" || key == " ";
        let is_plain = !event.keystroke.modifiers.modified();
        let is_ours = is_press && is_plain && !self.is_press_disabled;
        if !is_ours {
            return;
        }
        cx.stop_propagation();
        if event.is_held {
            return;
        }
        let starts_range = self.state.is_range() && !self.state.is_picking();
        self.focus_and_select();
        if starts_range {
            self.state.focus_nearest_available_date(self.date);
        }
    }

    fn hover(&self, is_over: bool) {
        self.state.is_over_button.set(is_over);
        if !is_over {
            self.press.is_by_mouse.set(false);
        }
        let is_picking = self.state.is_picking();
        let follows = self.state.is_range() && is_picking;
        if !follows {
            return;
        }
        if !is_over {
            self.press.end();
            return;
        }
        if self.is_selectable {
            self.state.set_focused_date(self.date);
        }
    }
}

struct CalendarCell {
    key: Key,
    state: CalendarState,
    date: CalendarDate,
    month_start: CalendarDate,
    look: Look,
}

component!(CalendarCell);

impl CalendarCell {
    fn follow_focus(
        &self,
        cell: &CellState,
        focus: &FocusWatch,
        window: &mut Window,
        cx: &mut App,
    ) {
        if focus.is_gained() {
            if !cell.is_disabled {
                self.state.focus_day(self.date);
            }
            return;
        }
        if focus.is_lost() {
            self.state.leave_day(self.date);
            return;
        }
        let is_asked = cell.is_focused && !focus.has_focus;
        if is_asked {
            let handle = focus.handle.clone();
            window.defer(cx, move |window, cx| handle.focus(window, cx));
        }
    }
}

impl RenderOnce for CalendarCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = use_focus_watch(window, cx);
        let contact = use_contact(window, cx);
        let press = use_hook(window, cx, CellPress::new);
        let month_start = self.month_start;
        let cell = self
            .state
            .with_cells(|cells| cells.cell(self.date, month_start));
        self.follow_focus(&cell, &focus, window, cx);
        let is_selectable = cell.is_selectable();
        let is_read_only = self.state.options.is_read_only;
        let day = Rc::new(Day {
            state: self.state,
            date: self.date,
            is_invalid: cell.is_invalid,
            is_press_disabled: !is_selectable || is_read_only,
            is_selectable,
            press,
        });
        let is_held = focus.has_focus && cell.is_focused;
        let shows_ring = is_held && window.last_input_was_keyboard();
        let prompt = cell.range_prompt.unwrap_or_default();
        let mut button = div()
            .id("day")
            .role(Role::Button)
            .aria_label(cell.label.clone())
            .aria_description(prompt);
        if let Some(tab_index) = cell.tab_index {
            let is_tab_stop = tab_index == 0;
            button = button.track_focus(&focus.in_order(is_tab_stop));
        }
        let pressed = day.clone();
        let released = day.clone();
        let clicked = day.clone();
        let keyed = day.clone();
        let button = button
            .on_key_down(move |event, _, cx| keyed.press_key(event, cx))
            .on_click(move |event, _, _| clicked.click(event))
            .look(self.look)
            .on_mouse_down(MouseButton::Left, move |_, _, _| pressed.mouse_down())
            .on_mouse_up(MouseButton::Left, move |_, _, _| released.mouse_up())
            .data("focused", cell.is_focused)
            .data("focus-visible", shows_ring)
            .data("unavailable", cell.is_unavailable)
            .data("disabled", cell.is_disabled)
            .data("outside-visible-range", cell.is_outside_visible_range)
            .data("outside-month", cell.is_outside_month)
            .data("selected", cell.is_selected)
            .data("selection-start", cell.is_selection_start)
            .data("selection-end", cell.is_selection_end)
            .data("invalid", cell.is_invalid)
            .data("today", cell.is_today)
            .child(cell.text());
        let button = contact.follow(button, !is_selectable, move |is_over| day.hover(is_over));
        div()
            .id("cell")
            .role(Role::GridCell)
            .aria_selected(cell.is_selected)
            .look(Look::new())
            .tag("td")
            .child(button)
    }
}

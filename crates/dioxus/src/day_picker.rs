//! The headless calendar: react-day-picker's `DayPicker`, for Dioxus. It
//! draws the months `ndekoui_core::day_picker` lays out, with the class the
//! caller gives each part, and answers clicks and keys as react-day-picker
//! does: a click selects the day in the picker's mode, the arrow keys, Page
//! Up, Page Down, Home and End move the focus from day to day and turn the
//! months, and one day button alone sits in the tab order.
//!
//! Ported from `react-day-picker` 9.14.0, MIT License, Copyright (c)
//! 2014-2025 Giampaolo Bellavite and contributors. THIRD_PARTY_NOTICES.md
//! holds the full notice.
//!
//! ```ignore
//! use dioxus::prelude::*;
//! use ndekoui_dioxus::day_picker::{DayPicker, DayPickerMode, DaySelection};
//!
//! let mut day = use_signal(|| DaySelection::Single(None));
//! rsx! {
//!     DayPicker {
//!         mode: DayPickerMode::Single,
//!         selected: day(),
//!         on_select: move |next| day.set(next),
//!     }
//! }
//! ```

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::composite::item_tab_index;
use ndekoui_core::date::{CalendarDate, WeekdayIndex};
use ndekoui_core::day_picker::{
    CAPTION_STATUS_STYLE, CalendarDay, CalendarMonth, CalendarWeek, DayPickerOptions, DayState,
    LABEL_MONTH_DROPDOWN, LABEL_NAV, LABEL_NEXT, LABEL_PREVIOUS, LABEL_WEEK_NUMBER_HEADER,
    LABEL_YEAR_DROPDOWN, LOCALE_CODE, calendar_months, day_classes, day_state, focus_move_of,
    focus_target, format_caption, format_day, format_month_dropdown, format_week_number,
    format_weekday_name, format_year_dropdown, initial_month, label_grid, label_gridcell,
    label_week_number, month_options, month_to_show, next_month, previous_month, step_focus,
    weekdays, with_month_index, with_year, year_options,
};
pub use ndekoui_core::day_picker::{
    CustomModifier, DateRange, DayPickerClassNames, DayPickerMode, DayPickerPart, DaySelection,
    DropdownOption, Matcher, SUNDAY, format_long_date, label_weekday,
};

use crate::date::use_today;

/// What a `data-*` attribute that is set holds.
const TRUE: &str = "true";
/// `dir` for right-to-left pages.
const RTL: &str = "rtl";
/// The months a picker shows when `number_of_months` is left out.
const DEFAULT_NUMBER_OF_MONTHS: u32 = 1;
/// The text of the week numbers' head: react-day-picker writes none.
const WEEK_NUMBER_HEADER_TEXT: &str = "";
/// The points of react-day-picker's left chevron.
const LEFT_POINTS: &str = "16 18.112 9.81111111 12 16 5.87733333 14.0888889 4 6 12 14.0888889 20";
/// The points of react-day-picker's right chevron.
const RIGHT_POINTS: &str = "8 18.112 14.18888889 12 8 5.87733333 9.91111111 4 18 12 9.91111111 20";
/// The width and height of react-day-picker's chevron.
const CHEVRON_SIZE: &str = "24";
const CHEVRON_VIEW_BOX: &str = "0 0 24 24";

/// The way a navigation button's chevron points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChevronOrientation {
    /// Toward the previous month.
    Left,
    /// Toward the next month.
    Right,
}

/// What the picker hands the chevron of a navigation button, as
/// react-day-picker hands its `Chevron` component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChevronProps {
    /// The way it points.
    pub orientation: ChevronOrientation,
    /// The class of `chevron` in the picker's class names.
    pub class: String,
    /// Whether its button has no month to go to.
    pub disabled: bool,
}

/// Draws the chevron of a navigation button, as react-day-picker's
/// `components.Chevron` does. Dioxus compares props, so the drawing is
/// wrapped to compare by address.
#[derive(Clone, Copy, Debug)]
pub struct Chevron(pub fn(ChevronProps) -> Element);

impl PartialEq for Chevron {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

fn points_of(orientation: ChevronOrientation) -> &'static str {
    match orientation {
        ChevronOrientation::Left => LEFT_POINTS,
        ChevronOrientation::Right => RIGHT_POINTS,
    }
}

/// react-day-picker's own chevron: a filled arrow head.
pub fn default_chevron(props: ChevronProps) -> Element {
    let points = points_of(props.orientation);
    rsx! {
        svg {
            class: props.class,
            "width": CHEVRON_SIZE,
            "height": CHEVRON_SIZE,
            "viewBox": CHEVRON_VIEW_BOX,
            polygon { "points": points }
        }
    }
}

/// What the picker hands the frame of a month, as react-day-picker hands
/// its `Month` component.
pub struct MonthFrameProps {
    /// The first day of the month on show.
    pub month: CalendarDate,
    /// The month's place among the months on show, from 0.
    pub display_index: usize,
    /// The class of `month` in the picker's class names.
    pub class: String,
    /// The month's caption and grid.
    pub children: Element,
}

/// Draws the frame of a month around its caption and grid, as
/// react-day-picker's `components.Month` does. It runs while the picker
/// draws, so it calls no hooks: a frame with state returns a component.
/// Dioxus compares props, so the drawing is wrapped to compare by address.
#[derive(Clone, Copy, Debug)]
pub struct MonthFrame(pub fn(MonthFrameProps) -> Element);

impl PartialEq for MonthFrame {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// react-day-picker's own frame: a `<div>` with the month's class.
pub fn default_month_frame(props: MonthFrameProps) -> Element {
    rsx! {
        div { class: props.class, {props.children} }
    }
}

/// Gives the style of a day's cell from its date and the selection on
/// show, as a react-day-picker `components.Day` that sets `style` does.
/// Wrapped to compare by address, as `Chevron` is.
#[derive(Clone, Copy, Debug)]
pub struct DayStyle(pub fn(CalendarDate, Option<&DaySelection>) -> Option<String>);

impl PartialEq for DayStyle {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// react-day-picker's own cells, which have no style.
fn no_day_style(_day: CalendarDate, _selected: Option<&DaySelection>) -> Option<String> {
    None
}

/// What the picker hands the label of a month's caption, as
/// react-day-picker hands its `CaptionLabel` component.
pub struct CaptionLabelProps {
    /// The class of `caption_label` in the picker's class names.
    pub class: String,
    /// The month's caption: `November 2026`.
    pub text: String,
}

/// Draws the label of a month's caption, as react-day-picker's
/// `components.CaptionLabel` does. It runs while the picker draws, so it
/// calls no hooks: a label with state returns a component. Wrapped to
/// compare by address, as `Chevron` is.
#[derive(Clone, Copy, Debug)]
pub struct CaptionLabel(pub fn(CaptionLabelProps) -> Element);

impl PartialEq for CaptionLabel {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// react-day-picker's own label: a `<span>` screen readers follow.
pub fn default_caption_label(props: CaptionLabelProps) -> Element {
    rsx! {
        span { class: props.class, role: "status", "aria-live": "polite", {props.text} }
    }
}

/// What the picker hands the frame of a month's grid, as react-day-picker
/// hands its `MonthGrid` component.
pub struct MonthGridProps {
    /// The month's `<table>`.
    pub children: Element,
}

/// Draws the frame of a month's grid around its `<table>`, as
/// react-day-picker's `components.MonthGrid` does. It calls no hooks, as
/// `MonthFrame` does not. Wrapped to compare by address.
#[derive(Clone, Copy, Debug)]
pub struct MonthGrid(pub fn(MonthGridProps) -> Element);

impl PartialEq for MonthGrid {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// react-day-picker's own grid: the `<table>` alone.
pub fn default_month_grid(props: MonthGridProps) -> Element {
    props.children
}

/// Draws what a day's button holds from its date, as a react-day-picker
/// `components.DayButton` that hands its own children to `DayButton` does.
/// Wrapped to compare by address.
#[derive(Clone, Copy, Debug)]
pub struct DayButtonContent(pub fn(CalendarDate) -> Element);

impl PartialEq for DayButtonContent {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// react-day-picker's own button content: the day's number.
pub fn default_day_button_content(date: CalendarDate) -> Element {
    let text = format_day(date);
    rsx! {
        {text}
    }
}

/// Draws what a week's number cell holds from the week's number, as a
/// react-day-picker `components.WeekNumber` that keeps the cell's props
/// does. Wrapped to compare by address.
#[derive(Clone, Copy, Debug)]
pub struct WeekNumberContent(pub fn(u32) -> Element);

impl PartialEq for WeekNumberContent {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// react-day-picker's own content: the number in two digits.
pub fn default_week_number_content(number: u32) -> Element {
    let text = format_week_number(number);
    rsx! {
        {text}
    }
}

/// What the picker hands a caption's month or year dropdown, as
/// react-day-picker hands its `MonthsDropdown` and `YearsDropdown`.
pub struct DropdownProps {
    /// The month's index from 0, or the year, on show.
    pub value: i32,
    /// The choices.
    pub options: Vec<DropdownOption>,
    /// The dropdown's label: `Choose the Month` or `Choose the Year`.
    pub aria_label: &'static str,
    /// Shows the month or the year chosen.
    pub on_change: EventHandler<i32>,
}

/// Draws a caption's month or year dropdown. It calls no hooks: a dropdown
/// with state returns a component. Wrapped to compare by address.
#[derive(Clone, Copy, Debug)]
pub struct Dropdown(pub fn(DropdownProps) -> Element);

impl PartialEq for Dropdown {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// What the picker hands the box of a caption's dropdowns, as
/// react-day-picker hands its `DropdownNav`.
pub struct DropdownNavProps {
    /// The month's control, the year's and the caption screen readers
    /// follow.
    pub children: Element,
}

/// Draws the box of a caption's dropdowns. It calls no hooks. Wrapped to
/// compare by address.
#[derive(Clone, Copy, Debug)]
pub struct DropdownNav(pub fn(DropdownNavProps) -> Element);

impl PartialEq for DropdownNav {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// A caption that reads as dropdowns, as react-day-picker's
/// `captionLayout` draws it: `dropdown` with both, `dropdown-months` with
/// `months` alone, `dropdown-years` with `years` alone. A control left out
/// shows its month or year as text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaptionDropdowns {
    /// Draws the box, as `components.DropdownNav`.
    pub nav: DropdownNav,
    /// Draws the month's dropdown, as `components.MonthsDropdown`.
    pub months: Option<Dropdown>,
    /// Draws the year's dropdown, as `components.YearsDropdown`.
    pub years: Option<Dropdown>,
}

/// Whether the caption shows a year dropdown.
fn has_year_dropdown(dropdowns: Option<CaptionDropdowns>) -> bool {
    let Some(dropdowns) = dropdowns else {
        return false;
    };
    dropdowns.years.is_some()
}

/// The props that shape the picker, handed from the part to the drawing.
#[derive(Clone, PartialEq)]
struct Settings {
    mode: Option<DayPickerMode>,
    required: Option<bool>,
    selected: Option<DaySelection>,
    on_select: Option<EventHandler<DaySelection>>,
    month: Option<CalendarDate>,
    default_month: Option<CalendarDate>,
    on_month_change: Option<EventHandler<CalendarDate>>,
    number_of_months: Option<u32>,
    week_starts_on: Option<WeekdayIndex>,
    show_outside_days: bool,
    fixed_weeks: bool,
    show_week_number: bool,
    hide_navigation: bool,
    hide_weekdays: bool,
    disable_navigation: bool,
    paged_navigation: bool,
    start_month: Option<CalendarDate>,
    end_month: Option<CalendarDate>,
    disabled: Vec<Matcher>,
    hidden: Vec<Matcher>,
    modifiers: Vec<CustomModifier>,
    modifiers_class_names: Vec<(String, String)>,
    min: u32,
    max: u32,
    dir: Option<String>,
    class: Option<String>,
    class_names: DayPickerClassNames,
    chevron: Chevron,
    month_frame: MonthFrame,
    day_style: DayStyle,
    exclude_disabled: bool,
    caption_label: CaptionLabel,
    month_grid: MonthGrid,
    day_button_content: DayButtonContent,
    week_number_content: WeekNumberContent,
    caption_dropdowns: Option<CaptionDropdowns>,
}

impl Settings {
    /// The options the core computes with, from the props and today.
    fn options(&self, today: CalendarDate) -> DayPickerOptions {
        let is_rtl = self.dir.as_deref() == Some(RTL);
        let number_of_months = self.number_of_months.unwrap_or(DEFAULT_NUMBER_OF_MONTHS);
        let week_starts_on = self.week_starts_on.unwrap_or(SUNDAY);
        DayPickerOptions {
            mode: self.mode,
            required: self.required,
            today,
            week_starts_on,
            number_of_months,
            show_outside_days: self.show_outside_days,
            fixed_weeks: self.fixed_weeks,
            show_week_number: self.show_week_number,
            disabled: self.disabled.clone(),
            hidden: self.hidden.clone(),
            modifiers: self.modifiers.clone(),
            start_month: self.start_month,
            end_month: self.end_month,
            disable_navigation: self.disable_navigation,
            paged_navigation: self.paged_navigation,
            min: self.min,
            max: self.max,
            is_rtl,
            exclude_disabled: self.exclude_disabled,
            has_year_dropdown: has_year_dropdown(self.caption_dropdowns),
        }
    }

    /// The class the caller gives `part`.
    fn class_of(&self, part: DayPickerPart) -> String {
        let class = self.class_names.get(part);
        class.to_string()
    }
}

/// `"true"` when set, as React writes a `data-*` attribute that is true;
/// none otherwise, as React leaves out one that is `undefined`.
fn flag(is_set: bool) -> Option<&'static str> {
    if is_set {
        return Some(TRUE);
    }
    None
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    "false"
}

/// `tabindex` for a navigation button: -1 when it has no month to go to,
/// none otherwise.
fn out_of_tab_order(is_unavailable: bool) -> Option<i32> {
    if is_unavailable {
        return Some(-1);
    }
    None
}

/// The root's classes, as react-day-picker joins its own and the caller's,
/// leaving out the empty ones.
fn joined_class(own: &str, caller: Option<&String>) -> String {
    let mut parts = Vec::new();
    let has_own = !own.is_empty();
    if has_own {
        parts.push(own.to_string());
    }
    if let Some(caller) = caller {
        let has_caller = !caller.is_empty();
        if has_caller {
            parts.push(caller.clone());
        }
    }
    parts.join(" ")
}

/// The selection on show: the caller's when it listens to `on_select`, the
/// picker's own otherwise, and none without a mode.
fn selection_of(settings: &Settings, own_selection: Option<DaySelection>) -> Option<DaySelection> {
    let has_mode = settings.mode.is_some();
    if !has_mode {
        return None;
    }
    let is_held_by_caller = settings.on_select.is_some();
    if is_held_by_caller {
        return settings.selected.clone();
    }
    own_selection
}

/// The first month on show: the caller's `month`, kept within the months
/// the picker may show, or the picker's own.
fn first_month_of(
    settings: &Settings,
    options: &DayPickerOptions,
    own_month: CalendarDate,
) -> CalendarDate {
    let Some(asked) = settings.month else {
        return own_month;
    };
    initial_month(Some(asked), None, options)
}

/// The label of a day's cell: only a picker without a mode labels its
/// cells, and never a hidden one.
fn gridcell_label_of(state: &DayState, date: CalendarDate, is_interactive: bool) -> Option<String> {
    let is_hidden = state.flags.hidden;
    let is_labelled = !is_interactive && !is_hidden;
    if !is_labelled {
        return None;
    }
    let is_today = state.flags.today;
    Some(label_gridcell(date, is_today))
}

/// The month `data-month` names: an outside day's own.
fn outside_month_of(day: CalendarDay) -> Option<String> {
    let is_outside = day.is_outside();
    if !is_outside {
        return None;
    }
    Some(day.date_month_id())
}

/// A week's key: its number, as react-day-picker keys its rows, with its
/// first day, since the same week shows other days in another month.
fn week_key(week: &CalendarWeek) -> String {
    let first = week.days.first();
    let first_key = first.map(|day| day.key());
    let first_key = first_key.unwrap_or_default();
    format!("{}_{first_key}", week.number)
}

/// What the picker's parts read and change, as of the last render.
#[derive(Clone)]
struct Picker {
    settings: Rc<Settings>,
    options: Rc<DayPickerOptions>,
    selection: Rc<Option<DaySelection>>,
    first_month: CalendarDate,
    own_selection: Signal<Option<DaySelection>>,
    own_month: Signal<CalendarDate>,
    focused: Signal<Option<CalendarDay>>,
    last_focused: Signal<Option<CalendarDay>>,
}

impl Picker {
    /// Shows `date`'s month first, kept within the months the picker may
    /// show, as `goToMonth` does.
    fn go_to_month(&self, date: CalendarDate) {
        let month = month_to_show(date, &self.options);
        let Some(month) = month else {
            return;
        };
        let mut own_month = self.own_month;
        own_month.set(month);
        if let Some(handler) = self.settings.on_month_change {
            handler.call(month);
        }
    }

    /// Selects `date` in the picker's mode, as a click does.
    fn select(&self, date: CalendarDate) {
        let Some(mode) = self.settings.mode else {
            return;
        };
        let current = self.selection.as_ref().clone();
        let current = current.unwrap_or_else(|| DaySelection::empty(mode));
        let next = current.select(date, &self.options);
        let Some(next) = next else {
            return;
        };
        let mut own_selection = self.own_selection;
        own_selection.set(Some(next.clone()));
        if let Some(handler) = self.settings.on_select {
            handler.call(next);
        }
    }

    /// A click on `day`: it takes the focus, and its date the selection
    /// unless it is disabled.
    fn click(&self, event: MouseEvent, day: CalendarDay, is_disabled: bool) {
        event.prevent_default();
        event.stop_propagation();
        let mut focused = self.focused;
        focused.set(Some(day));
        if is_disabled {
            return;
        }
        self.select(day.date);
    }

    fn focus(&self, day: CalendarDay) {
        let mut focused = self.focused;
        focused.set(Some(day));
    }

    /// The focus left the days: the day it leaves takes the tab stop.
    fn blur(&self) {
        let mut focused = self.focused;
        let mut last_focused = self.last_focused;
        let leaving = *focused.peek();
        last_focused.set(leaving);
        focused.set(None);
    }

    /// Moves the focus as a key asks, turning the months when the day it
    /// reaches is not on show.
    fn press_key(&self, event: KeyboardEvent) {
        let key = event.key();
        let key_text = key.to_string();
        let modifiers = event.modifiers();
        let shift = modifiers.shift();
        let is_rtl = self.options.is_rtl;
        let focus_move = focus_move_of(&key_text, shift, is_rtl);
        let Some(focus_move) = focus_move else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        let mut focused = self.focused;
        let current = *focused.peek();
        let Some(current) = current else {
            return;
        };
        let step = step_focus(focus_move, current, self.first_month, &self.options);
        let Some(step) = step else {
            return;
        };
        if let Some(month) = step.month {
            self.go_to_month(month);
        }
        focused.set(Some(step.day));
    }
}

/// react-day-picker's `DayPicker`: the months, their weeks and their days,
/// with a navigation bar, in a `<div>` whose `lang` is `en-US`.
///
/// Without `on_select`, the picker holds its own selection, starting from
/// `selected`; with it, it shows `selected` and hands each new selection to
/// `on_select`, as react-day-picker does. The same goes for `month` and
/// `on_month_change`. Today is the page's, which the page sends once it has
/// the render, unless `today` gives it: until then the picker draws
/// nothing, so the server's render and the page's agree.
#[component]
pub fn DayPicker(
    /// How a click selects: one day, several or a range. Without a mode the
    /// days take no clicks.
    mode: Option<DayPickerMode>,
    /// Whether a click may leave nothing selected. Left out, the root has
    /// no `data-required`.
    required: Option<bool>,
    /// The selection on show, or the first one when the picker holds it.
    selected: Option<DaySelection>,
    /// Runs with each new selection; the caller then holds it.
    on_select: Option<EventHandler<DaySelection>>,
    /// Today, the page's when left out.
    today: Option<CalendarDate>,
    /// The first month on show, when the caller holds it.
    month: Option<CalendarDate>,
    /// The first month on show at first, when the picker holds it.
    default_month: Option<CalendarDate>,
    /// Runs with the first month on show each time it changes.
    on_month_change: Option<EventHandler<CalendarDate>>,
    /// How many months show side by side, 1 by default.
    number_of_months: Option<u32>,
    /// The first day of the week, Sunday (0) by default.
    week_starts_on: Option<WeekdayIndex>,
    /// Whether the days of the months around fill the first and last weeks.
    #[props(default)]
    show_outside_days: bool,
    /// Whether every month shows six weeks.
    #[props(default)]
    fixed_weeks: bool,
    /// Whether a column shows the weeks' numbers.
    #[props(default)]
    show_week_number: bool,
    /// Whether the navigation bar is left out.
    #[props(default)]
    hide_navigation: bool,
    /// Whether the weekdays' heads are left out.
    #[props(default)]
    hide_weekdays: bool,
    /// Whether the months stay as they are.
    #[props(default)]
    disable_navigation: bool,
    /// Whether the navigation buttons move by `number_of_months`.
    #[props(default)]
    paged_navigation: bool,
    /// The first month the picker may show.
    start_month: Option<CalendarDate>,
    /// The last month the picker may show.
    end_month: Option<CalendarDate>,
    /// The days that take no clicks.
    #[props(default)]
    disabled: Vec<Matcher>,
    /// The days left out of the grid.
    #[props(default)]
    hidden: Vec<Matcher>,
    /// The caller's modifiers, whose names become classes of their days.
    #[props(default)]
    modifiers: Vec<CustomModifier>,
    /// The class of each modifier, by name, over the picker's own.
    #[props(default)]
    modifiers_class_names: Vec<(String, String)>,
    /// The fewest days a range spans or a multiple selection holds.
    #[props(default)]
    min: u32,
    /// The most days a range spans or a multiple selection holds, none when
    /// 0.
    #[props(default)]
    max: u32,
    /// `dir`: with `rtl`, the left and right arrows swap.
    #[props(into)]
    dir: Option<String>,
    /// The root's classes, after its own.
    #[props(into)]
    class: Option<String>,
    /// The class of each part, react-day-picker's `rdp-` ones by default.
    #[props(default)]
    class_names: DayPickerClassNames,
    /// Draws the navigation buttons' chevrons, react-day-picker's own by
    /// default.
    chevron: Option<Chevron>,
    /// Draws the frame of each month, react-day-picker's `<div>` by default.
    month_frame: Option<MonthFrame>,
    /// Gives each day's cell a style, none by default.
    day_style: Option<DayStyle>,
    /// Whether a range over a disabled day starts again from the clicked
    /// day.
    #[props(default)]
    exclude_disabled: bool,
    /// Draws the label of each month's caption, react-day-picker's
    /// `<span>` by default.
    caption_label: Option<CaptionLabel>,
    /// Draws the frame of each month's grid, the `<table>` alone by
    /// default.
    month_grid: Option<MonthGrid>,
    /// Draws what each day's button holds, the day's number by default.
    day_button_content: Option<DayButtonContent>,
    /// Draws what each week's number cell holds, the number in two digits
    /// by default.
    week_number_content: Option<WeekNumberContent>,
    /// Shows each month's caption as dropdowns instead of its label.
    caption_dropdowns: Option<CaptionDropdowns>,
) -> Element {
    let page_today = use_today();
    let page_day = page_today();
    let known_today = today.or(page_day);
    let Some(today) = known_today else {
        return rsx! {};
    };
    let settings = Settings {
        mode,
        required,
        selected,
        on_select,
        month,
        default_month,
        on_month_change,
        number_of_months,
        week_starts_on,
        show_outside_days,
        fixed_weeks,
        show_week_number,
        hide_navigation,
        hide_weekdays,
        disable_navigation,
        paged_navigation,
        start_month,
        end_month,
        disabled,
        hidden,
        modifiers,
        modifiers_class_names,
        min,
        max,
        dir,
        class,
        class_names,
        chevron: chevron.unwrap_or(Chevron(default_chevron)),
        month_frame: month_frame.unwrap_or(MonthFrame(default_month_frame)),
        day_style: day_style.unwrap_or(DayStyle(no_day_style)),
        exclude_disabled,
        caption_label: caption_label.unwrap_or(CaptionLabel(default_caption_label)),
        month_grid: month_grid.unwrap_or(MonthGrid(default_month_grid)),
        day_button_content: day_button_content
            .unwrap_or(DayButtonContent(default_day_button_content)),
        week_number_content: week_number_content
            .unwrap_or(WeekNumberContent(default_week_number_content)),
        caption_dropdowns,
    };
    rsx! {
        PickerRoot { settings, today }
    }
}

/// The picker once today is known, with the state react-day-picker keeps.
#[component]
fn PickerRoot(settings: Settings, today: CalendarDate) -> Element {
    let options = settings.options(today);
    let own_selection = use_signal(|| settings.selected.clone());
    let own_month = use_signal(|| initial_month(settings.month, settings.default_month, &options));
    let focused = use_signal(|| None::<CalendarDay>);
    let last_focused = use_signal(|| None::<CalendarDay>);
    let own = own_selection();
    let selection = selection_of(&settings, own);
    let own_first = own_month();
    let first_month = first_month_of(&settings, &options, own_first);
    let months = calendar_months(first_month, &options);
    let focused_day = focused();
    let last = last_focused();
    let tab_stop = focus_target(&months, &options, selection.as_ref(), last);
    let picker = Picker {
        settings: Rc::new(settings),
        options: Rc::new(options),
        selection: Rc::new(selection),
        first_month,
        own_selection,
        own_month,
        focused,
        last_focused,
    };
    let settings = picker.settings.as_ref();
    let own_class = settings.class_of(DayPickerPart::Root);
    let classes = joined_class(&own_class, settings.class.as_ref());
    let mode_text = settings.mode.map(DayPickerMode::as_str);
    let required_text = settings.required.map(bool_text);
    let has_several_months = picker.options.number_of_months > 1;
    let multiple_months = flag(has_several_months);
    let week_numbers = flag(settings.show_week_number);
    let shows_navigation = !settings.hide_navigation;
    let navigation = nav(&picker);
    let drawn_months = months
        .iter()
        .enumerate()
        .map(|(index, month)| month_view(&picker, index, month, focused_day, tab_stop));

    rsx! {
        div {
            class: classes,
            dir: settings.dir.clone(),
            lang: LOCALE_CODE,
            "data-mode": mode_text,
            "data-required": required_text,
            "data-multiple-months": multiple_months,
            "data-week-numbers": week_numbers,
            div { class: settings.class_of(DayPickerPart::Months),
                if shows_navigation {
                    {navigation}
                }
                {drawn_months}
            }
        }
    }
}

fn chevron_view(picker: &Picker, orientation: ChevronOrientation, is_unavailable: bool) -> Element {
    let class = picker.settings.class_of(DayPickerPart::Chevron);
    let props = ChevronProps {
        orientation,
        class,
        disabled: is_unavailable,
    };
    let Chevron(draw) = picker.settings.chevron;
    draw(props)
}

fn nav(picker: &Picker) -> Element {
    let settings = picker.settings.as_ref();
    let previous = previous_month(picker.first_month, &picker.options);
    let next = next_month(picker.first_month, &picker.options);
    let has_no_previous = previous.is_none();
    let has_no_next = next.is_none();
    let previous_chevron = chevron_view(picker, ChevronOrientation::Left, has_no_previous);
    let next_chevron = chevron_view(picker, ChevronOrientation::Right, has_no_next);
    let back_picker = picker.clone();
    let on_picker = picker.clone();
    let go_back = move |_: MouseEvent| {
        let Some(month) = previous else {
            return;
        };
        back_picker.go_to_month(month);
    };
    let go_on = move |_: MouseEvent| {
        let Some(month) = next else {
            return;
        };
        on_picker.go_to_month(month);
    };

    rsx! {
        nav {
            class: settings.class_of(DayPickerPart::Nav),
            "aria-label": LABEL_NAV,
            button {
                r#type: "button",
                class: settings.class_of(DayPickerPart::ButtonPrevious),
                tabindex: out_of_tab_order(has_no_previous),
                "aria-disabled": flag(has_no_previous),
                "aria-label": LABEL_PREVIOUS,
                onclick: go_back,
                {previous_chevron}
            }
            button {
                r#type: "button",
                class: settings.class_of(DayPickerPart::ButtonNext),
                tabindex: out_of_tab_order(has_no_next),
                "aria-disabled": flag(has_no_next),
                "aria-label": LABEL_NEXT,
                onclick: go_on,
                {next_chevron}
            }
        }
    }
}

/// The month's index from 0, as a month dropdown holds it.
fn month_index_of(date: CalendarDate) -> i32 {
    let month_number = date.month() as i32;
    month_number - 1
}

/// The month's control in a dropdown caption: its dropdown, or its name.
fn month_control(
    picker: &Picker,
    display_month: CalendarDate,
    dropdown: Option<Dropdown>,
) -> Element {
    let Some(Dropdown(draw)) = dropdown else {
        let name = format_month_dropdown(display_month);
        return rsx! {
            span { {name} }
        };
    };
    let value = month_index_of(display_month);
    let options = month_options(display_month, &picker.options);
    let change_picker = picker.clone();
    let on_change = EventHandler::new(move |index: i32| {
        let target = with_month_index(display_month, index);
        change_picker.go_to_month(target);
    });
    let props = DropdownProps {
        value,
        options,
        aria_label: LABEL_MONTH_DROPDOWN,
        on_change,
    };
    draw(props)
}

/// The year's control in a dropdown caption: its dropdown, or the year.
fn year_control(
    picker: &Picker,
    display_month: CalendarDate,
    dropdown: Option<Dropdown>,
) -> Element {
    let Some(Dropdown(draw)) = dropdown else {
        let year = format_year_dropdown(display_month);
        return rsx! {
            span { {year} }
        };
    };
    let value = display_month.year();
    let options = year_options(&picker.options);
    let change_picker = picker.clone();
    let on_change = EventHandler::new(move |year: i32| {
        let target = with_year(display_month, year);
        change_picker.go_to_month(target);
    });
    let props = DropdownProps {
        value,
        options,
        aria_label: LABEL_YEAR_DROPDOWN,
        on_change,
    };
    draw(props)
}

/// What a month's caption holds: its label, or its dropdowns, the month's
/// control and the year's, then the caption screen readers follow, hidden.
fn caption_view(picker: &Picker, display_month: CalendarDate) -> Element {
    let settings = picker.settings.as_ref();
    let text = format_caption(display_month);
    let Some(dropdowns) = settings.caption_dropdowns else {
        let props = CaptionLabelProps {
            class: settings.class_of(DayPickerPart::CaptionLabel),
            text,
        };
        let CaptionLabel(draw) = settings.caption_label;
        return draw(props);
    };
    let month_part = month_control(picker, display_month, dropdowns.months);
    let year_part = year_control(picker, display_month, dropdowns.years);
    let children = rsx! {
        {month_part}
        {year_part}
        span {
            role: "status",
            "aria-live": "polite",
            style: CAPTION_STATUS_STYLE,
            {text}
        }
    };
    let props = DropdownNavProps { children };
    let DropdownNav(draw) = dropdowns.nav;
    draw(props)
}

fn month_view(
    picker: &Picker,
    index: usize,
    month: &CalendarMonth,
    focused_day: Option<CalendarDay>,
    tab_stop: Option<CalendarDay>,
) -> Element {
    let settings = picker.settings.as_ref();
    let caption = caption_view(picker, month.date);
    let grid_label = label_grid(month.date);
    let is_multiselectable = settings.mode.is_some_and(DayPickerMode::is_multiselectable);
    let multiselectable_text = bool_text(is_multiselectable);
    let shows_weekdays = !settings.hide_weekdays;
    let weekday_heads = weekdays_view(picker);
    let weeks = month
        .weeks
        .iter()
        .map(|week| week_view(picker, week, focused_day, tab_stop));
    let table = rsx! {
        table {
            role: "grid",
            "aria-multiselectable": multiselectable_text,
            "aria-label": grid_label,
            class: settings.class_of(DayPickerPart::MonthGrid),
            if shows_weekdays {
                {weekday_heads}
            }
            tbody { class: settings.class_of(DayPickerPart::Weeks), {weeks} }
        }
    };
    let grid_props = MonthGridProps { children: table };
    let MonthGrid(draw_grid) = settings.month_grid;
    let grid = draw_grid(grid_props);
    let content = rsx! {
        div { class: settings.class_of(DayPickerPart::MonthCaption), {caption} }
        {grid}
    };
    let props = MonthFrameProps {
        month: month.date,
        display_index: index,
        class: settings.class_of(DayPickerPart::Month),
        children: content,
    };
    let MonthFrame(draw) = settings.month_frame;
    let framed = draw(props);

    rsx! {
        Fragment { key: "{index}", {framed} }
    }
}

fn weekdays_view(picker: &Picker) -> Element {
    let settings = picker.settings.as_ref();
    let shows_numbers = settings.show_week_number;
    let class = settings.class_of(DayPickerPart::Weekday);
    let days = weekdays(&picker.options);
    let heads = days.into_iter().map(|day| weekday_head(day, &class));

    rsx! {
        thead { "aria-hidden": "true",
            tr { class: settings.class_of(DayPickerPart::Weekdays),
                if shows_numbers {
                    th {
                        "aria-label": LABEL_WEEK_NUMBER_HEADER,
                        class: settings.class_of(DayPickerPart::WeekNumberHeader),
                        scope: "col",
                        {WEEK_NUMBER_HEADER_TEXT}
                    }
                }
                {heads}
            }
        }
    }
}

fn weekday_head(day: CalendarDate, class: &str) -> Element {
    let key = day.iso_string();
    let label = label_weekday(day);
    let name = format_weekday_name(day);
    rsx! {
        th {
            key: "{key}",
            "aria-label": label,
            class,
            scope: "col",
            {name}
        }
    }
}

fn week_view(
    picker: &Picker,
    week: &CalendarWeek,
    focused_day: Option<CalendarDay>,
    tab_stop: Option<CalendarDay>,
) -> Element {
    let settings = picker.settings.as_ref();
    let key = week_key(week);
    let number = week.number;
    let shows_numbers = settings.show_week_number;
    let number_label = label_week_number(number);
    let WeekNumberContent(draw_number) = settings.week_number_content;
    let number_content = draw_number(number);
    let days = week
        .days
        .iter()
        .map(|day| day_view(picker, *day, focused_day, tab_stop));

    rsx! {
        tr { key: "{key}", class: settings.class_of(DayPickerPart::Week),
            if shows_numbers {
                th {
                    "aria-label": number_label,
                    class: settings.class_of(DayPickerPart::WeekNumber),
                    scope: "row",
                    role: "rowheader",
                    {number_content}
                }
            }
            {days}
        }
    }
}

fn day_view(
    picker: &Picker,
    day: CalendarDay,
    focused_day: Option<CalendarDay>,
    tab_stop: Option<CalendarDay>,
) -> Element {
    let settings = picker.settings.as_ref();
    let options = picker.options.as_ref();
    let chosen: &Option<DaySelection> = &picker.selection;
    let selection = chosen.as_ref();
    let state = day_state(day, options, selection, focused_day);
    let classes = day_classes(
        &state,
        &settings.class_names,
        &settings.modifiers_class_names,
    );
    let is_interactive = options.is_interactive();
    let is_hidden = state.flags.hidden;
    let has_button = is_interactive && !is_hidden;
    let has_text = !is_interactive && !is_hidden;
    let cell_label = gridcell_label_of(&state, day.date, is_interactive);
    let key = day.key();
    let text = format_day(day.date);
    let content = settings.day_button_content;
    let is_target = tab_stop == Some(day);
    let tab_index = item_tab_index(is_target);
    let is_day_disabled = state.flags.disabled;
    let click_picker = picker.clone();
    let focus_picker = picker.clone();
    let blur_picker = picker.clone();
    let key_picker = picker.clone();
    let DayStyle(draw_style) = settings.day_style;
    let style = draw_style(day.date, selection);

    rsx! {
        td {
            key: "{key}",
            class: classes,
            role: "gridcell",
            "aria-selected": flag(state.selected),
            "aria-label": cell_label,
            "data-day": day.iso_date(),
            "data-month": outside_month_of(day),
            "data-selected": flag(state.selected),
            "data-disabled": flag(state.flags.disabled),
            "data-hidden": flag(state.flags.hidden),
            "data-outside": flag(day.is_outside()),
            "data-focused": flag(state.focused),
            "data-today": flag(state.flags.today),
            style,
            if has_button {
                DayButton {
                    class: settings.class_of(DayPickerPart::DayButton),
                    disabled: state.is_button_disabled(),
                    aria_disabled: state.is_button_aria_disabled(),
                    tab_index,
                    label: state.button_label(day.date),
                    date: day.date,
                    content,
                    focused: state.focused,
                    onclick: move |event| click_picker.click(event, day, is_day_disabled),
                    onfocus: move |_| focus_picker.focus(day),
                    onblur: move |_| blur_picker.blur(),
                    onkeydown: move |event| key_picker.press_key(event),
                }
            }
            if has_text {
                {text}
            }
        }
    }
}

/// A day's button, which focuses itself once it holds the focus, as
/// react-day-picker's `DayButton` does.
#[component]
fn DayButton(
    class: String,
    disabled: bool,
    aria_disabled: bool,
    tab_index: i32,
    label: String,
    date: CalendarDate,
    content: DayButtonContent,
    focused: bool,
    onclick: EventHandler<MouseEvent>,
    onfocus: EventHandler<FocusEvent>,
    onblur: EventHandler<FocusEvent>,
    onkeydown: EventHandler<KeyboardEvent>,
) -> Element {
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&focused,), move |(focused,)| {
        let mounted = element();
        if !focused {
            return;
        }
        let Some(mounted) = mounted else {
            return;
        };
        spawn(async move {
            let _ = mounted.set_focus(true).await;
        });
    });
    use_effect(follow);
    let DayButtonContent(draw) = content;
    let inside = draw(date);

    rsx! {
        button {
            class,
            r#type: "button",
            disabled,
            "aria-disabled": flag(aria_disabled),
            tabindex: tab_index,
            "aria-label": label,
            onclick: move |event| onclick.call(event),
            onblur: move |event| onblur.call(event),
            onfocus: move |event| onfocus.call(event),
            onkeydown: move |event| onkeydown.call(event),
            onmounted: move |event| element.set(Some(event.data())),
            {inside}
        }
    }
}

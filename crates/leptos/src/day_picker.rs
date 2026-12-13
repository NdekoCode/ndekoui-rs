//! The headless calendar: react-day-picker's `DayPicker`, for Leptos. It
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
//! use leptos::prelude::*;
//! use ndekoui_leptos::day_picker::{DayPicker, DayPickerMode, DaySelection};
//!
//! let day = RwSignal::new(DaySelection::Single(None));
//! view! {
//!     <DayPicker
//!         mode=DayPickerMode::Single
//!         selected=day
//!         on_select=move |next| day.set(next)
//!     />
//! }
//! ```

use std::sync::Arc;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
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
/// `components.Chevron` does.
pub type Chevron = fn(ChevronProps) -> AnyView;

fn points_of(orientation: ChevronOrientation) -> &'static str {
    match orientation {
        ChevronOrientation::Left => LEFT_POINTS,
        ChevronOrientation::Right => RIGHT_POINTS,
    }
}

/// react-day-picker's own chevron: a filled arrow head.
pub fn default_chevron(props: ChevronProps) -> AnyView {
    let points = points_of(props.orientation);
    view! {
        <svg class=props.class width=CHEVRON_SIZE height=CHEVRON_SIZE viewBox=CHEVRON_VIEW_BOX>
            <polygon points=points />
        </svg>
    }
    .into_any()
}

/// What the picker hands the frame of a month, as react-day-picker hands
/// its `Month` component.
pub struct MonthFrameProps {
    /// The first day of the month on show.
    pub month: Signal<CalendarDate>,
    /// The month's place among the months on show, from 0.
    pub display_index: usize,
    /// The class of `month` in the picker's class names.
    pub class: Signal<String>,
    /// Draws the month's caption and grid.
    pub children: ChildrenFn,
}

/// Draws the frame of a month around its caption and grid, as
/// react-day-picker's `components.Month` does.
pub type MonthFrame = fn(MonthFrameProps) -> AnyView;

/// react-day-picker's own frame: a `<div>` with the month's class.
pub fn default_month_frame(props: MonthFrameProps) -> AnyView {
    let children = props.children;
    view! { <div class=props.class>{children()}</div> }.into_any()
}

/// Gives the style of a day's cell from its date and the selection on
/// show, as a react-day-picker `components.Day` that sets `style` does.
pub type DayStyle = fn(CalendarDate, Option<&DaySelection>) -> Option<String>;

/// react-day-picker's own cells, which have no style.
fn no_day_style(_day: CalendarDate, _selected: Option<&DaySelection>) -> Option<String> {
    None
}

/// What the picker hands the label of a month's caption, as
/// react-day-picker hands its `CaptionLabel` component.
pub struct CaptionLabelProps {
    /// The class of `caption_label` in the picker's class names.
    pub class: Signal<String>,
    /// The month's caption: `November 2026`.
    pub text: Signal<String>,
}

/// Draws the label of a month's caption, as react-day-picker's
/// `components.CaptionLabel` does.
pub type CaptionLabel = fn(CaptionLabelProps) -> AnyView;

/// react-day-picker's own label: a `<span>` screen readers follow.
pub fn default_caption_label(props: CaptionLabelProps) -> AnyView {
    view! {
        <span class=props.class role="status" aria-live="polite">
            {props.text}
        </span>
    }
    .into_any()
}

/// What the picker hands the frame of a month's grid, as react-day-picker
/// hands its `MonthGrid` component.
pub struct MonthGridProps {
    /// Draws the month's `<table>`.
    pub children: ChildrenFn,
}

/// Draws the frame of a month's grid around its `<table>`, as
/// react-day-picker's `components.MonthGrid` does.
pub type MonthGrid = fn(MonthGridProps) -> AnyView;

/// react-day-picker's own grid: the `<table>` alone.
pub fn default_month_grid(props: MonthGridProps) -> AnyView {
    let children = props.children;
    children()
}

/// Draws what a day's button holds from its date, as a react-day-picker
/// `components.DayButton` that hands its own children to `DayButton` does.
pub type DayButtonContent = fn(CalendarDate) -> AnyView;

/// react-day-picker's own button content: the day's number.
pub fn default_day_button_content(date: CalendarDate) -> AnyView {
    format_day(date).into_any()
}

/// Draws what a week's number cell holds from the week's number, as a
/// react-day-picker `components.WeekNumber` that keeps the cell's props
/// does.
pub type WeekNumberContent = fn(u32) -> AnyView;

/// react-day-picker's own content: the number in two digits.
pub fn default_week_number_content(number: u32) -> AnyView {
    format_week_number(number).into_any()
}

/// What the picker hands a caption's month or year dropdown, as
/// react-day-picker hands its `MonthsDropdown` and `YearsDropdown`.
pub struct DropdownProps {
    /// The month's index from 0, or the year, on show.
    pub value: Signal<i32>,
    /// The choices.
    pub options: Signal<Vec<DropdownOption>>,
    /// The dropdown's label: `Choose the Month` or `Choose the Year`.
    pub aria_label: &'static str,
    /// Shows the month or the year chosen.
    pub on_change: Callback<i32>,
}

/// Draws a caption's month or year dropdown.
pub type Dropdown = fn(DropdownProps) -> AnyView;

/// What the picker hands the box of a caption's dropdowns, as
/// react-day-picker hands its `DropdownNav`.
pub struct DropdownNavProps {
    /// The month's control, the year's and the caption screen readers
    /// follow.
    pub children: ChildrenFn,
}

/// Draws the box of a caption's dropdowns.
pub type DropdownNav = fn(DropdownNavProps) -> AnyView;

/// A caption that reads as dropdowns, as react-day-picker's
/// `captionLayout` draws it: `dropdown` with both, `dropdown-months` with
/// `months` alone, `dropdown-years` with `years` alone. A control left out
/// shows its month or year as text.
#[derive(Clone, Copy)]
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

/// The props that shape the picker, gathered so its parts can copy them.
#[derive(Clone, Copy)]
struct Settings {
    mode: MaybeProp<DayPickerMode>,
    required: MaybeProp<bool>,
    selected: MaybeProp<DaySelection>,
    on_select: Option<Callback<DaySelection>>,
    month: MaybeProp<CalendarDate>,
    default_month: MaybeProp<CalendarDate>,
    on_month_change: Option<Callback<CalendarDate>>,
    number_of_months: MaybeProp<u32>,
    week_starts_on: MaybeProp<WeekdayIndex>,
    show_outside_days: Signal<bool>,
    fixed_weeks: Signal<bool>,
    show_week_number: Signal<bool>,
    hide_navigation: Signal<bool>,
    hide_weekdays: Signal<bool>,
    disable_navigation: Signal<bool>,
    paged_navigation: Signal<bool>,
    start_month: MaybeProp<CalendarDate>,
    end_month: MaybeProp<CalendarDate>,
    disabled: Signal<Vec<Matcher>>,
    hidden: Signal<Vec<Matcher>>,
    modifiers: Signal<Vec<CustomModifier>>,
    modifiers_class_names: Signal<Vec<(String, String)>>,
    min: Signal<u32>,
    max: Signal<u32>,
    dir: MaybeProp<String>,
    class: MaybeProp<String>,
    class_names: Signal<DayPickerClassNames>,
    chevron: Chevron,
    month_frame: MonthFrame,
    day_style: DayStyle,
    exclude_disabled: Signal<bool>,
    caption_label: CaptionLabel,
    month_grid: MonthGrid,
    day_button_content: DayButtonContent,
    week_number_content: WeekNumberContent,
    caption_dropdowns: Option<CaptionDropdowns>,
}

impl Settings {
    /// The options the core computes with, from the props and today.
    fn options(&self, today: CalendarDate) -> DayPickerOptions {
        let dir = self.dir.get();
        let is_rtl = dir.as_deref() == Some(RTL);
        let number_of_months = self.number_of_months.get();
        let week_starts_on = self.week_starts_on.get();
        DayPickerOptions {
            mode: self.mode.get(),
            required: self.required.get(),
            today,
            week_starts_on: week_starts_on.unwrap_or(SUNDAY),
            number_of_months: number_of_months.unwrap_or(DEFAULT_NUMBER_OF_MONTHS),
            show_outside_days: self.show_outside_days.get(),
            fixed_weeks: self.fixed_weeks.get(),
            show_week_number: self.show_week_number.get(),
            disabled: self.disabled.get(),
            hidden: self.hidden.get(),
            modifiers: self.modifiers.get(),
            start_month: self.start_month.get(),
            end_month: self.end_month.get(),
            disable_navigation: self.disable_navigation.get(),
            paged_navigation: self.paged_navigation.get(),
            min: self.min.get(),
            max: self.max.get(),
            is_rtl,
            exclude_disabled: self.exclude_disabled.get(),
            has_year_dropdown: has_year_dropdown(self.caption_dropdowns),
        }
    }

    /// The class the caller gives `part`.
    fn class_of(&self, part: DayPickerPart) -> String {
        self.class_names.with(|names| names.get(part).to_string())
    }
}

/// The day react-day-picker's state starts from before today is known; the
/// picker draws nothing until then.
fn placeholder_day() -> CalendarDate {
    CalendarDate::from_days_since_epoch(0)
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
fn joined_class(own: &str, caller: Option<String>) -> String {
    let mut parts = Vec::new();
    let has_own = !own.is_empty();
    if has_own {
        parts.push(own.to_string());
    }
    let caller = caller.unwrap_or_default();
    let has_caller = !caller.is_empty();
    if has_caller {
        parts.push(caller);
    }
    parts.join(" ")
}

/// The selection on show: the caller's when it listens to `on_select`, the
/// picker's own otherwise, and none without a mode.
fn selection_of(
    settings: Settings,
    own_selection: RwSignal<Option<DaySelection>>,
) -> Option<DaySelection> {
    let has_mode = settings.mode.with(Option::is_some);
    if !has_mode {
        return None;
    }
    let is_held_by_caller = settings.on_select.is_some();
    if is_held_by_caller {
        return settings.selected.get();
    }
    own_selection.get()
}

/// The first month on show: the caller's `month`, kept within the months
/// the picker may show, or the picker's own.
fn first_month_of(
    settings: Settings,
    options: Memo<DayPickerOptions>,
    own_month: RwSignal<CalendarDate>,
) -> CalendarDate {
    let asked = settings.month.get();
    let Some(asked) = asked else {
        return own_month.get();
    };
    options.with(|options| initial_month(Some(asked), None, options))
}

/// What a day's cell holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DayContent {
    /// A button: the picker has a mode.
    Button,
    /// The day's number alone.
    Text,
    /// Nothing: the day is hidden.
    Nothing,
}

fn content_of(state: &DayState, is_interactive: bool) -> DayContent {
    let is_hidden = state.flags.hidden;
    if is_hidden {
        return DayContent::Nothing;
    }
    if is_interactive {
        return DayContent::Button;
    }
    DayContent::Text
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

/// The picker's state, which every part reads.
#[derive(Clone, Copy)]
struct Picker {
    settings: Settings,
    options: Memo<DayPickerOptions>,
    own_selection: RwSignal<Option<DaySelection>>,
    selection: Memo<Option<DaySelection>>,
    own_month: RwSignal<CalendarDate>,
    first_month: Memo<CalendarDate>,
    months: Memo<Vec<CalendarMonth>>,
    focused: RwSignal<Option<CalendarDay>>,
    last_focused: RwSignal<Option<CalendarDay>>,
    focus_target: Memo<Option<CalendarDay>>,
    /// The day button whose blur waits to be settled.
    held_blur: StoredValue<Option<web_sys::Element>, LocalStorage>,
}

impl Picker {
    fn new(settings: Settings, today: Signal<CalendarDate>) -> Self {
        let options = Memo::new(move |_| {
            let today = today.get();
            settings.options(today)
        });
        let initial_selection = settings.selected.get_untracked();
        let own_selection = RwSignal::new(initial_selection);
        let selection = Memo::new(move |_| selection_of(settings, own_selection));
        let asked_month = settings.month.get_untracked();
        let default_month = settings.default_month.get_untracked();
        let opening_month =
            options.with_untracked(|options| initial_month(asked_month, default_month, options));
        let own_month = RwSignal::new(opening_month);
        let first_month = Memo::new(move |_| first_month_of(settings, options, own_month));
        let months = Memo::new(move |_| {
            let first = first_month.get();
            options.with(|options| calendar_months(first, options))
        });
        let focused = RwSignal::new(None);
        let last_focused = RwSignal::new(None);
        let tab_stop = Memo::new(move |_| {
            let last = last_focused.get();
            months.with(|months| {
                options.with(|options| {
                    selection.with(|chosen| focus_target(months, options, chosen.as_ref(), last))
                })
            })
        });
        Self {
            settings,
            options,
            own_selection,
            selection,
            own_month,
            first_month,
            months,
            focused,
            last_focused,
            focus_target: tab_stop,
            held_blur: StoredValue::new_local(None),
        }
    }

    /// Everything `day` is now.
    fn state_of(self, day: CalendarDay) -> DayState {
        let focused = self.focused.get();
        self.selection.with(|chosen| {
            self.options
                .with(|options| day_state(day, options, chosen.as_ref(), focused))
        })
    }

    /// Shows `date`'s month first, kept within the months the picker may
    /// show, as `goToMonth` does.
    fn go_to_month(self, date: CalendarDate) {
        let month = self
            .options
            .with_untracked(|options| month_to_show(date, options));
        let Some(month) = month else {
            return;
        };
        self.own_month.set(month);
        if let Some(handler) = self.settings.on_month_change {
            handler.run(month);
        }
    }

    /// Selects `date` in the picker's mode, as a click does.
    fn select(self, date: CalendarDate) {
        let mode = self.settings.mode.get_untracked();
        let Some(mode) = mode else {
            return;
        };
        let current = self.selection.get_untracked();
        let current = current.unwrap_or_else(|| DaySelection::empty(mode));
        let next = self
            .options
            .with_untracked(|options| current.select(date, options));
        let Some(next) = next else {
            return;
        };
        self.own_selection.set(Some(next.clone()));
        if let Some(handler) = self.settings.on_select {
            handler.run(next);
        }
    }

    /// The focus left the days: the day it leaves takes the tab stop.
    fn blur(self) {
        let focused = self.focused.get_untracked();
        self.last_focused.set(focused);
        self.focused.set(None);
    }

    /// A day's button lost the focus. Browsers also blur a focused button
    /// that a render takes off the page, and React drops that blur, so the
    /// day the keys reached keeps the focus when the months turn. The blur
    /// waits until the render is over to see whether the button stayed.
    fn hold_blur(self, button: web_sys::Element) {
        self.held_blur.set_value(Some(button));
        queue_microtask(move || self.settle_blur());
    }

    /// Settles a held blur: the focus left the days, unless the button
    /// that lost it left the page.
    fn settle_blur(self) {
        let held = self.held_blur.try_update_value(Option::take);
        let Some(Some(button)) = held else {
            return;
        };
        let is_on_page = button.is_connected();
        if is_on_page {
            self.blur();
        }
    }

    /// A day's button took the focus, after any blur it follows.
    fn focus(self, day: CalendarDay) {
        self.settle_blur();
        self.focused.set(Some(day));
    }

    /// Moves the focus as a key asks, turning the months when the day it
    /// reaches is not on show.
    fn press_key(self, event: ev::KeyboardEvent) {
        let key = event.key();
        let shift = event.shift_key();
        let is_rtl = self.options.with_untracked(|options| options.is_rtl);
        let focus_move = focus_move_of(&key, shift, is_rtl);
        let Some(focus_move) = focus_move else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        let current = self.focused.get_untracked();
        let Some(current) = current else {
            return;
        };
        let first_month = self.first_month.get_untracked();
        let step = self
            .options
            .with_untracked(|options| step_focus(focus_move, current, first_month, options));
        let Some(step) = step else {
            return;
        };
        if let Some(month) = step.month {
            self.go_to_month(month);
        }
        self.focused.set(Some(step.day));
    }
}

/// react-day-picker's `DayPicker`: the months, their weeks and their days,
/// with a navigation bar, in a `<div>` whose `lang` is `en-US`.
///
/// Without `on_select`, the picker holds its own selection, starting from
/// `selected`; with it, it shows `selected` and hands each new selection to
/// `on_select`, as react-day-picker does. The same goes for `month` and
/// `on_month_change`. Today is the page's, read once mounted, unless
/// `today` gives it: until then the picker draws nothing, so the server's
/// render and the page's agree.
#[component]
pub fn DayPicker(
    /// How a click selects: one day, several or a range. Without a mode the
    /// days take no clicks.
    #[prop(into, optional)]
    mode: MaybeProp<DayPickerMode>,
    /// Whether a click may leave nothing selected. Left out, the root has
    /// no `data-required`.
    #[prop(into, optional)]
    required: MaybeProp<bool>,
    /// The selection on show, or the first one when the picker holds it.
    #[prop(into, optional)]
    selected: MaybeProp<DaySelection>,
    /// Runs with each new selection; the caller then holds it.
    #[prop(into, optional)]
    on_select: Option<Callback<DaySelection>>,
    /// Today, the page's when left out.
    #[prop(into, optional)]
    today: MaybeProp<CalendarDate>,
    /// The first month on show, when the caller holds it.
    #[prop(into, optional)]
    month: MaybeProp<CalendarDate>,
    /// The first month on show at first, when the picker holds it.
    #[prop(into, optional)]
    default_month: MaybeProp<CalendarDate>,
    /// Runs with the first month on show each time it changes.
    #[prop(into, optional)]
    on_month_change: Option<Callback<CalendarDate>>,
    /// How many months show side by side, 1 by default.
    #[prop(into, optional)]
    number_of_months: MaybeProp<u32>,
    /// The first day of the week, Sunday (0) by default.
    #[prop(into, optional)]
    week_starts_on: MaybeProp<WeekdayIndex>,
    /// Whether the days of the months around fill the first and last weeks.
    #[prop(into, optional)]
    show_outside_days: Signal<bool>,
    /// Whether every month shows six weeks.
    #[prop(into, optional)]
    fixed_weeks: Signal<bool>,
    /// Whether a column shows the weeks' numbers.
    #[prop(into, optional)]
    show_week_number: Signal<bool>,
    /// Whether the navigation bar is left out.
    #[prop(into, optional)]
    hide_navigation: Signal<bool>,
    /// Whether the weekdays' heads are left out.
    #[prop(into, optional)]
    hide_weekdays: Signal<bool>,
    /// Whether the months stay as they are.
    #[prop(into, optional)]
    disable_navigation: Signal<bool>,
    /// Whether the navigation buttons move by `number_of_months`.
    #[prop(into, optional)]
    paged_navigation: Signal<bool>,
    /// The first month the picker may show.
    #[prop(into, optional)]
    start_month: MaybeProp<CalendarDate>,
    /// The last month the picker may show.
    #[prop(into, optional)]
    end_month: MaybeProp<CalendarDate>,
    /// The days that take no clicks.
    #[prop(into, optional)]
    disabled: Signal<Vec<Matcher>>,
    /// The days left out of the grid.
    #[prop(into, optional)]
    hidden: Signal<Vec<Matcher>>,
    /// The caller's modifiers, whose names become classes of their days.
    #[prop(into, optional)]
    modifiers: Signal<Vec<CustomModifier>>,
    /// The class of each modifier, by name, over the picker's own.
    #[prop(into, optional)]
    modifiers_class_names: Signal<Vec<(String, String)>>,
    /// The fewest days a range spans or a multiple selection holds.
    #[prop(into, optional)]
    min: Signal<u32>,
    /// The most days a range spans or a multiple selection holds, none when
    /// 0.
    #[prop(into, optional)]
    max: Signal<u32>,
    /// `dir`: with `rtl`, the left and right arrows swap.
    #[prop(into, optional)]
    dir: MaybeProp<String>,
    /// The root's classes, after its own.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The class of each part, react-day-picker's `rdp-` ones by default.
    #[prop(into, optional)]
    class_names: Signal<DayPickerClassNames>,
    /// Draws the navigation buttons' chevrons, react-day-picker's own by
    /// default.
    #[prop(optional)]
    chevron: Option<Chevron>,
    /// Draws the frame of each month, react-day-picker's `<div>` by default.
    #[prop(optional)]
    month_frame: Option<MonthFrame>,
    /// Gives each day's cell a style, none by default.
    #[prop(optional)]
    day_style: Option<DayStyle>,
    /// Whether a range over a disabled day starts again from the clicked
    /// day.
    #[prop(into, optional)]
    exclude_disabled: Signal<bool>,
    /// Draws the label of each month's caption, react-day-picker's
    /// `<span>` by default.
    #[prop(optional)]
    caption_label: Option<CaptionLabel>,
    /// Draws the frame of each month's grid, the `<table>` alone by
    /// default.
    #[prop(optional)]
    month_grid: Option<MonthGrid>,
    /// Draws what each day's button holds, the day's number by default.
    #[prop(optional)]
    day_button_content: Option<DayButtonContent>,
    /// Draws what each week's number cell holds, the number in two digits
    /// by default.
    #[prop(optional)]
    week_number_content: Option<WeekNumberContent>,
    /// Shows each month's caption as dropdowns instead of its label.
    #[prop(optional)]
    caption_dropdowns: Option<CaptionDropdowns>,
) -> impl IntoView {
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
        chevron: chevron.unwrap_or(default_chevron),
        month_frame: month_frame.unwrap_or(default_month_frame),
        day_style: day_style.unwrap_or(no_day_style),
        exclude_disabled,
        caption_label: caption_label.unwrap_or(default_caption_label),
        month_grid: month_grid.unwrap_or(default_month_grid),
        day_button_content: day_button_content.unwrap_or(default_day_button_content),
        week_number_content: week_number_content.unwrap_or(default_week_number_content),
        caption_dropdowns,
    };
    let page_today = use_today();
    let known_today = Memo::new(move |_| {
        let given = today.get();
        given.or_else(|| page_today.get())
    });
    let is_known = Memo::new(move |_| known_today.with(Option::is_some));
    let shown_today = Signal::derive(move || {
        let known = known_today.get();
        known.unwrap_or_else(placeholder_day)
    });
    move || {
        let ready = is_known.get();
        if !ready {
            return None;
        }
        let picker = Picker::new(settings, shown_today);
        Some(root(picker))
    }
}

fn root(picker: Picker) -> impl IntoView {
    let settings = picker.settings;
    let classes = move || {
        let own = settings.class_of(DayPickerPart::Root);
        let caller = settings.class.get();
        joined_class(&own, caller)
    };
    let mode_text = move || {
        let mode = settings.mode.get();
        mode.map(DayPickerMode::as_str)
    };
    let required_text = move || {
        let required = settings.required.get();
        required.map(bool_text)
    };
    let multiple_months = move || {
        let count = picker.options.with(|options| options.number_of_months);
        let has_several = count > 1;
        flag(has_several)
    };
    let week_numbers = move || {
        let shows_numbers = settings.show_week_number.get();
        flag(shows_numbers)
    };
    let navigation = move || {
        let is_hidden = settings.hide_navigation.get();
        if is_hidden {
            return None;
        }
        Some(nav(picker))
    };
    let month_indexes = move || {
        let count = picker.months.with(Vec::len);
        0..count
    };

    view! {
        <div
            class=classes
            dir=move || settings.dir.get()
            lang=LOCALE_CODE
            data-mode=mode_text
            data-required=required_text
            data-multiple-months=multiple_months
            data-week-numbers=week_numbers
        >
            <div class=move || settings.class_of(DayPickerPart::Months)>
                {navigation}
                <For
                    each=month_indexes
                    key=|index| *index
                    children=move |index| month_view(picker, index)
                />
            </div>
        </div>
    }
}

fn chevron_view(picker: Picker, orientation: ChevronOrientation, is_unavailable: bool) -> AnyView {
    let class = picker.settings.class_of(DayPickerPart::Chevron);
    let props = ChevronProps {
        orientation,
        class,
        disabled: is_unavailable,
    };
    let draw = picker.settings.chevron;
    draw(props)
}

fn nav(picker: Picker) -> impl IntoView {
    let settings = picker.settings;
    let previous = Memo::new(move |_| {
        let first = picker.first_month.get();
        picker
            .options
            .with(|options| previous_month(first, options))
    });
    let next = Memo::new(move |_| {
        let first = picker.first_month.get();
        picker.options.with(|options| next_month(first, options))
    });
    let has_no_previous = move || previous.with(Option::is_none);
    let has_no_next = move || next.with(Option::is_none);
    let go_back = move |_: ev::MouseEvent| {
        let month = previous.get_untracked();
        let Some(month) = month else {
            return;
        };
        picker.go_to_month(month);
    };
    let go_on = move |_: ev::MouseEvent| {
        let month = next.get_untracked();
        let Some(month) = month else {
            return;
        };
        picker.go_to_month(month);
    };

    view! {
        <nav class=move || settings.class_of(DayPickerPart::Nav) aria-label=LABEL_NAV>
            <button
                type="button"
                class=move || settings.class_of(DayPickerPart::ButtonPrevious)
                tabindex=move || out_of_tab_order(has_no_previous())
                aria-disabled=move || flag(has_no_previous())
                aria-label=LABEL_PREVIOUS
                on:click=go_back
            >
                {move || chevron_view(picker, ChevronOrientation::Left, has_no_previous())}
            </button>
            <button
                type="button"
                class=move || settings.class_of(DayPickerPart::ButtonNext)
                tabindex=move || out_of_tab_order(has_no_next())
                aria-disabled=move || flag(has_no_next())
                aria-label=LABEL_NEXT
                on:click=go_on
            >
                {move || chevron_view(picker, ChevronOrientation::Right, has_no_next())}
            </button>
        </nav>
    }
}

fn weeks_of(month: &Option<CalendarMonth>) -> Vec<CalendarWeek> {
    let Some(month) = month else {
        return Vec::new();
    };
    month.weeks.clone()
}

/// A week's key: its number, as react-day-picker keys its rows, with its
/// first day, since the same week shows other days in another month.
fn week_key(week: &CalendarWeek) -> (u32, String) {
    let first = week.days.first();
    let first_key = first.map(|day| day.key());
    (week.number, first_key.unwrap_or_default())
}

/// The month at `index`, in the frame the picker draws it in.
fn month_view(picker: Picker, index: usize) -> AnyView {
    let settings = picker.settings;
    let month = Memo::new(move |_| picker.months.with(|months| months.get(index).cloned()));
    let frame_month = Signal::derive(move || {
        let date = month.with(|month| month.as_ref().map(|month| month.date));
        date.unwrap_or_else(placeholder_day)
    });
    let class = Signal::derive(move || settings.class_of(DayPickerPart::Month));
    let children: ChildrenFn = Arc::new(move || month_content(picker, month).into_any());
    let props = MonthFrameProps {
        month: frame_month,
        display_index: index,
        class,
        children,
    };
    let draw = settings.month_frame;
    draw(props)
}

/// The first day of the month on show, the placeholder until there is one.
fn display_month_of(month: Memo<Option<CalendarMonth>>) -> CalendarDate {
    let date = month.with(|month| month.as_ref().map(|month| month.date));
    date.unwrap_or_else(placeholder_day)
}

/// The month's index from 0, as a month dropdown holds it.
fn month_index_of(date: CalendarDate) -> i32 {
    let month_number = date.month() as i32;
    month_number - 1
}

/// The month's control in a dropdown caption: its dropdown, or its name.
fn month_control(
    picker: Picker,
    display_month: Signal<CalendarDate>,
    dropdown: Option<Dropdown>,
) -> AnyView {
    let Some(draw) = dropdown else {
        let name = move || {
            let date = display_month.get();
            format_month_dropdown(date)
        };
        return view! { <span>{name}</span> }.into_any();
    };
    let value = Signal::derive(move || {
        let date = display_month.get();
        month_index_of(date)
    });
    let options = Signal::derive(move || {
        let date = display_month.get();
        picker.options.with(|options| month_options(date, options))
    });
    let on_change = Callback::new(move |index: i32| {
        let date = display_month.get_untracked();
        let target = with_month_index(date, index);
        picker.go_to_month(target);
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
    picker: Picker,
    display_month: Signal<CalendarDate>,
    dropdown: Option<Dropdown>,
) -> AnyView {
    let Some(draw) = dropdown else {
        let year = move || {
            let date = display_month.get();
            format_year_dropdown(date)
        };
        return view! { <span>{year}</span> }.into_any();
    };
    let value = Signal::derive(move || {
        let date = display_month.get();
        date.year()
    });
    let options = Signal::derive(move || picker.options.with(year_options));
    let on_change = Callback::new(move |year: i32| {
        let date = display_month.get_untracked();
        let target = with_year(date, year);
        picker.go_to_month(target);
    });
    let props = DropdownProps {
        value,
        options,
        aria_label: LABEL_YEAR_DROPDOWN,
        on_change,
    };
    draw(props)
}

/// A caption that reads as dropdowns: the month's control and the year's,
/// then the caption screen readers follow, hidden.
fn dropdown_caption(
    picker: Picker,
    month: Memo<Option<CalendarMonth>>,
    dropdowns: CaptionDropdowns,
    text: Signal<String>,
) -> AnyView {
    let display_month = Signal::derive(move || display_month_of(month));
    let children: ChildrenFn = Arc::new(move || {
        let month_part = month_control(picker, display_month, dropdowns.months);
        let year_part = year_control(picker, display_month, dropdowns.years);
        view! {
            {month_part}
            {year_part}
            <span role="status" aria-live="polite" style=CAPTION_STATUS_STYLE>
                {text}
            </span>
        }
        .into_any()
    });
    let props = DropdownNavProps { children };
    let draw = dropdowns.nav;
    draw(props)
}

/// What a month's caption holds: its label, or its dropdowns.
fn caption_view(picker: Picker, month: Memo<Option<CalendarMonth>>) -> AnyView {
    let settings = picker.settings;
    let text = Signal::derive(move || {
        let date = display_month_of(month);
        format_caption(date)
    });
    if let Some(dropdowns) = settings.caption_dropdowns {
        return dropdown_caption(picker, month, dropdowns, text);
    }
    let class = Signal::derive(move || settings.class_of(DayPickerPart::CaptionLabel));
    let props = CaptionLabelProps { class, text };
    let draw = settings.caption_label;
    draw(props)
}

/// A month's caption and grid.
fn month_content(picker: Picker, month: Memo<Option<CalendarMonth>>) -> impl IntoView {
    let settings = picker.settings;
    let table: ChildrenFn = Arc::new(move || month_table(picker, month).into_any());
    let props = MonthGridProps { children: table };
    let draw_grid = settings.month_grid;
    let grid = draw_grid(props);

    view! {
        <div class=move || settings.class_of(DayPickerPart::MonthCaption)>
            {caption_view(picker, month)}
        </div>
        {grid}
    }
}

/// A month's `<table>`: the weekday heads and the weeks.
fn month_table(picker: Picker, month: Memo<Option<CalendarMonth>>) -> impl IntoView {
    let settings = picker.settings;
    let month_date = move || month.with(|month| month.as_ref().map(|month| month.date));
    let grid_label = move || {
        let date = month_date();
        date.map(label_grid)
    };
    let is_multiselectable = move || {
        let mode = settings.mode.get();
        let is_multiselectable = mode.is_some_and(DayPickerMode::is_multiselectable);
        bool_text(is_multiselectable)
    };
    let weekday_heads = move || {
        let is_hidden = settings.hide_weekdays.get();
        if is_hidden {
            return None;
        }
        Some(weekdays_view(picker))
    };

    view! {
        <table
            role="grid"
            aria-multiselectable=is_multiselectable
            aria-label=grid_label
            class=move || settings.class_of(DayPickerPart::MonthGrid)
        >
            {weekday_heads}
            <tbody class=move || settings.class_of(DayPickerPart::Weeks)>
                <For
                    each=move || month.with(weeks_of)
                    key=week_key
                    children=move |week| week_view(picker, week)
                />
            </tbody>
        </table>
    }
}

fn weekdays_view(picker: Picker) -> impl IntoView {
    let settings = picker.settings;
    let week_number_head = move || {
        let shows_numbers = settings.show_week_number.get();
        if !shows_numbers {
            return None;
        }
        let head = view! {
            <th
                aria-label=LABEL_WEEK_NUMBER_HEADER
                class=move || settings.class_of(DayPickerPart::WeekNumberHeader)
                scope="col"
            >
                {WEEK_NUMBER_HEADER_TEXT}
            </th>
        };
        Some(head)
    };
    let heads = move || {
        let days = picker.options.with(weekdays);
        let class = settings.class_of(DayPickerPart::Weekday);
        days.into_iter()
            .map(|day| weekday_head(day, class.clone()))
            .collect_view()
    };

    view! {
        <thead aria-hidden="true">
            <tr class=move || settings.class_of(DayPickerPart::Weekdays)>{week_number_head} {heads}</tr>
        </thead>
    }
}

fn weekday_head(day: CalendarDate, class: String) -> impl IntoView {
    view! {
        <th aria-label=label_weekday(day) class=class scope="col">
            {format_weekday_name(day)}
        </th>
    }
}

fn week_view(picker: Picker, week: CalendarWeek) -> impl IntoView {
    let settings = picker.settings;
    let number = week.number;
    let draw_number = settings.week_number_content;
    let number_cell = move || {
        let shows_numbers = settings.show_week_number.get();
        if !shows_numbers {
            return None;
        }
        let cell = view! {
            <th
                aria-label=label_week_number(number)
                class=move || settings.class_of(DayPickerPart::WeekNumber)
                scope="row"
                role="rowheader"
            >
                {draw_number(number)}
            </th>
        };
        Some(cell)
    };
    let days = week
        .days
        .into_iter()
        .map(|day| day_view(picker, day))
        .collect_view();

    view! { <tr class=move || settings.class_of(DayPickerPart::Week)>{number_cell} {days}</tr> }
}

fn day_view(picker: Picker, day: CalendarDay) -> impl IntoView {
    let settings = picker.settings;
    let date = day.date;
    let state = Memo::new(move |_| picker.state_of(day));
    let is_interactive = move || picker.options.with(DayPickerOptions::is_interactive);
    let content = Memo::new(move |_| {
        let interactive = is_interactive();
        state.with(|state| content_of(state, interactive))
    });
    let classes = move || {
        state.with(|state| {
            settings.class_names.with(|names| {
                settings
                    .modifiers_class_names
                    .with(|by_name| day_classes(state, names, by_name))
            })
        })
    };
    let cell_label = move || {
        let interactive = is_interactive();
        state.with(|state| gridcell_label_of(state, date, interactive))
    };
    let selected = move || state.with(|state| flag(state.selected));
    let disabled = move || state.with(|state| flag(state.flags.disabled));
    let hidden = move || state.with(|state| flag(state.flags.hidden));
    let outside = flag(day.is_outside());
    let focused = move || state.with(|state| flag(state.focused));
    let today = move || state.with(|state| flag(state.flags.today));
    let style = move || {
        let draw = settings.day_style;
        picker.selection.with(|chosen| draw(date, chosen.as_ref()))
    };
    let inside = move || {
        let kind = content.get();
        match kind {
            DayContent::Button => Some(day_button(picker, day, state).into_any()),
            DayContent::Text => Some(format_day(date).into_any()),
            DayContent::Nothing => None,
        }
    };

    view! {
        <td
            class=classes
            role="gridcell"
            aria-selected=selected
            aria-label=cell_label
            data-day=day.iso_date()
            data-month=outside_month_of(day)
            data-selected=selected
            data-disabled=disabled
            data-hidden=hidden
            data-outside=outside
            data-focused=focused
            data-today=today
            style=style
        >
            {inside}
        </td>
    }
}

fn day_button(picker: Picker, day: CalendarDay, state: Memo<DayState>) -> impl IntoView {
    let settings = picker.settings;
    let date = day.date;
    let draw_content = settings.day_button_content;
    let button = NodeRef::<html::Button>::new();
    let is_focused = Memo::new(move |_| state.with(|state| state.focused));
    // react-day-picker's DayButton focuses itself once it holds the focus.
    Effect::new(move |_| {
        let should_focus = is_focused.get();
        if !should_focus {
            return;
        }
        let Some(element) = button.get() else {
            return;
        };
        let _ = element.focus();
    });
    let is_focus_target = Memo::new(move |_| {
        let target = picker.focus_target.get();
        target == Some(day)
    });
    let tab_index = move || {
        let is_target = is_focus_target.get();
        item_tab_index(is_target)
    };
    let is_disabled = move || state.with(DayState::is_button_disabled);
    let aria_disabled = move || {
        let is_aria_disabled = state.with(DayState::is_button_aria_disabled);
        flag(is_aria_disabled)
    };
    let label = move || state.with(|state| state.button_label(date));
    let leave = move |_: ev::FocusEvent| {
        let element = button.get_untracked();
        let Some(element) = element else {
            return;
        };
        let element: web_sys::Element = element.into();
        picker.hold_blur(element);
    };
    let click = move |event: ev::MouseEvent| {
        event.prevent_default();
        event.stop_propagation();
        picker.focused.set(Some(day));
        let is_day_disabled = state.with_untracked(|state| state.flags.disabled);
        if is_day_disabled {
            return;
        }
        picker.select(date);
    };

    view! {
        <button
            node_ref=button
            class=move || settings.class_of(DayPickerPart::DayButton)
            type="button"
            disabled=is_disabled
            aria-disabled=aria_disabled
            tabindex=tab_index
            aria-label=label
            on:click=click
            on:focus=move |_| picker.focus(day)
            on:blur=leave
            on:keydown=move |event| picker.press_key(event)
        >
            {draw_content(date)}
        </button>
    }
}

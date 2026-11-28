//! Expected values follow `react-stately` 3.51.0 and `react-aria` 3.53.1;
//! the labels match what React Aria Components renders for `en-US`.

use ndekoui_core::aria_calendar::{
    AriaCalendarOptions, CalendarCells, CalendarKey, CalendarRange, CalendarValue, CalendarView,
    FocusStep, KeyModifiers, PROMPT_FINISH_RANGE, PROMPT_START_RANGE, RangeAnchor, RangeChoice,
    calendar_key, calendar_label, nearest_available_date, previous_available_date,
    selected_date_description, single_choice, weekday_headers,
};
use ndekoui_core::date::CalendarDate;

fn date(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate::new(year, month, day).expect("a valid date")
}

fn today() -> CalendarDate {
    date(2026, 11, 20)
}

fn options() -> AriaCalendarOptions {
    AriaCalendarOptions::new(today())
}

fn never(_: CalendarDate) -> bool {
    false
}

fn view_on(focused: CalendarDate) -> CalendarView {
    CalendarView::opening(Some(focused), None, &options())
}

const SHIFT: KeyModifiers = KeyModifiers {
    shift: true,
    alt: false,
    ctrl: false,
    meta: false,
};

const NONE: KeyModifiers = KeyModifiers {
    shift: false,
    alt: false,
    ctrl: false,
    meta: false,
};

#[test]
fn opens_on_the_default_focus_then_the_value_then_today() {
    let opened = CalendarView::opening(None, None, &options());
    assert_eq!(opened.focused_date, today());
    assert_eq!(opened.start, date(2026, 11, 1));
    let on_value = CalendarView::opening(None, Some(date(2027, 3, 9)), &options());
    assert_eq!(on_value.focused_date, date(2027, 3, 9));
    assert_eq!(on_value.start, date(2027, 3, 1));
    let on_default =
        CalendarView::opening(Some(date(2026, 1, 2)), Some(date(2027, 3, 9)), &options());
    assert_eq!(on_default.focused_date, date(2026, 1, 2));
}

#[test]
fn opens_within_the_limits() {
    let mut limited = options();
    limited.min = Some(date(2026, 12, 10));
    let opened = CalendarView::opening(None, None, &limited);
    assert_eq!(opened.focused_date, date(2026, 12, 10));
    assert_eq!(opened.start, date(2026, 12, 1));
    assert!(opened.is_previous_page_invalid(&limited));
    assert!(!opened.is_next_page_invalid(&limited));
}

#[test]
fn lays_out_the_month_in_weeks() {
    let view = view_on(today());
    let weeks = view.weeks(&options());
    assert_eq!(weeks.len(), 5);
    assert_eq!(weeks[0][0], date(2026, 11, 1));
    assert_eq!(weeks[4][6], date(2026, 12, 5));
    let mut from_monday = options();
    from_monday.first_day_of_week = Some(1);
    let weeks = view.weeks(&from_monday);
    assert_eq!(weeks.len(), 6);
    assert_eq!(weeks[0][0], date(2026, 10, 26));
    assert_eq!(weeks[5][6], date(2026, 12, 6));
    let february = view_on(date(2026, 2, 10));
    assert_eq!(february.weeks(&options()).len(), 4);
}

#[test]
fn heads_the_weeks_with_narrow_names() {
    assert_eq!(
        weekday_headers(&options()),
        ["S", "M", "T", "W", "T", "F", "S"]
    );
    let mut from_monday = options();
    from_monday.first_day_of_week = Some(1);
    assert_eq!(
        weekday_headers(&from_monday),
        ["M", "T", "W", "T", "F", "S", "S"]
    );
}

#[test]
fn maps_keys_with_their_exact_modifiers() {
    let right = calendar_key("ArrowRight", NONE, false, false);
    assert_eq!(right, Some(CalendarKey::Move(FocusStep::NextDay)));
    let right_rtl = calendar_key("ArrowRight", NONE, false, true);
    assert_eq!(right_rtl, Some(CalendarKey::Move(FocusStep::PreviousDay)));
    assert_eq!(calendar_key("ArrowRight", SHIFT, false, false), None);
    let year = calendar_key("PageDown", SHIFT, false, false);
    assert_eq!(year, Some(CalendarKey::Move(FocusStep::NextYear)));
    let month = calendar_key("PageUp", NONE, true, false);
    assert_eq!(month, Some(CalendarKey::Move(FocusStep::PreviousMonth)));
    let home = calendar_key("Home", NONE, false, false);
    assert_eq!(home, Some(CalendarKey::Move(FocusStep::MonthStart)));
    assert_eq!(calendar_key("Home", NONE, true, false), None);
    assert_eq!(
        calendar_key(" ", NONE, true, false),
        Some(CalendarKey::Select)
    );
    assert_eq!(
        calendar_key("Escape", NONE, false, false),
        Some(CalendarKey::Cancel)
    );
    let control = KeyModifiers { ctrl: true, ..NONE };
    assert_eq!(calendar_key("End", control, false, false), None);
}

#[test]
fn moves_the_focus_and_turns_the_month_with_it() {
    let view = view_on(date(2026, 11, 30));
    let next = view.step(FocusStep::NextDay, &options());
    assert_eq!(next.focused_date, date(2026, 12, 1));
    assert_eq!(next.start, date(2026, 12, 1));
    let from_end = view_on(date(2026, 1, 31));
    let month_on = from_end.step(FocusStep::NextMonth, &options());
    assert_eq!(month_on.focused_date, date(2026, 2, 28));
    let year_back = view_on(date(2028, 2, 29)).step(FocusStep::PreviousYear, &options());
    assert_eq!(year_back.focused_date, date(2027, 2, 28));
    let start = view_on(today()).step(FocusStep::MonthStart, &options());
    assert_eq!(start.focused_date, date(2026, 11, 1));
    let end = view_on(today()).step(FocusStep::MonthEnd, &options());
    assert_eq!(end.focused_date, date(2026, 11, 30));
    let week_back = view_on(date(2026, 11, 3)).step(FocusStep::PreviousWeek, &options());
    assert_eq!(week_back.focused_date, date(2026, 10, 27));
    assert_eq!(week_back.start, date(2026, 10, 1));
}

#[test]
fn keeps_the_focus_within_the_limits() {
    let mut limited = options();
    limited.max = Some(date(2026, 11, 25));
    let view = CalendarView::opening(None, None, &limited);
    let moved = view.step(FocusStep::NextWeek, &limited);
    assert_eq!(moved.focused_date, date(2026, 11, 25));
    assert!(view.is_next_page_invalid(&limited));
}

#[test]
fn turns_pages_with_the_focus() {
    let view = view_on(date(2026, 1, 31));
    let next = view.next_page(&options());
    assert_eq!(next.start, date(2026, 2, 1));
    assert_eq!(next.focused_date, date(2026, 2, 28));
    let back = next.previous_page(&options());
    assert_eq!(back.start, date(2026, 1, 1));
    assert_eq!(back.focused_date, date(2026, 1, 28));
    let mut limited = options();
    limited.max = Some(date(2026, 12, 10));
    let near_max = CalendarView::opening(Some(date(2026, 11, 20)), None, &limited);
    let turned = near_max.next_page(&limited);
    assert_eq!(turned.start, date(2026, 12, 1));
    assert_eq!(turned.focused_date, date(2026, 12, 10));
}

#[test]
fn labels_the_calendar_with_its_month() {
    let title = view_on(today()).title();
    assert_eq!(title, "November 2026");
    assert_eq!(
        calendar_label(Some("Due date"), &title),
        "Due date, November 2026"
    );
    assert_eq!(calendar_label(None, &title), "November 2026");
}

#[test]
fn describes_the_selection() {
    let one_day = CalendarRange::between(today(), today());
    let single = selected_date_description(Some(one_day), false);
    assert_eq!(single, "Selected Date: Friday, November 20, 2026");
    let range = CalendarRange::between(date(2026, 11, 24), today());
    let described = selected_date_description(Some(range), false);
    assert_eq!(
        described,
        "Selected Range: Friday, November 20 to Tuesday, November 24, 2026"
    );
    assert_eq!(selected_date_description(Some(range), true), "");
    assert_eq!(selected_date_description(None, false), "");
}

fn single_cells(value: Option<CalendarDate>, is_focused: bool) -> CalendarCells<'static> {
    CalendarCells {
        options: options(),
        view: view_on(today()),
        is_focused,
        value: CalendarValue::Single(value),
        is_unavailable: &never,
    }
}

#[test]
fn draws_a_single_calendars_cells() {
    let cells = single_cells(Some(today()), false);
    let month_start = date(2026, 11, 1);
    let chosen = cells.cell(today(), month_start);
    assert_eq!(chosen.label, "Today, Friday, November 20, 2026 selected");
    assert!(chosen.is_selected);
    assert!(chosen.is_today);
    assert!(!chosen.is_focused);
    assert_eq!(chosen.tab_index, Some(0));
    assert_eq!(chosen.text(), "20");
    let other = cells.cell(date(2026, 11, 1), month_start);
    assert_eq!(other.label, "Sunday, November 1, 2026");
    assert_eq!(other.tab_index, Some(-1));
    assert!(!other.is_selected);
    let outside = cells.cell(date(2026, 12, 1), month_start);
    assert_eq!(outside.label, "Tuesday, December 1, 2026");
    assert!(outside.is_disabled);
    assert!(outside.is_outside_month);
    assert!(outside.is_outside_visible_range);
    assert_eq!(outside.tab_index, None);
    assert_eq!(outside.range_prompt, None);
}

#[test]
fn focuses_the_focused_day_while_the_grid_holds_the_focus() {
    let cells = single_cells(None, true);
    let focused = cells.cell(today(), date(2026, 11, 1));
    assert!(focused.is_focused);
    assert_eq!(focused.label, "Today, Friday, November 20, 2026");
    let chosen = single_cells(Some(date(2026, 11, 3)), true);
    let day = chosen.cell(date(2026, 11, 3), date(2026, 11, 1));
    assert_eq!(day.label, "Tuesday, November 3, 2026 selected");
}

#[test]
fn marks_the_limits_in_labels() {
    let mut limited = options();
    limited.min = Some(date(2026, 11, 2));
    limited.max = Some(date(2026, 11, 27));
    let cells = CalendarCells {
        options: limited,
        view: CalendarView::opening(None, None, &limited),
        is_focused: false,
        value: CalendarValue::Single(None),
        is_unavailable: &never,
    };
    let month_start = date(2026, 11, 1);
    let first = cells.cell(date(2026, 11, 2), month_start);
    assert_eq!(
        first.label,
        "Monday, November 2, 2026, First available date"
    );
    let last = cells.cell(date(2026, 11, 27), month_start);
    assert_eq!(last.label, "Friday, November 27, 2026, Last available date");
    let before = cells.cell(date(2026, 11, 1), month_start);
    assert!(before.is_disabled);
}

fn sprint() -> CalendarRange {
    CalendarRange::between(today(), date(2026, 11, 24))
}

fn range_cells(anchor: Option<CalendarDate>, is_focused: bool) -> CalendarCells<'static> {
    CalendarCells {
        options: options(),
        view: view_on(today()),
        is_focused,
        value: CalendarValue::Range {
            value: Some(sprint()),
            anchor: RangeAnchor { date: anchor },
        },
        is_unavailable: &never,
    }
}

#[test]
fn draws_a_range_calendars_cells() {
    let cells = range_cells(None, false);
    let month_start = date(2026, 11, 1);
    let start = cells.cell(today(), month_start);
    assert_eq!(
        start.label,
        "Today, Selected Range: Friday, November 20 to Tuesday, November 24, 2026, Friday, November 20, 2026 selected"
    );
    assert!(start.is_selection_start);
    assert!(!start.is_selection_end);
    let middle = cells.cell(date(2026, 11, 22), month_start);
    assert_eq!(middle.label, "Sunday, November 22, 2026 selected");
    assert!(middle.is_selected);
    let end = cells.cell(date(2026, 11, 24), month_start);
    assert_eq!(
        end.label,
        "Selected Range: Friday, November 20 to Tuesday, November 24, 2026, Tuesday, November 24, 2026 selected"
    );
    assert!(end.is_selection_end);
}

#[test]
fn prompts_the_focused_range_cell() {
    let cells = range_cells(None, true);
    let focused = cells.cell(today(), date(2026, 11, 1));
    assert_eq!(focused.range_prompt, Some(PROMPT_START_RANGE));
    let picking = range_cells(Some(date(2026, 11, 18)), true);
    let focused = picking.cell(today(), date(2026, 11, 1));
    assert_eq!(focused.range_prompt, Some(PROMPT_FINISH_RANGE));
    assert_eq!(focused.label, "Today, Friday, November 20, 2026 selected");
    let anchor_cell = picking.cell(date(2026, 11, 18), date(2026, 11, 1));
    assert!(anchor_cell.is_selection_start);
    let after = picking.cell(date(2026, 11, 22), date(2026, 11, 1));
    assert!(!after.is_selected);
}

#[test]
fn anchors_then_chooses_a_range() {
    let view = view_on(today());
    let anchor = RangeAnchor::default();
    let first = anchor.choose(date(2026, 11, 25), view, &options(), &never);
    assert_eq!(first, Some(RangeChoice::Anchored(date(2026, 11, 25))));
    let anchored = RangeAnchor {
        date: Some(date(2026, 11, 25)),
    };
    let second = anchored.choose(date(2026, 11, 21), view, &options(), &never);
    let chosen = CalendarRange::between(date(2026, 11, 21), date(2026, 11, 25));
    assert_eq!(second, Some(RangeChoice::Chosen(chosen)));
    let highlighted = anchored.highlighted(date(2026, 11, 23), Some(sprint()));
    assert_eq!(
        highlighted,
        Some(CalendarRange::between(
            date(2026, 11, 23),
            date(2026, 11, 25)
        ))
    );
    let mut read_only = options();
    read_only.is_read_only = true;
    assert_eq!(anchor.choose(today(), view, &read_only, &never), None);
}

fn weekend(day: CalendarDate) -> bool {
    let weekday = day.weekday();
    weekday == 0 || weekday == 6
}

#[test]
fn bounds_a_range_by_unavailable_days() {
    let anchored = RangeAnchor {
        date: Some(date(2026, 11, 18)),
    };
    let bounded = anchored.bounded(&options(), &weekend);
    assert_eq!(bounded.min, Some(date(2026, 11, 16)));
    assert_eq!(bounded.max, Some(date(2026, 11, 20)));
    let free = anchored.bounded(&options(), &never);
    assert_eq!(free.min, None);
    assert_eq!(free.max, None);
}

#[test]
fn steps_back_to_an_available_day() {
    let floor = date(2026, 11, 1);
    let saturday = date(2026, 11, 21);
    let found = previous_available_date(saturday, floor, &weekend);
    assert_eq!(found, Some(today()));
    let early = previous_available_date(date(2026, 11, 1), floor, &weekend);
    assert_eq!(early, None);
    let view = view_on(today());
    let chosen = single_choice(saturday, view, &options(), &weekend);
    assert_eq!(chosen, Some(today()));
    let mut disabled = options();
    disabled.is_disabled = true;
    assert_eq!(single_choice(today(), view, &disabled, &never), None);
}

#[test]
fn finds_the_nearest_day_after_a_keyboard_anchor() {
    assert_eq!(
        nearest_available_date(today(), &options()),
        Some(date(2026, 11, 21))
    );
    let mut limited = options();
    limited.max = Some(today());
    assert_eq!(
        nearest_available_date(today(), &limited),
        Some(date(2026, 11, 19))
    );
}

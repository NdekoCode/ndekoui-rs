//! react-day-picker 9.14.0's grid, selection, focus and keys, as
//! `DayPicker` behaves with ndekoui's `Calendar`. `addToRange` and the
//! labels also agreed with react-day-picker on 600 and 3,200 cases drawn at
//! random when the module was written.

use ndekoui_core::date::CalendarDate;
use ndekoui_core::day_picker::{
    CalendarDay, CustomModifier, DateRange, DayPickerClassNames, DayPickerMode, DayPickerOptions,
    DayPickerPart, DaySelection, FocusDirection, FocusMove, FocusStep, FocusUnit, Matcher,
    add_to_range, calendar_months, day_classes, day_flags, day_state, focus_move_of, focus_target,
    format_caption, format_day, format_week_number, format_weekday_name, initial_month,
    label_day_button, label_grid, label_gridcell, label_week_number, label_weekday, month_to_show,
    next_focus, next_month, previous_month, range_includes_date, step_focus, week_number, weekdays,
};

fn day(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate::new(year, month, day).unwrap()
}

fn november() -> CalendarDate {
    day(2026, 11, 1)
}

fn today() -> CalendarDate {
    day(2026, 11, 20)
}

/// ndekoui's `Calendar`: outside days on, in a mode.
fn calendar(mode: DayPickerMode) -> DayPickerOptions {
    let mut options = DayPickerOptions::new(today());
    options.mode = Some(mode);
    options.show_outside_days = true;
    options
}

fn shown(date: CalendarDate) -> CalendarDay {
    CalendarDay::new(date, date)
}

#[test]
fn draws_a_month_in_whole_weeks_from_sunday() {
    let options = calendar(DayPickerMode::Single);
    let months = calendar_months(november(), &options);
    assert_eq!(months.len(), 1);
    let weeks = &months[0].weeks;
    assert_eq!(weeks.len(), 5);
    assert_eq!(weeks[0].days[0].date, day(2026, 11, 1));
    assert_eq!(weeks[4].days[6].date, day(2026, 12, 5));
    assert!(weeks[4].days[2].is_outside());
    assert_eq!(weeks[4].days[2].date_month_id(), "2026-12");
    assert_eq!(weeks[4].days[2].key(), "2026-12-01_2026-11");
    let numbers: Vec<u32> = weeks.iter().map(|week| week.number).collect();
    assert_eq!(numbers, vec![45, 46, 47, 48, 49]);
}

#[test]
fn draws_six_weeks_with_fixed_weeks_and_the_next_months() {
    let mut options = calendar(DayPickerMode::Single);
    options.fixed_weeks = true;
    options.number_of_months = 2;
    let february = day(2026, 2, 1);
    let months = calendar_months(february, &options);
    assert_eq!(months.len(), 2);
    assert_eq!(months[0].weeks.len(), 6);
    assert_eq!(months[0].weeks[0].days[0].date, day(2026, 2, 1));
    assert_eq!(months[0].weeks[5].days[6].date, day(2026, 3, 14));
    assert_eq!(months[1].date, day(2026, 3, 1));
    assert_eq!(months[1].weeks[0].days[0].date, day(2026, 3, 1));
    options.fixed_weeks = false;
    let plain = calendar_months(february, &options);
    assert_eq!(plain[0].weeks.len(), 4);
}

#[test]
fn starts_weeks_on_the_day_asked_and_numbers_them_as_date_fns() {
    let mut options = calendar(DayPickerMode::Single);
    options.week_starts_on = 1;
    let months = calendar_months(november(), &options);
    assert_eq!(months[0].weeks[0].days[0].date, day(2026, 10, 26));
    assert_eq!(months[0].weeks.len(), 6);
    assert_eq!(week_number(day(2026, 12, 27), 0), 1);
    assert_eq!(week_number(day(2026, 12, 27), 1), 52);
    assert_eq!(week_number(day(2027, 1, 3), 1), 1);
    assert_eq!(week_number(day(2026, 2, 1), 0), 6);
    let heads = weekdays(&options);
    assert_eq!(format_weekday_name(heads[0]), "Mo");
    assert_eq!(label_weekday(heads[6]), "Sunday");
}

#[test]
fn stops_the_months_at_the_end_month() {
    let mut options = calendar(DayPickerMode::Single);
    options.number_of_months = 3;
    options.end_month = Some(day(2026, 12, 15));
    let months = calendar_months(november(), &options);
    assert_eq!(months.len(), 2);
}

#[test]
fn marks_outside_today_disabled_and_hidden_days() {
    let mut options = calendar(DayPickerMode::Single);
    options.disabled = vec![
        Matcher::Before(day(2026, 11, 3)),
        Matcher::DaysOfWeek(vec![6]),
    ];
    let first = CalendarDay::new(day(2026, 11, 2), november());
    let flags = day_flags(first, &options);
    assert!(flags.disabled);
    assert!(!flags.outside);
    let saturday = CalendarDay::new(day(2026, 11, 7), november());
    assert!(day_flags(saturday, &options).disabled);
    let today_cell = CalendarDay::new(today(), november());
    let today_flags = day_flags(today_cell, &options);
    assert!(today_flags.today);
    assert!(!today_flags.disabled);
    let december = CalendarDay::new(day(2026, 12, 1), november());
    let outside = day_flags(december, &options);
    assert!(outside.outside);
    assert!(!outside.hidden);
    options.show_outside_days = false;
    assert!(day_flags(december, &options).hidden);
    options.show_outside_days = true;
    options.end_month = Some(november());
    assert!(day_flags(december, &options).hidden);
}

#[test]
fn matches_days_as_react_day_picker_matchers() {
    let date = day(2026, 11, 20);
    assert!(Matcher::Always(true).matches(date));
    assert!(!Matcher::Always(false).matches(date));
    assert!(Matcher::Date(date).matches(date));
    assert!(Matcher::Dates(vec![day(2026, 1, 1), date]).matches(date));
    let range = DateRange::new(day(2026, 11, 25), day(2026, 11, 18));
    assert!(Matcher::Range(range).matches(date));
    assert!(Matcher::After(day(2026, 11, 19)).matches(date));
    assert!(!Matcher::After(date).matches(date));
    assert!(Matcher::Before(day(2026, 11, 21)).matches(date));
    let closed = Matcher::Interval {
        before: day(2026, 11, 21),
        after: day(2026, 11, 19),
    };
    assert!(closed.matches(date));
    let open = Matcher::Interval {
        before: day(2026, 11, 19),
        after: day(2026, 11, 21),
    };
    assert!(!open.matches(date));
    assert!(open.matches(day(2026, 11, 22)));
    let fridays = Matcher::test(|date| date.weekday() == 5);
    assert!(fridays.matches(date));
    assert_eq!(fridays.clone(), fridays);
}

#[test]
fn selects_one_day_and_clears_it_unless_required() {
    let mut options = calendar(DayPickerMode::Single);
    let empty = DaySelection::empty(DayPickerMode::Single);
    let chosen = empty.select(today(), &options).unwrap();
    assert_eq!(chosen, DaySelection::Single(Some(today())));
    let cleared = chosen.select(today(), &options).unwrap();
    assert_eq!(cleared, DaySelection::Single(None));
    let other = chosen.select(day(2026, 11, 21), &options).unwrap();
    assert_eq!(other.single(), Some(day(2026, 11, 21)));
    options.required = Some(true);
    let kept = chosen.select(today(), &options).unwrap();
    assert_eq!(kept, chosen);
}

#[test]
fn selects_many_days_within_min_and_max() {
    let mut options = calendar(DayPickerMode::Multiple);
    let first = day(2026, 11, 2);
    let second = day(2026, 11, 3);
    let empty = DaySelection::empty(DayPickerMode::Multiple);
    let one = empty.select(first, &options).unwrap();
    let two = one.select(second, &options).unwrap();
    assert_eq!(two.multiple(), &[first, second]);
    let back = two.select(first, &options).unwrap();
    assert_eq!(back.multiple(), &[second]);
    options.max = 2;
    let restarted = two.select(day(2026, 11, 4), &options).unwrap();
    assert_eq!(restarted.multiple(), &[day(2026, 11, 4)]);
    options.min = 2;
    assert_eq!(two.select(first, &options), None);
    options.min = 0;
    options.required = Some(true);
    assert_eq!(one.select(first, &options), None);
}

#[test]
fn builds_a_range_click_by_click() {
    let options = calendar(DayPickerMode::Range);
    let start = day(2026, 11, 10);
    let end = day(2026, 11, 14);
    let empty = DaySelection::empty(DayPickerMode::Range);
    let one_day = empty.select(start, &options).unwrap();
    assert_eq!(one_day.range(), Some(DateRange::new(start, start)));
    let span = one_day.select(end, &options).unwrap();
    assert_eq!(span.range(), Some(DateRange::new(start, end)));
    let earlier = span.select(day(2026, 11, 8), &options).unwrap();
    assert_eq!(earlier.range(), Some(DateRange::new(day(2026, 11, 8), end)));
    let inside = span.select(day(2026, 11, 12), &options).unwrap();
    assert_eq!(
        inside.range(),
        Some(DateRange::new(start, day(2026, 11, 12)))
    );
    let on_end = span.select(end, &options).unwrap();
    assert_eq!(on_end.range(), Some(DateRange::new(end, end)));
    let cleared = one_day.select(start, &options).unwrap();
    assert_eq!(cleared, DaySelection::Range(None));
    assert!(span.is_selected(day(2026, 11, 12)));
    assert!(span.is_selected(end));
    assert!(!span.is_selected(day(2026, 11, 15)));
}

#[test]
fn keeps_a_range_within_min_and_max() {
    let start = day(2026, 11, 10);
    let open = Some(DateRange {
        from: Some(start),
        to: None,
    });
    let far = day(2026, 11, 20);
    let reset = add_to_range(far, open, 0, 5, false);
    assert_eq!(
        reset,
        Some(DateRange {
            from: Some(far),
            to: None,
        })
    );
    let short = add_to_range(day(2026, 11, 11), open, 3, 0, false);
    assert_eq!(short.unwrap().to, None);
    let first_click = add_to_range(start, None, 2, 0, false);
    assert_eq!(first_click.unwrap().to, None);
    let same_required = add_to_range(start, open, 2, 0, true);
    assert_eq!(same_required, open);
    let same_free = add_to_range(start, open, 2, 0, false);
    assert_eq!(same_free, None);
    let whole = DateRange::new(start, start);
    assert_eq!(add_to_range(start, Some(whole), 0, 0, true), Some(whole));
    assert!(range_includes_date(&whole, start, false));
    assert!(!range_includes_date(&whole, start, true));
}

#[test]
fn marks_the_ends_and_the_middle_of_a_range() {
    let options = calendar(DayPickerMode::Range);
    let start = day(2026, 11, 20);
    let end = day(2026, 11, 24);
    let selection = DaySelection::Range(Some(DateRange::new(start, end)));
    let first = day_state(
        CalendarDay::new(start, november()),
        &options,
        Some(&selection),
        None,
    );
    assert!(first.selected);
    assert!(first.range_start);
    assert!(!first.range_middle);
    let middle = day_state(
        CalendarDay::new(day(2026, 11, 22), november()),
        &options,
        Some(&selection),
        None,
    );
    assert!(middle.range_middle);
    assert!(!middle.range_start);
    let last = day_state(
        CalendarDay::new(end, november()),
        &options,
        Some(&selection),
        None,
    );
    assert!(last.range_end);
    let open = DaySelection::Range(Some(DateRange {
        from: Some(start),
        to: None,
    }));
    let alone = day_state(
        CalendarDay::new(start, november()),
        &options,
        Some(&open),
        None,
    );
    assert!(alone.selected);
    assert!(!alone.range_start);
}

/// ndekoui's classes for the parts the test draws.
fn ndekoui_class_names() -> DayPickerClassNames {
    DayPickerClassNames::default()
        .with(DayPickerPart::Day, "group size-9")
        .with(DayPickerPart::Today, "today-dot")
        .with(DayPickerPart::Outside, "text-muted-foreground")
        .with(DayPickerPart::Hidden, "invisible")
        .with(DayPickerPart::RangeStart, "range-start")
        .with(DayPickerPart::RangeEnd, "range-end")
        .with(DayPickerPart::RangeMiddle, "range-middle")
}

#[test]
fn lists_a_days_classes_in_react_day_pickers_order() {
    let mut options = calendar(DayPickerMode::Range);
    options.modifiers = vec![CustomModifier {
        name: "busy".to_string(),
        matchers: vec![Matcher::Date(today())],
    }];
    let class_names = ndekoui_class_names();
    let selection = DaySelection::Range(Some(DateRange::new(today(), today())));
    let cell = CalendarDay::new(today(), november());
    let state = day_state(cell, &options, Some(&selection), Some(cell));
    let busy = vec![("busy".to_string(), "busy-mark".to_string())];
    let classes = day_classes(&state, &class_names, &busy);
    assert_eq!(
        classes,
        "group size-9 rdp-focused today-dot busy-mark rdp-selected range-start range-end"
    );
    let unmarked = day_classes(&state, &class_names, &[]);
    assert_eq!(
        unmarked,
        "group size-9 rdp-focused today-dot rdp-selected range-start range-end"
    );
    let plain = day_state(
        CalendarDay::new(day(2026, 11, 2), november()),
        &options,
        None,
        None,
    );
    assert_eq!(day_classes(&plain, &class_names, &[]), "group size-9");
    let outside = day_state(
        CalendarDay::new(day(2026, 12, 2), november()),
        &options,
        None,
        None,
    );
    assert_eq!(
        day_classes(&outside, &class_names, &[]),
        "group size-9 text-muted-foreground"
    );
    let today_override = vec![("today".to_string(), "mine".to_string())];
    assert_eq!(
        day_classes(&state, &class_names, &today_override),
        "group size-9 rdp-focused mine rdp-selected range-start range-end"
    );
    let empty_override = vec![("today".to_string(), String::new())];
    assert_eq!(
        day_classes(&state, &class_names, &empty_override),
        "group size-9 rdp-focused today-dot rdp-selected range-start range-end"
    );
}

#[test]
fn takes_the_focus_on_the_last_focused_then_selected_then_today() {
    let options = calendar(DayPickerMode::Single);
    let months = calendar_months(november(), &options);
    let today_cell = CalendarDay::new(today(), november());
    assert_eq!(
        focus_target(&months, &options, None, None),
        Some(today_cell)
    );
    let selected = day(2026, 11, 25);
    let selection = DaySelection::Single(Some(selected));
    let selected_cell = CalendarDay::new(selected, november());
    assert_eq!(
        focus_target(&months, &options, Some(&selection), None),
        Some(selected_cell)
    );
    let last = CalendarDay::new(day(2026, 11, 3), november());
    assert_eq!(
        focus_target(&months, &options, Some(&selection), Some(last)),
        Some(last)
    );
    let outside_selection = DaySelection::Single(Some(day(2026, 12, 2)));
    assert_eq!(
        focus_target(&months, &options, Some(&outside_selection), None),
        Some(today_cell)
    );
    let range = DaySelection::Range(Some(DateRange::new(day(2026, 11, 22), day(2026, 11, 26))));
    let range_start = CalendarDay::new(day(2026, 11, 22), november());
    assert_eq!(
        focus_target(&months, &options, Some(&range), None),
        Some(range_start)
    );
    let december = day(2026, 12, 1);
    let december_months = calendar_months(december, &options);
    let first_day = CalendarDay::new(december, december);
    assert_eq!(
        focus_target(&december_months, &options, None, None),
        Some(first_day)
    );
}

#[test]
fn skips_disabled_days_when_choosing_the_focus_target() {
    let mut options = calendar(DayPickerMode::Single);
    options.disabled = vec![Matcher::Date(today()), Matcher::Before(day(2026, 11, 4))];
    let months = calendar_months(november(), &options);
    let first_enabled = CalendarDay::new(day(2026, 11, 4), november());
    assert_eq!(
        focus_target(&months, &options, None, None),
        Some(first_enabled)
    );
}

#[test]
fn maps_keys_to_moves_as_react_day_picker() {
    let day_after = FocusMove {
        unit: FocusUnit::Day,
        direction: FocusDirection::After,
    };
    assert_eq!(focus_move_of("ArrowRight", false, false), Some(day_after));
    let day_before = FocusMove {
        unit: FocusUnit::Day,
        direction: FocusDirection::Before,
    };
    assert_eq!(focus_move_of("ArrowRight", false, true), Some(day_before));
    assert_eq!(focus_move_of("ArrowLeft", false, false), Some(day_before));
    let month_after = FocusMove {
        unit: FocusUnit::Month,
        direction: FocusDirection::After,
    };
    assert_eq!(focus_move_of("ArrowRight", true, false), Some(month_after));
    assert_eq!(focus_move_of("PageDown", false, false), Some(month_after));
    let year_before = FocusMove {
        unit: FocusUnit::Year,
        direction: FocusDirection::Before,
    };
    assert_eq!(focus_move_of("ArrowUp", true, false), Some(year_before));
    assert_eq!(focus_move_of("PageUp", true, false), Some(year_before));
    let week_after = FocusMove {
        unit: FocusUnit::Week,
        direction: FocusDirection::After,
    };
    assert_eq!(focus_move_of("ArrowDown", false, false), Some(week_after));
    let start = FocusMove {
        unit: FocusUnit::StartOfWeek,
        direction: FocusDirection::Before,
    };
    assert_eq!(focus_move_of("Home", false, false), Some(start));
    let end = FocusMove {
        unit: FocusUnit::EndOfWeek,
        direction: FocusDirection::After,
    };
    assert_eq!(focus_move_of("End", true, false), Some(end));
    assert_eq!(focus_move_of("Enter", false, false), None);
    assert_eq!(focus_move_of("Tab", false, false), None);
}

#[test]
fn moves_the_focus_past_disabled_days_and_within_the_months_allowed() {
    let mut options = calendar(DayPickerMode::Single);
    options.disabled = vec![Matcher::Date(day(2026, 11, 21))];
    let right = focus_move_of("ArrowRight", false, false).unwrap();
    let next = next_focus(right, shown(today()), &options).unwrap();
    assert_eq!(next.date, day(2026, 11, 22));
    let page_up = focus_move_of("PageUp", false, false).unwrap();
    let back = next_focus(page_up, shown(day(2026, 3, 31)), &options).unwrap();
    assert_eq!(back.date, day(2026, 2, 28));
    let home = focus_move_of("Home", false, false).unwrap();
    let week_start = next_focus(home, shown(today()), &options).unwrap();
    assert_eq!(week_start.date, day(2026, 11, 15));
    let end = focus_move_of("End", false, false).unwrap();
    let next_week_end = next_focus(end, shown(day(2026, 11, 23)), &options).unwrap();
    assert_eq!(next_week_end.date, day(2026, 11, 28));
    // The end of this week is disabled and End keeps landing on it, so the
    // focus stays where it is, as react-day-picker gives up after 365 tries.
    assert_eq!(next_focus(end, shown(today()), &options), None);
    options.start_month = Some(november());
    let left = focus_move_of("ArrowLeft", false, false).unwrap();
    let held = next_focus(left, shown(november()), &options).unwrap();
    assert_eq!(held.date, november());
    options.disabled = vec![Matcher::Always(true)];
    assert_eq!(next_focus(right, shown(today()), &options), None);
}

#[test]
fn turns_the_month_when_the_focus_leaves_it() {
    let mut options = calendar(DayPickerMode::Single);
    let last = CalendarDay::new(day(2026, 11, 30), november());
    let right = focus_move_of("ArrowRight", false, false).unwrap();
    let step = step_focus(right, last, november(), &options).unwrap();
    let december = day(2026, 12, 1);
    assert_eq!(
        step,
        FocusStep {
            day: CalendarDay::new(december, december),
            month: Some(december),
        }
    );
    let left = focus_move_of("ArrowLeft", false, false).unwrap();
    let inside = step_focus(left, last, november(), &options).unwrap();
    assert_eq!(inside.month, None);
    assert_eq!(inside.day.date, day(2026, 11, 29));
    let today_cell = CalendarDay::new(today(), november());
    let down_move = focus_move_of("ArrowDown", false, false).unwrap();
    let down = step_focus(down_move, today_cell, november(), &options).unwrap();
    assert_eq!(down.day.date, day(2026, 11, 27));
    assert_eq!(down.month, None);
    options.disable_navigation = true;
    assert_eq!(step_focus(right, last, november(), &options), None);
}

#[test]
fn disables_a_days_button_unless_it_holds_the_focus() {
    let mut options = calendar(DayPickerMode::Single);
    options.disabled = vec![Matcher::Date(today())];
    let cell = CalendarDay::new(today(), november());
    let resting = day_state(cell, &options, None, None);
    assert!(resting.is_button_disabled());
    assert!(!resting.is_button_aria_disabled());
    let focused = day_state(cell, &options, None, Some(cell));
    assert!(!focused.is_button_disabled());
    assert!(focused.is_button_aria_disabled());
    let selection = DaySelection::Single(Some(today()));
    let chosen = day_state(cell, &options, Some(&selection), None);
    assert_eq!(
        chosen.button_label(today()),
        "Today, Friday, November 20th, 2026, selected"
    );
}

#[test]
fn opens_on_the_month_asked_within_the_months_allowed() {
    let mut options = calendar(DayPickerMode::Single);
    assert_eq!(initial_month(None, None, &options), november());
    let march = day(2026, 3, 9);
    assert_eq!(initial_month(None, Some(march), &options), day(2026, 3, 1));
    assert_eq!(
        initial_month(Some(march), Some(today()), &options),
        day(2026, 3, 1)
    );
    options.number_of_months = 2;
    options.end_month = Some(day(2026, 11, 1));
    assert_eq!(initial_month(None, None, &options), day(2026, 10, 1));
    options.start_month = Some(day(2026, 10, 15));
    assert_eq!(initial_month(None, Some(march), &options), day(2026, 10, 1));
}

#[test]
fn offers_previous_and_next_months_within_the_months_allowed() {
    let mut options = calendar(DayPickerMode::Single);
    assert_eq!(previous_month(november(), &options), Some(day(2026, 10, 1)));
    assert_eq!(next_month(november(), &options), Some(day(2026, 12, 1)));
    options.start_month = Some(november());
    options.end_month = Some(day(2026, 12, 31));
    assert_eq!(previous_month(november(), &options), None);
    assert_eq!(next_month(november(), &options), Some(day(2026, 12, 1)));
    assert_eq!(next_month(day(2026, 12, 1), &options), None);
    options.number_of_months = 2;
    assert_eq!(next_month(november(), &options), None);
    options.end_month = None;
    options.paged_navigation = true;
    assert_eq!(next_month(november(), &options), Some(day(2027, 1, 1)));
    assert_eq!(month_to_show(day(2026, 9, 3), &options), Some(november()));
    options.disable_navigation = true;
    assert_eq!(next_month(november(), &options), None);
    assert_eq!(month_to_show(today(), &options), None);
}

#[test]
fn writes_react_day_pickers_english_labels() {
    assert_eq!(format_caption(november()), "November 2026");
    assert_eq!(label_grid(day(857, 6, 1)), "June 0857");
    assert_eq!(format_caption(day(857, 6, 1)), "June 857");
    assert_eq!(format_day(day(2026, 11, 2)), "2");
    assert_eq!(format_weekday_name(today()), "Fr");
    assert_eq!(label_weekday(today()), "Friday");
    assert_eq!(
        label_day_button(today(), true, true),
        "Today, Friday, November 20th, 2026, selected"
    );
    assert_eq!(
        label_day_button(day(2026, 11, 1), false, false),
        "Sunday, November 1st, 2026"
    );
    assert_eq!(
        label_day_button(day(2026, 11, 2), false, true),
        "Monday, November 2nd, 2026, selected"
    );
    assert_eq!(
        label_day_button(day(2026, 11, 3), false, false),
        "Tuesday, November 3rd, 2026"
    );
    assert_eq!(
        label_day_button(day(2026, 11, 11), false, false),
        "Wednesday, November 11th, 2026"
    );
    assert_eq!(
        label_day_button(day(2026, 11, 22), false, false),
        "Sunday, November 22nd, 2026"
    );
    assert_eq!(
        label_gridcell(today(), true),
        "Today, Friday, November 20th, 2026"
    );
    assert_eq!(format_week_number(7), "07");
    assert_eq!(format_week_number(47), "47");
    assert_eq!(label_week_number(7), "Week 7");
}

//! The cases come from React's page (`/view/kit/datefield-rac`), read in
//! Chromium with the clock on 2026-11-20.

use super::*;

fn today() -> CalendarDate {
    CalendarDate::new(2026, 11, 20).unwrap()
}

fn date_field() -> DateFieldState {
    DateFieldState::new(FieldKind::Date, None, today())
}

fn time_field() -> DateFieldState {
    DateFieldState::new(FieldKind::Time, None, today())
}

/// Each editable segment as `type text now valuetext`, literals as text.
fn shown(state: &DateFieldState) -> Vec<String> {
    let mut lines = Vec::new();
    for segment in state.segments() {
        let is_literal = segment.kind == SegmentKind::Literal;
        if is_literal {
            lines.push(segment.text);
            continue;
        }
        let value = segment
            .value
            .map_or("-".to_string(), |value| value.to_string());
        let line = format!(
            "{} {} {} {}",
            segment.kind.data_type(),
            segment.text,
            value,
            segment.value_text
        );
        lines.push(line);
    }
    lines
}

/// Types `keys` from `kind` on, following the focus as React does.
fn type_keys(state: &mut DateFieldState, start: SegmentKind, keys: &str) -> SegmentKind {
    let order = editable_order(state);
    let mut index = order.iter().position(|kind| *kind == start).unwrap();
    let mut entered = String::new();
    for key in keys.chars() {
        let typed = state.type_text(order[index], &entered, &key.to_string());
        entered = typed.entered;
        let can_move = index + 1 < order.len();
        let moves = typed.focus_next && can_move;
        if moves {
            index += 1;
            entered.clear();
        }
    }
    order[index]
}

fn editable_order(state: &DateFieldState) -> Vec<SegmentKind> {
    let segments = state.segments();
    let editable = segments.into_iter().filter(|segment| segment.is_editable);
    editable.map(|segment| segment.kind).collect()
}

#[test]
fn an_empty_date_field_shows_its_placeholders() {
    let state = date_field();
    let expected = [
        "month mm - Empty",
        "/",
        "day dd - Empty",
        "/",
        "year yyyy - Empty",
    ];
    assert_eq!(shown(&state), expected);
    assert_eq!(state.input_value(), "");
    assert_eq!(state.description(), "");
}

#[test]
fn an_empty_time_field_shows_its_placeholders() {
    let state = time_field();
    let expected = [
        "\u{2066}",
        "hour \u{2013}\u{2013} - Empty",
        ":",
        "minute \u{2013}\u{2013} - Empty",
        "\u{2069}",
        " ",
        "dayPeriod AM - Empty",
    ];
    assert_eq!(shown(&state), expected);
}

#[test]
fn typing_a_date_fills_the_field() {
    let mut state = date_field();
    let focused = type_keys(&mut state, SegmentKind::Month, "12252026");
    assert_eq!(focused, SegmentKind::Year);
    let expected = [
        "month 12 12 12 \u{2013} December",
        "/",
        "day 25 25 25",
        "/",
        "year 2026 2026 2026",
    ];
    assert_eq!(shown(&state), expected);
    assert_eq!(state.input_value(), "2026-12-25");
    assert_eq!(state.description(), "Selected Date: December 25, 2026");
    let date = CalendarDate::new(2026, 12, 25).unwrap();
    assert_eq!(state.value(), Some(FieldValue::Date(date)));
}

#[test]
fn one_digit_waits_for_the_next() {
    let mut state = date_field();
    let typed = state.type_text(SegmentKind::Month, "", "1");
    assert_eq!(typed.entered, "1");
    assert!(!typed.focus_next);
    assert_eq!(shown(&state)[0], "month 1 1 1 \u{2013} January");
}

#[test]
fn a_zero_month_reads_as_january() {
    let mut state = date_field();
    let focused = type_keys(&mut state, SegmentKind::Month, "0");
    assert_eq!(focused, SegmentKind::Month);
    assert_eq!(shown(&state)[0], "month 0 0 0 \u{2013} January");
    let focused = type_keys(&mut state, SegmentKind::Month, "05");
    assert_eq!(focused, SegmentKind::Day);
    assert_eq!(shown(&state)[0], "month 5 5 5 \u{2013} May");
}

#[test]
fn letters_do_nothing_in_a_number() {
    let mut state = date_field();
    let typed = state.type_text(SegmentKind::Month, "", "a");
    assert_eq!(typed.entered, "");
    assert!(!typed.focus_next);
    assert_eq!(shown(&state)[0], "month mm - Empty");
}

#[test]
fn typing_a_time_fills_the_field() {
    let mut state = time_field();
    let focused = type_keys(&mut state, SegmentKind::Hour, "905p");
    assert_eq!(focused, SegmentKind::DayPeriod);
    let expected = [
        "\u{2066}",
        "hour 9 9 9 PM",
        ":",
        "minute 05 5 05",
        "\u{2069}",
        " ",
        "dayPeriod PM 1 PM",
    ];
    assert_eq!(shown(&state), expected);
    assert_eq!(state.input_value(), "21:05:00");
    assert_eq!(state.description(), "Selected Time: 9:05 PM");
}

#[test]
fn the_day_period_takes_letters_only() {
    let mut state = time_field();
    let typed = state.type_text(SegmentKind::DayPeriod, "", "1");
    assert!(!typed.focus_next);
    assert_eq!(shown(&state)[6], "dayPeriod AM - Empty");
    let typed = state.type_text(SegmentKind::DayPeriod, "", "a");
    assert!(typed.focus_next);
    assert_eq!(shown(&state)[6], "dayPeriod AM 0 AM");
}

#[test]
fn arrows_start_from_the_placeholder() {
    let mut state = date_field();
    state.increment(SegmentKind::Month);
    assert_eq!(shown(&state)[0], "month 11 11 11 \u{2013} November");
    let mut state = date_field();
    state.increment(SegmentKind::Year);
    state.increment_page(SegmentKind::Year);
    assert_eq!(shown(&state)[4], "year 2030 2030 2030");
    let mut state = time_field();
    state.increment(SegmentKind::Hour);
    assert_eq!(shown(&state)[1], "hour 12 12 12 AM");
    assert_eq!(shown(&state)[6], "dayPeriod AM 0 AM");
}

#[test]
fn an_empty_day_period_steps_without_its_placeholder() {
    let mut state = time_field();
    state.increment(SegmentKind::DayPeriod);
    assert_eq!(shown(&state)[6], "dayPeriod PM 1 PM");
}

#[test]
fn pages_wrap_within_the_segment() {
    let mut state = date_field();
    state.increment(SegmentKind::Day);
    state.increment_page(SegmentKind::Day);
    state.increment_page(SegmentKind::Day);
    assert_eq!(shown(&state)[2], "day 3 3 3");
    let mut state = date_field();
    state.decrement_page(SegmentKind::Month);
    state.decrement_page(SegmentKind::Month);
    assert_eq!(shown(&state)[0], "month 9 9 9 \u{2013} September");
}

#[test]
fn minutes_round_to_their_steps() {
    let mut state = time_field();
    state.decrement(SegmentKind::Minute);
    assert_eq!(shown(&state)[3], "minute 00 0 00");
    let mut state = time_field();
    state.increment_page(SegmentKind::Minute);
    state.increment_page(SegmentKind::Minute);
    state.increment(SegmentKind::Minute);
    state.decrement(SegmentKind::Minute);
    assert_eq!(shown(&state)[3], "minute 15 15 15");
    let mut state = time_field();
    state.increment_to_max(SegmentKind::Minute);
    state.increment(SegmentKind::Minute);
    assert_eq!(shown(&state)[3], "minute 00 0 00");
}

#[test]
fn home_and_end_reach_the_ends() {
    let mut state = date_field();
    state.increment_to_max(SegmentKind::Month);
    state.decrement_to_min(SegmentKind::Day);
    assert_eq!(shown(&state)[0], "month 12 12 12 \u{2013} December");
    assert_eq!(shown(&state)[2], "day 1 1 1");
    let mut state = time_field();
    state.increment_to_max(SegmentKind::Hour);
    state.decrement_to_min(SegmentKind::Hour);
    assert_eq!(shown(&state)[1], "hour 12 12 12 AM");
    assert_eq!(shown(&state)[6], "dayPeriod AM 0 AM");
}

#[test]
fn the_year_wraps_past_9999() {
    let mut state = date_field();
    state.increment_to_max(SegmentKind::Year);
    state.increment(SegmentKind::Year);
    assert_eq!(shown(&state)[4], "year 1 1 1");
}

#[test]
fn below_year_one_comes_the_era() {
    let mut state = date_field();
    state.decrement_to_min(SegmentKind::Year);
    state.decrement(SegmentKind::Year);
    let expected = [
        "month mm - Empty",
        "/",
        "day dd - Empty",
        "/",
        "year 1 1 1",
        " ",
        "era BC 0 BC",
    ];
    assert_eq!(shown(&state), expected);
}

#[test]
fn backspace_drops_the_last_digit() {
    let mut state = date_field();
    type_keys(&mut state, SegmentKind::Month, "12");
    let erased = state.erase(SegmentKind::Month);
    assert_eq!(erased.entered.as_deref(), Some("1"));
    assert!(!erased.focus_previous);
    assert_eq!(shown(&state)[0], "month 1 1 1 \u{2013} January");
    let erased = state.erase(SegmentKind::Month);
    assert_eq!(erased.entered.as_deref(), Some(""));
    assert_eq!(shown(&state)[0], "month mm - Empty");
}

#[test]
fn backspace_in_an_empty_segment_goes_back() {
    let mut state = date_field();
    let erased = state.erase(SegmentKind::Day);
    assert!(erased.focus_previous);
    assert_eq!(erased.entered, None);
}

#[test]
fn backspace_empties_the_day_period() {
    let mut state = time_field();
    state.type_text(SegmentKind::DayPeriod, "", "p");
    let erased = state.erase(SegmentKind::DayPeriod);
    assert!(erased.focus_previous);
    assert_eq!(shown(&state)[6], "dayPeriod AM - Empty");
}

#[test]
fn erasing_every_digit_clears_the_value() {
    let mut state = date_field();
    type_keys(&mut state, SegmentKind::Month, "12252026");
    let mut changes = Vec::new();
    for _ in 0..4 {
        let erased = state.erase(SegmentKind::Year);
        changes.push(erased.change);
    }
    let year_202 = CalendarDate::new(202, 12, 25).unwrap();
    assert_eq!(
        changes[0],
        Some(ValueChange(Some(FieldValue::Date(year_202))))
    );
    assert_eq!(changes[3], None);
    assert_eq!(state.input_value(), "0002-12-25");
    state.erase(SegmentKind::Day);
    state.erase(SegmentKind::Day);
    state.erase(SegmentKind::Month);
    let erased = state.erase(SegmentKind::Month);
    assert_eq!(erased.change, Some(ValueChange(None)));
    assert_eq!(state.input_value(), "");
    assert_eq!(shown(&state), shown(&date_field()));
}

#[test]
fn an_impossible_day_waits_for_the_blur() {
    let mut state = date_field();
    type_keys(&mut state, SegmentKind::Month, "2302026");
    assert_eq!(state.value(), None);
    assert_eq!(shown(&state)[2], "day 30 30 30");
    let change = state.confirm_placeholder();
    let date = CalendarDate::new(2026, 2, 28).unwrap();
    assert_eq!(change, Some(ValueChange(Some(FieldValue::Date(date)))));
    assert_eq!(shown(&state)[2], "day 28 28 28");
    assert_eq!(state.description(), "Selected Date: February 28, 2026");
}

#[test]
fn a_partial_date_stays_after_the_blur() {
    let mut state = date_field();
    type_keys(&mut state, SegmentKind::Month, "12");
    let change = state.confirm_placeholder();
    assert_eq!(change, None);
    assert_eq!(shown(&state)[0], "month 12 12 12 \u{2013} December");
}

#[test]
fn a_value_from_outside_replaces_the_draft() {
    let mut state = time_field();
    type_keys(&mut state, SegmentKind::Hour, "9");
    let time = TimeValue::new(14, 30).unwrap();
    state.replace_value(Some(FieldValue::Time(time)));
    assert_eq!(shown(&state)[1], "hour 2 2 2 PM");
    assert_eq!(shown(&state)[3], "minute 30 30 30");
    assert_eq!(state.input_value(), "14:30:00");
}

#[test]
fn segment_keys_need_their_exact_modifiers() {
    let none = KeyModifiers::default();
    let shift = KeyModifiers {
        shift: true,
        ..KeyModifiers::default()
    };
    let meta = KeyModifiers {
        meta: true,
        ..KeyModifiers::default()
    };
    assert_eq!(
        segment_key("ArrowUp", none, true),
        Some(SegmentKey::Increment)
    );
    assert_eq!(segment_key("ArrowUp", shift, true), None);
    assert_eq!(segment_key("Delete", none, false), Some(SegmentKey::Erase));
    assert_eq!(segment_key("a", meta, true), Some(SegmentKey::SelectAll));
    assert_eq!(segment_key("a", meta, false), None);
    assert_eq!(segment_key("1", none, true), None);
    assert_eq!(group_key("ArrowRight", none), Some(GroupKey::Next));
    assert_eq!(group_key("ArrowLeft", shift), None);
}

/// React's `/view/components/input/input-40`: `granularity='minute'`,
/// `hourCycle={24}`.
fn date_time_field() -> DateFieldState {
    let state = DateFieldState::new(FieldKind::Date, None, today());
    state.with_clock(Granularity::Minute, HourCycle::TwentyFour)
}

fn hour_of(state: &DateFieldState) -> String {
    let segments = state.segments();
    let hour = segments
        .into_iter()
        .find(|segment| segment.kind == SegmentKind::Hour)
        .unwrap();
    let value = hour
        .value
        .map_or("-".to_string(), |value| value.to_string());
    format!("{} {} {}", hour.text, value, hour.value_text)
}

#[test]
fn a_date_time_field_on_a_24_hour_clock_shows_its_placeholders() {
    let state = date_time_field();
    let expected = [
        "month mm - Empty",
        "/",
        "day dd - Empty",
        "/",
        "year yyyy - Empty",
        ", ",
        "\u{2066}",
        "hour \u{2013}\u{2013} - Empty",
        ":",
        "minute \u{2013}\u{2013} - Empty",
        "\u{2069}",
    ];
    assert_eq!(shown(&state), expected);
    let hour = state.segments()[7].clone();
    assert_eq!((hour.min, hour.max), (Some(0), Some(23)));
    assert_eq!(state.granularity(), Granularity::Minute);
}

#[test]
fn a_date_time_field_takes_a_whole_value() {
    let mut state = date_time_field();
    let last = type_keys(&mut state, SegmentKind::Month, "112020260930");
    assert_eq!(last, SegmentKind::Minute);
    let time = TimeValue::new(9, 30).unwrap();
    let day = CalendarDate::new(2026, 11, 20).unwrap();
    assert_eq!(state.value(), Some(FieldValue::DateTime(day, time)));
    assert_eq!(hour_of(&state), "09 9 09");
    assert_eq!(state.input_value(), "2026-11-20T09:30:00");
    let description = "Selected Date: November 20, 2026 at 09:30";
    assert_eq!(state.description(), description);
}

#[test]
fn a_24_hour_clock_types_and_steps_its_hour() {
    let cases = [
        ("0", "00 0 00"),
        ("2", "02 2 02"),
        ("3", "03 3 03"),
        ("13", "13 13 13"),
        ("24", "04 4 04"),
    ];
    for (keys, expected) in cases {
        let mut state = date_time_field();
        type_keys(&mut state, SegmentKind::Hour, keys);
        assert_eq!(hour_of(&state), expected, "{keys}");
    }
    let mut state = date_time_field();
    let moved = type_keys(&mut state, SegmentKind::Hour, "2");
    assert_eq!(moved, SegmentKind::Hour);
    let moved = type_keys(&mut date_time_field(), SegmentKind::Hour, "3");
    assert_eq!(moved, SegmentKind::Minute);
    let steps: [fn(&mut DateFieldState, SegmentKind) -> Option<ValueChange>; 5] = [
        DateFieldState::increment,
        DateFieldState::decrement,
        DateFieldState::increment_page,
        DateFieldState::decrement_to_min,
        DateFieldState::increment_to_max,
    ];
    let expected = ["00 0 00", "00 0 00", "00 0 00", "00 0 00", "23 23 23"];
    for (step, expected) in steps.into_iter().zip(expected) {
        let mut state = date_time_field();
        step(&mut state, SegmentKind::Hour);
        assert_eq!(hour_of(&state), expected);
    }
}

#[test]
fn a_24_hour_clock_erases_its_hour() {
    let mut state = date_time_field();
    type_keys(&mut state, SegmentKind::Hour, "1");
    state.erase(SegmentKind::Hour);
    assert_eq!(hour_of(&state), "\u{2013}\u{2013} - Empty");
}

#[test]
fn an_autofilled_time_sets_the_hour_and_the_minute() {
    let mut state = date_time_field();
    let (day, time) = split_date_time("2026-11-20T09:30");
    assert_eq!(day, "2026-11-20");
    let time = time.and_then(TimeValue::parse_iso).unwrap();
    state.set_time_of_day(time);
    assert_eq!(hour_of(&state), "09 9 09");
    let mut date = date_field();
    assert_eq!(date.set_time_of_day(time), None);
    assert_eq!(split_date_time("2026-11-20"), ("2026-11-20", None));
}

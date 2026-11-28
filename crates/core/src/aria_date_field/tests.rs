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

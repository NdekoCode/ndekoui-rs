//! React Aria Components' `DateField` and `TimeField` for Leptos: a field
//! of segments, one per part of a date or a time, that the user types into
//! or steps with the arrow keys. Each segment is a spin button; Arrow Left
//! and Arrow Right move between them, and digits move on once the segment
//! is full. The parts write React Aria's attributes, announce each new
//! segment value to screen readers and describe the field with its value.
//!
//! ```ignore
//! use leptos::prelude::*;
//! use ndekoui_leptos::aria_date_field::{DateField, DateInput, Label, TimeField};
//!
//! view! {
//!     <DateField>
//!         <Label>"Start date"</Label>
//!         <DateInput />
//!     </DateField>
//!     <TimeField>
//!         <Label>"Reminder time"</Label>
//!         <DateInput />
//!     </TimeField>
//! }
//! ```
//!
//! The fields edit `en-US` dates on the Gregorian calendar and times on a
//! 12-hour clock, as ndekoui's demos do. A [`DateField`] also takes
//! `granularity` (a day, an hour or a minute) and `hour_cycle` (12 or 24
//! hours); React Aria's other props (locales, limits, validation, disabled
//! and read-only fields) are not ported yet.
//!
//! Ported from `react-aria-components` 1.22.1 (`DateField`, `TimeField`,
//! `DateInput`, `DateSegment`, `Group`, `HiddenDateInput`, `Label`) and
//! `react-aria` 3.53.1 (`useDateField`, `useDateSegment`,
//! `useDatePickerGroup`, `useSpinButton`), Apache License 2.0, Copyright
//! 2020 Adobe. THIRD_PARTY_NOTICES.md holds the notice.

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::event::on;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::aria_date_field::{
    DateFieldState, FieldKind, FieldSegment, GroupKey, KeyModifiers, SegmentKey, SegmentKind,
    ValueChange, described_by, group_key, segment_key, split_date_time,
};
pub use ndekoui_core::aria_date_field::{FieldValue, Granularity, HourCycle, TimeValue};
pub use ndekoui_core::date::CalendarDate;
use web_sys::{Element, HtmlElement, Node};

use crate::aria_interactions::{
    PressOptions, PressPointer, is_mac, use_aria_id, use_focus_ring, use_hover, use_press,
};
use crate::date::use_today;
use crate::description::use_description;
use crate::listener::{BUBBLE, Listener};
use crate::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce, clear_announcer};

/// What a `data-*` or `aria-*` attribute that is set holds.
const TRUE: &str = "true";

/// The parts' classes when the caller gives none.
const DATE_FIELD_CLASS: &str = "react-aria-DateField";
const TIME_FIELD_CLASS: &str = "react-aria-TimeField";
const DATE_INPUT_CLASS: &str = "react-aria-DateInput";
const DATE_SEGMENT_CLASS: &str = "react-aria-DateSegment";
const LABEL_CLASS: &str = "react-aria-Label";

/// The field's style, which keeps a time left to right in any page.
const GROUP_STYLE: &str = "unicode-bidi: isolate;";

/// A segment's style: no caret blinks in it.
const SEGMENT_STYLE: &str = "caret-color: transparent;";

/// The hidden date input's container, `VisuallyHidden` fixed at the top
/// left so the page never scrolls to it, written as React writes it.
const HIDDEN_DATE_INPUT_STYLE: &str = "border:0;clip:rect(0 0 0 0);clip-path:inset(50%);height:1px;margin:-1px;overflow:hidden;padding:0;position:fixed;width:1px;white-space:nowrap;top:0;left:0";

/// The hidden date input's step, a minute, for a field of days or
/// minutes.
const HIDDEN_DATE_INPUT_STEP: &str = "60";

/// The hidden date input's step, an hour, for a field of hours.
const HIDDEN_HOUR_INPUT_STEP: &str = "3600";

/// The segments the focus moves between.
const SEGMENT_SELECTOR: &str = "[role=spinbutton]";

/// The day empty parts stand for until the page gives today.
const FALLBACK_TODAY: (i32, u32, u32) = (2000, 1, 1);

/// `Some("true")` when `is_set`, for a `data-*` attribute.
fn flag(is_set: bool) -> Option<&'static str> {
    is_set.then_some(TRUE)
}

/// The `slot` of a range picker's start input.
pub(crate) const START_SLOT: &str = "start";

/// The `slot` of a range picker's end input.
pub(crate) const END_SLOT: &str = "end";

/// What a date picker gives one of its fields.
#[derive(Clone)]
pub(crate) struct PickerField {
    /// The input box's id; a range picker's boxes have none.
    pub(crate) input_id: Option<String>,
    /// The field's own label, which each segment's label ends with:
    /// `Start Date`.
    pub(crate) field_label: Option<&'static str>,
    /// The picker's `aria-describedby`, which the first segment adds after
    /// the field's own ids.
    pub(crate) described_by: Signal<Option<String>>,
    /// Whether the picker shows its value as invalid.
    pub(crate) is_invalid: Signal<bool>,
}

/// The two fields of a range picker, which the inputs of its `start` and
/// `end` slots read.
#[derive(Clone, Copy)]
pub(crate) struct RangeFields {
    pub(crate) start: FieldContext,
    pub(crate) end: FieldContext,
}

/// What a field shares with its label, its input and its segments.
#[derive(Clone, Copy)]
pub struct FieldContext {
    pub(crate) state: RwSignal<DateFieldState>,
    pub(crate) segments: Memo<Vec<FieldSegment>>,
    pub(crate) label_id: StoredValue<String>,
    pub(crate) group: NodeRef<html::Div>,
    pub(crate) on_change: StoredValue<Option<Callback<Option<FieldValue>>>>,
    pub(crate) description: Signal<Option<String>>,
    /// The ids `useSlotId` gives the field's description and error
    /// message, joined by a space.
    pub(crate) slot_ids: StoredValue<String>,
    pub(crate) is_mounted: RwSignal<bool>,
    /// What the field's picker gives it, inside a date picker.
    pub(crate) picker: StoredValue<Option<PickerField>>,
}

impl FieldContext {
    /// Changes the state with `step` and tells `on_change` of a new value.
    fn change(&self, step: impl FnOnce(&mut DateFieldState) -> Option<ValueChange>) {
        let change = self.state.try_update(step).flatten();
        self.report(change);
    }

    /// Tells `on_change` of `change`, if any.
    fn report(&self, change: Option<ValueChange>) {
        let Some(ValueChange(value)) = change else {
            return;
        };
        let callback = self.on_change.get_value();
        if let Some(callback) = callback {
            callback.run(value);
        }
    }

    /// The field's `aria-describedby`: its value's description and, until
    /// the field is mounted, the ids of its description and error message,
    /// which `useSlotId` drops once no element carries them.
    /// Inside a picker, the field's own ids until it is mounted, then the
    /// picker's, which hold the value's description.
    fn described_by(&self) -> Option<String> {
        let value_description = self.description.get();
        let is_mounted = self.is_mounted.get();
        let slot_ids = self.slot_ids.get_value();
        let slots_pending = !is_mounted;
        let slots = slots_pending.then_some(slot_ids.as_str());
        let picker = self.picker.get_value();
        if let Some(picker) = picker {
            let picker_ids = picker.described_by.get();
            return described_by(&[slots, picker_ids.as_deref()]);
        }
        described_by(&[value_description.as_deref(), slots])
    }

    /// Whether the field's picker shows its value as invalid.
    fn is_invalid(&self) -> bool {
        let picker = self.picker.get_value();
        picker.is_some_and(|picker| picker.is_invalid.get())
    }

    /// The label a picker's field adds to each segment's.
    fn field_label(&self) -> Option<&'static str> {
        let picker = self.picker.get_value();
        picker.and_then(|picker| picker.field_label)
    }

    /// The field's segments, in order.
    fn segment_elements(&self) -> Vec<HtmlElement> {
        let Some(group) = self.group.get_untracked() else {
            return Vec::new();
        };
        segments_in(&group)
    }
}

/// The segments inside `group`.
pub(crate) fn segments_in(group: &Element) -> Vec<HtmlElement> {
    let mut found = Vec::new();
    let Ok(list) = group.query_selector_all(SEGMENT_SELECTOR) else {
        return found;
    };
    for index in 0..list.length() {
        let element = list
            .item(index)
            .and_then(|node| node.dyn_into::<HtmlElement>().ok());
        if let Some(element) = element {
            found.push(element);
        }
    }
    found
}

/// Moves the focus `step` segments away from `from`; says whether a
/// segment was there (`focusNext`, `focusPrevious`).
fn focus_beside(context: &FieldContext, from: &Element, step: isize) -> bool {
    let segments = context.segment_elements();
    let position = segments.iter().position(|segment| {
        let segment: &Element = segment;
        segment == from
    });
    let Some(position) = position else {
        return false;
    };
    let target = position as isize + step;
    let is_before_start = target < 0;
    if is_before_start {
        return false;
    }
    let Some(segment) = segments.get(target as usize) else {
        return false;
    };
    let _ = segment.focus();
    true
}

/// Focuses the first segment (`focusFirst`).
fn focus_first(context: &FieldContext) {
    let segments = context.segment_elements();
    if let Some(first) = segments.first() {
        let _ = first.focus();
    }
}

/// Focuses the last segment (`focusLast`).
fn focus_last(context: &FieldContext) {
    let segments = context.segment_elements();
    if let Some(last) = segments.last() {
        let _ = last.focus();
    }
}

/// Moves the focus from one field of a range picker to the other, past the
/// end of the field it leaves, as the picker's group moves it.
fn focus_across(fields: Option<RangeFields>, slot: Option<&str>, action: GroupKey) {
    let Some(fields) = fields else {
        return;
    };
    let is_start = slot == Some(START_SLOT);
    let is_end = slot == Some(END_SLOT);
    let leaves_start = is_start && action == GroupKey::Next;
    if leaves_start {
        focus_first(&fields.end);
        return;
    }
    let leaves_end = is_end && action == GroupKey::Previous;
    if leaves_end {
        focus_last(&fields.start);
    }
}

/// The field an input reads: a range picker's end field for the `end`
/// slot, else the field around it.
fn field_for(slot: Option<&str>) -> FieldContext {
    let fields = use_context::<RangeFields>();
    let is_end = slot == Some(END_SLOT);
    let end = fields.filter(|_| is_end);
    if let Some(fields) = end {
        return fields.end;
    }
    expect_context::<FieldContext>()
}

/// Whether `element` shows its placeholder.
fn is_placeholder_element(element: &Element) -> bool {
    element.has_attribute("data-placeholder")
}

/// Focuses the segment of `segments` before `target`, or the last one, then
/// goes back over empty segments to the first of them (`focusLast` in
/// `useDatePickerGroup`).
pub(crate) fn focus_from_pointer(segments: Vec<HtmlElement>, target: Option<Element>) {
    let mut index = None;
    if let Some(target) = target {
        index = segments
            .iter()
            .rposition(|segment| precedes(segment, &target));
    }
    let last = segments.len().checked_sub(1);
    let Some(mut index) = index.or(last) else {
        return;
    };
    while index > 0 {
        let is_empty = is_placeholder_element(&segments[index]);
        let previous_is_empty = is_placeholder_element(&segments[index - 1]);
        let goes_back = is_empty && previous_is_empty;
        if !goes_back {
            break;
        }
        index -= 1;
    }
    let _ = segments[index].focus();
}

/// Whether `segment` comes before `target` in the page, outside it.
fn precedes(segment: &Element, target: &Element) -> bool {
    let position = segment.compare_document_position(target);
    let is_following = position & Node::DOCUMENT_POSITION_FOLLOWING != 0;
    let contains = position & Node::DOCUMENT_POSITION_CONTAINED_BY != 0;
    is_following && !contains
}

/// Whether `event` started inside one of the field's segments, which keep
/// their presses from the field (`onPointerDown` stops them in React).
pub(crate) fn is_from_segment(event: &web_sys::Event) -> bool {
    let target = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok());
    let Some(target) = target else {
        return false;
    };
    let segment = target.closest(SEGMENT_SELECTOR).ok().flatten();
    segment.is_some()
}

/// The modifiers of a key event.
fn modifiers_of(event: &ev::KeyboardEvent) -> KeyModifiers {
    KeyModifiers {
        shift: event.shift_key(),
        alt: event.alt_key(),
        ctrl: event.ctrl_key(),
        meta: event.meta_key(),
    }
}

/// The value of a date field from a day.
fn date_value(date: Option<CalendarDate>) -> Option<FieldValue> {
    date.map(FieldValue::Date)
}

/// The value of a time field from a time.
fn time_value(time: Option<TimeValue>) -> Option<FieldValue> {
    time.map(FieldValue::Time)
}

/// How fine a field's value is and the clock of its hour.
#[derive(Clone, Copy, Default)]
pub(crate) struct Clock {
    granularity: Granularity,
    hour_cycle: HourCycle,
}

/// The state of a field of `kind`, with its value, today and description.
pub(crate) fn use_field(
    kind: FieldKind,
    clock: Clock,
    value: Option<Signal<Option<FieldValue>>>,
    default_value: Option<FieldValue>,
    on_change: Option<Callback<Option<FieldValue>>>,
) -> FieldContext {
    let today = use_today();
    let (year, month, day) = FALLBACK_TODAY;
    let fallback = CalendarDate::new(year, month, day)
        .unwrap_or_else(|| CalendarDate::from_days_since_epoch(0));
    let start_day = today.get_untracked().unwrap_or(fallback);
    let controlled = value.map(|value| value.get_untracked());
    let start_value = controlled.unwrap_or(default_value);
    let start = DateFieldState::new(kind, start_value, start_day);
    let start = start.with_clock(clock.granularity, clock.hour_cycle);
    let state = RwSignal::new(start);
    Effect::new(move |_| {
        let Some(today) = today.get() else {
            return;
        };
        state.update(|state| state.set_today(today));
    });
    if let Some(value) = value {
        Effect::new(move |_| {
            let next = value.get();
            state.update(|state| state.replace_value(next));
        });
    }
    let segments = Memo::new(move |_| state.with(DateFieldState::segments));
    let text = Signal::derive(move || state.with(DateFieldState::description));
    let description = use_description(text);
    let label_id = use_aria_id();
    let description_id = use_aria_id();
    let error_message_id = use_aria_id();
    let slot_ids = format!("{description_id} {error_message_id}");
    let is_mounted = RwSignal::new(false);
    Effect::new(move |_| is_mounted.set(true));
    FieldContext {
        state,
        segments,
        label_id: StoredValue::new(label_id),
        group: NodeRef::new(),
        on_change: StoredValue::new(on_change),
        description,
        slot_ids: StoredValue::new(slot_ids),
        is_mounted,
        picker: StoredValue::new(None),
    }
}

/// A field for a day: its [`Label`] and its [`DateInput`] go inside.
/// `value` makes it controlled; `on_change` hears each whole new day, and
/// `None` once every segment is empty. A time `granularity` adds the hour
/// and the minute after the day; the value and `on_change` keep the day.
#[component]
pub fn DateField(
    /// Classes for the field.
    #[prop(optional, into)]
    class: Option<String>,
    /// How fine the value is (`granularity`): the day unless set.
    #[prop(optional)]
    granularity: Granularity,
    /// The clock of the hour (`hourCycle`): 12 hours unless set.
    #[prop(optional)]
    hour_cycle: HourCycle,
    /// The day shown, for a controlled field.
    #[prop(optional, into)]
    value: Option<Signal<Option<CalendarDate>>>,
    /// The day shown first, for an uncontrolled field.
    #[prop(optional)]
    default_value: Option<CalendarDate>,
    /// Runs with each new value.
    #[prop(optional, into)]
    on_change: Option<Callback<Option<CalendarDate>>>,
    /// The label and the input.
    children: Children,
) -> impl IntoView {
    let value = value.map(|value| Signal::derive(move || date_value(value.get())));
    let on_change = on_change.map(|callback| {
        Callback::new(move |next: Option<FieldValue>| {
            let day = match next {
                Some(FieldValue::Date(day)) => Some(day),
                Some(FieldValue::DateTime(day, _)) => Some(day),
                _ => None,
            };
            callback.run(day);
        })
    });
    let clock = Clock {
        granularity,
        hour_cycle,
    };
    let start = date_value(default_value);
    let context = use_field(FieldKind::Date, clock, value, start, on_change);
    let class = class.unwrap_or_else(|| DATE_FIELD_CLASS.to_string());
    view! {
        <div class=class data-rac="">
            <Provider value=context>{children()}</Provider>
        </div>
        <HiddenDateInput context=context />
    }
}

/// A field for a time of day: its [`Label`] and its [`DateInput`] go
/// inside. `value` makes it controlled; `on_change` hears each whole new
/// time, and `None` once every segment is empty.
#[component]
pub fn TimeField(
    /// Classes for the field.
    #[prop(optional, into)]
    class: Option<String>,
    /// The time shown, for a controlled field.
    #[prop(optional, into)]
    value: Option<Signal<Option<TimeValue>>>,
    /// The time shown first, for an uncontrolled field.
    #[prop(optional)]
    default_value: Option<TimeValue>,
    /// Runs with each new value.
    #[prop(optional, into)]
    on_change: Option<Callback<Option<TimeValue>>>,
    /// The label and the input.
    children: Children,
) -> impl IntoView {
    let value = value.map(|value| Signal::derive(move || time_value(value.get())));
    let on_change = on_change.map(|callback| {
        Callback::new(move |next: Option<FieldValue>| {
            let time = match next {
                Some(FieldValue::Time(time)) => Some(time),
                _ => None,
            };
            callback.run(time);
        })
    });
    let start = time_value(default_value);
    let context = use_field(FieldKind::Time, Clock::default(), value, start, on_change);
    let class = class.unwrap_or_else(|| TIME_FIELD_CLASS.to_string());
    view! {
        <div class=class data-rac="">
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

/// The field's label, a `span`; a click on it focuses the first segment.
#[component]
pub fn Label(
    /// Classes for the label.
    #[prop(optional, into)]
    class: Option<String>,
    /// The label's text.
    children: Children,
) -> impl IntoView {
    let context = expect_context::<FieldContext>();
    let class = class.unwrap_or_else(|| LABEL_CLASS.to_string());
    let id = context.label_id.get_value();
    view! {
        <span id=id class=class on:click=move |_| focus_first(&context)>
            {children()}
        </span>
    }
}

/// The hidden input's `type` and `step` for a field as fine as
/// `granularity`.
fn hidden_input_kind(granularity: Granularity) -> (&'static str, &'static str) {
    match granularity {
        Granularity::Day => ("date", HIDDEN_DATE_INPUT_STEP),
        Granularity::Hour => ("datetime-local", HIDDEN_HOUR_INPUT_STEP),
        Granularity::Minute => ("datetime-local", HIDDEN_DATE_INPUT_STEP),
    }
}

/// The hidden `type=date` input browsers fill on autofill, beside the
/// field; `type=datetime-local` for a field with a time.
#[component]
pub(crate) fn HiddenDateInput(context: FieldContext) -> impl IntoView {
    let granularity = context.state.with_untracked(DateFieldState::granularity);
    let (input_type, step) = hidden_input_kind(granularity);
    let value = move || context.state.with(DateFieldState::input_value);
    let fill = move |event: ev::Event| {
        let input = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok());
        let Some(input) = input else {
            return;
        };
        let filled = input.value();
        let (day_text, time_text) = split_date_time(&filled);
        let Some(day) = CalendarDate::parse_iso(day_text) else {
            return;
        };
        context.change(|state| state.set_segment(SegmentKind::Day, day.day() as i32));
        context.change(|state| state.set_segment(SegmentKind::Month, day.month() as i32));
        context.change(|state| state.set_segment(SegmentKind::Year, day.year()));
        let time = time_text.and_then(TimeValue::parse_iso);
        if let Some(time) = time {
            context.change(|state| state.set_time_of_day(time));
        }
    };
    view! {
        <div
            aria-hidden="true"
            data-a11y-ignore="aria-hidden-focus"
            data-react-aria-prevent-focus="true"
            data-testid="hidden-dateinput-container"
            style=HIDDEN_DATE_INPUT_STYLE
        >
            <input
                form=""
                step=step
                tabindex="-1"
                type=input_type
                value=value
                on:input=fill
            />
        </div>
    }
}

/// The role of a field's box: a group, or nothing of its own inside a
/// picker, whose group names the field.
fn box_role(in_picker: bool) -> &'static str {
    if in_picker {
        return "presentation";
    }
    "group"
}

/// The id of a field's box: the picker's, inside a picker, else a new one.
fn box_id(picker: Option<&PickerField>) -> Option<String> {
    let Some(picker) = picker else {
        return Some(use_aria_id());
    };
    picker.input_id.clone()
}

/// The field's segments, in a `role=group` box, and the hidden input that
/// carries the value into a form. Inside a date picker the box is a
/// `presentation`, which the picker's group names; a range picker's inputs
/// take the `start` and `end` slots.
#[component]
pub fn DateInput(
    /// Classes for the box.
    #[prop(optional, into)]
    class: Option<String>,
    /// Classes for each segment.
    #[prop(optional, into)]
    segment_class: Option<String>,
    /// The input's `slot` in a range picker: `start` or `end`. Leptos
    /// keeps the `slot` name for its own slots.
    #[prop(optional)]
    field_slot: Option<&'static str>,
) -> impl IntoView {
    let context = field_for(field_slot);
    let range_fields = use_context::<RangeFields>();
    let picker = context.picker.get_value();
    let in_picker = picker.is_some();
    let id = box_id(picker.as_ref());
    let labelled_by = (!in_picker).then(|| context.label_id.get_value());
    let class = class.unwrap_or_else(|| DATE_INPUT_CLASS.to_string());
    let segment_class = segment_class.unwrap_or_else(|| DATE_SEGMENT_CLASS.to_string());
    let segment_class = StoredValue::new(segment_class);
    let ring = use_focus_ring();
    let hover = use_hover(Signal::stored(false));
    let pressed_at = StoredValue::new_local(None::<Element>);
    let is_within = StoredValue::new(false);
    let press_start = Callback::new(move |pointer: PressPointer| {
        let is_mouse = pointer == PressPointer::Mouse;
        if is_mouse {
            focus_from_pointer(context.segment_elements(), pressed_at.get_value());
        }
    });
    let press_end = Callback::new(move |pointer: PressPointer| {
        let is_touch = matches!(pointer, PressPointer::Touch | PressPointer::Pen);
        if is_touch {
            focus_from_pointer(context.segment_elements(), pressed_at.get_value());
        }
    });
    let press = use_press(PressOptions {
        prevent_focus_on_press: true,
        on_press_start: Some(press_start),
        on_press: Some(press_end),
        ..PressOptions::default()
    });
    let focus_in = move |_: ev::FocusEvent| {
        let was_within = is_within.get_value();
        if was_within {
            return;
        }
        is_within.set_value(true);
        ring.focus();
    };
    let focus_out = move |event: ev::FocusEvent| {
        let related = event
            .related_target()
            .and_then(|target| target.dyn_into::<Node>().ok());
        let group = context.group.get_untracked();
        let stays = match (group, related) {
            (Some(group), Some(related)) => group.contains(Some(&related)),
            _ => false,
        };
        if stays {
            return;
        }
        is_within.set_value(false);
        ring.blur();
        context.change(DateFieldState::confirm_placeholder);
    };
    let key_down = move |event: ev::KeyboardEvent| {
        press.key_down(&event);
        let modifiers = modifiers_of(&event);
        let Some(action) = group_key(&event.key(), modifiers) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        let active = document().active_element();
        let Some(active) = active else {
            return;
        };
        let step = match action {
            GroupKey::Previous => -1,
            GroupKey::Next => 1,
        };
        let moved = focus_beside(&context, &active, step);
        if !moved {
            focus_across(range_fields, field_slot, action);
        }
    };
    let pointer_down = move |event: ev::PointerEvent| {
        let from_segment = is_from_segment(&event);
        if from_segment {
            return;
        }
        let target = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok());
        pressed_at.set_value(target);
        press.pointer_down(&event);
    };
    let mouse_down = move |event: ev::MouseEvent| {
        let from_segment = is_from_segment(&event);
        if from_segment {
            return;
        }
        press.mouse_down(&event);
    };
    let enter = move |event: ev::PointerEvent| {
        press.pointer_enter(&event);
        hover.pointer_enter(&event);
    };
    let leave = move |event: ev::PointerEvent| {
        press.pointer_leave(&event);
        hover.pointer_leave(&event);
    };
    let count = Memo::new(move |_| context.segments.with(Vec::len));
    let described_by = move || {
        if in_picker {
            return None;
        }
        context.described_by()
    };
    let input_value = move || context.state.with(DateFieldState::input_value);
    // Native validation gives the input an empty title once mounted, so
    // the browser shows no tooltip of its own.
    let title = move || {
        let is_mounted = context.is_mounted.get();
        is_mounted.then_some("")
    };
    let group = view! {
        <div
            node_ref=context.group
            class=class
            data-rac=""
            role=box_role(in_picker)
            id=id
            slot=field_slot
            aria-labelledby=labelled_by
            aria-describedby=described_by
            data-react-aria-pressable="true"
            style=GROUP_STYLE
            data-focus-within=move || flag(ring.is_focused())
            data-hovered=move || flag(hover.is_hovered())
            data-focus-visible=move || flag(ring.is_focus_visible())
            data-invalid=move || flag(context.is_invalid())
        >
            <For each=move || 0..count.get() key=|index| *index let:index>
                {segment_view(context, index, segment_class.get_value())}
            </For>
        </div>
    };
    let group = group.add_any_attr((
        on(ev::focusin, focus_in),
        on(ev::focusout, focus_out),
        on(ev::keydown, key_down),
        on(ev::pointerdown, pointer_down),
        on(ev::mousedown, mouse_down),
        on(ev::pointerup, move |event| press.pointer_up(&event)),
        on(ev::click, move |event| press.click(&event)),
        on(ev::pointerenter, enter),
        on(ev::pointerleave, leave),
    ));
    view! {
        {group}
        <input class="" data-rac="" hidden="" title=title type="text" value=input_value />
    }
}

/// The segment at `index`: a literal, or an editable spin button.
fn segment_view(context: FieldContext, index: usize, class: String) -> AnyView {
    let segment = Memo::new(move |_| context.segments.with(|list| list.get(index).cloned()));
    let kind = segment.with_untracked(|segment| segment.as_ref().map(|segment| segment.kind));
    let is_literal = kind == Some(SegmentKind::Literal);
    let text = move || segment.with(|segment| segment.as_ref().map(|segment| segment.text.clone()));
    if is_literal {
        return view! {
            <span aria-hidden="true" class=class data-rac="" data-type="literal">
                {text}
            </span>
        }
        .into_any();
    }
    let Some(kind) = kind else {
        return ().into_any();
    };
    editable_segment(context, index, kind, class, segment)
}

/// An editable segment of `kind` at `index`.
fn editable_segment(
    context: FieldContext,
    index: usize,
    kind: SegmentKind,
    class: String,
    segment: Memo<Option<FieldSegment>>,
) -> AnyView {
    let id = use_aria_id();
    let label_id = context.label_id.get_value();
    let labelled_by = format!("{id} {label_id}");
    let label = segment_label(kind, context.field_label());
    let element = NodeRef::<html::Span>::new();
    let ring = use_focus_ring();
    let hover = use_hover(Signal::stored(false));
    let entered = StoredValue::new(String::new());
    let is_spin_focused = StoredValue::new(false);
    let composition = StoredValue::new(String::new());
    let read = move |pick: fn(&FieldSegment) -> Option<String>| {
        move || segment.with(|segment| segment.as_ref().and_then(pick))
    };
    let text = read(|segment| Some(segment.text.clone()));
    let value_now = read(|segment| segment.value.map(|value| value.to_string()));
    let value_min = read(|segment| segment.min.map(|value| value.to_string()));
    let value_max = read(|segment| segment.max.map(|value| value.to_string()));
    let value_text = read(|segment| Some(segment.value_text.clone()));
    let is_placeholder = move || {
        segment.with(|segment| {
            segment
                .as_ref()
                .is_some_and(|segment| segment.is_placeholder)
        })
    };
    let first_editable = Memo::new(move |_| {
        context
            .segments
            .with(|list| list.iter().position(|segment| segment.is_editable))
    });
    let described_by = move || {
        let is_first = first_editable.get() == Some(index);
        if !is_first {
            return None;
        }
        context.described_by()
    };
    let input_mode = kind.is_numeric().then_some("numeric");
    Effect::watch(
        move || segment.with(|segment| segment.as_ref().map(|segment| segment.value_text.clone())),
        move |read_text, _, _| {
            let is_focused = is_spin_focused.get_value();
            if !is_focused {
                return;
            }
            let Some(read_text) = read_text else {
                return;
            };
            clear_announcer(Politeness::Assertive);
            announce(read_text, Politeness::Assertive, DEFAULT_TIMEOUT_MS);
        },
        false,
    );
    let own = move || {
        element.get_untracked().map(|element| {
            let element: Element = element.into();
            element
        })
    };
    let type_text = move |data: &str| {
        let typed = context
            .state
            .try_update(|state| state.type_text(kind, &entered.get_value(), data));
        let Some(typed) = typed else {
            return;
        };
        entered.set_value(typed.entered);
        context.report(typed.change);
        let Some(from) = own() else {
            return;
        };
        if typed.focus_next {
            focus_beside(&context, &from, 1);
        }
    };
    let erase = move || {
        let erased = context.state.try_update(|state| state.erase(kind));
        let Some(erased) = erased else {
            return;
        };
        if let Some(kept) = erased.entered {
            entered.set_value(kept);
        }
        let from = own().filter(|_| erased.focus_previous);
        if let Some(from) = from {
            focus_beside(&context, &from, -1);
        }
        context.report(erased.change);
    };
    let key_down = move |event: ev::KeyboardEvent| {
        let is_composing = event.is_composing();
        if is_composing {
            return;
        }
        let modifiers = modifiers_of(&event);
        let Some(action) = segment_key(&event.key(), modifiers, is_mac()) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        run_segment_key(&context, kind, action, entered, erase);
    };
    let before_input = move |event: ev::InputEvent| {
        event.prevent_default();
        let input_type = event.input_type();
        match input_type.as_str() {
            "deleteContentBackward" | "deleteContentForward" => {
                let erases = context
                    .state
                    .with_untracked(|state| state.erases_on_delete_input(kind));
                if erases {
                    erase();
                }
            }
            "insertCompositionText" => {
                let current = own()
                    .and_then(|element| element.text_content())
                    .unwrap_or_default();
                composition.set_value(current);
            }
            _ => {
                if let Some(data) = event.data() {
                    type_text(&data);
                }
            }
        }
    };
    let input = move |event: ev::Event| {
        let Some(event) = event.dyn_ref::<web_sys::InputEvent>() else {
            return;
        };
        let is_composition = event.input_type() == "insertCompositionText";
        if !is_composition {
            return;
        }
        if let Some(element) = own() {
            restore_text(&element, &composition.get_value());
        }
        let Some(data) = event.data() else {
            return;
        };
        let is_period_letter = is_day_period_letter(&data);
        if is_period_letter {
            type_text(&data);
        }
    };
    let focus = move |_: ev::FocusEvent| {
        entered.set_value(String::new());
        is_spin_focused.set_value(true);
        ring.focus();
        collapse_selection(own());
    };
    let blur = move |_: ev::FocusEvent| {
        is_spin_focused.set_value(false);
        ring.blur();
    };
    let selection_listener = StoredValue::new_local(None::<Listener>);
    Effect::new(move |_| {
        let listener = Listener::new(&document(), "selectionchange", BUBBLE, move |_| {
            keep_selection_collapsed(own());
        });
        selection_listener.set_value(Some(listener));
    });
    on_cleanup(move || {
        selection_listener.set_value(None);
        refocus_after_removal(&context, own());
    });
    let segment_span = view! {
        <span
            node_ref=element
            class=class
            id=id
            role="spinbutton"
            aria-label=label
            aria-labelledby=labelled_by
            aria-describedby=described_by
            aria-valuenow=value_now
            aria-valuetext=value_text
            aria-valuemin=value_min
            aria-valuemax=value_max
            contenteditable="true"
            spellcheck="false"
            enterkeyhint="next"
            inputmode=input_mode
            tabindex="0"
            style=SEGMENT_STYLE
            data-rac=""
            data-placeholder=move || flag(is_placeholder())
            data-type=kind.data_type()
            data-hovered=move || flag(hover.is_hovered())
            data-focused=move || flag(ring.is_focused())
            data-focus-visible=move || flag(ring.is_focus_visible())
        >
            {text}
        </span>
    };
    // Past 26 attributes the view macro stops, so the handlers come after.
    let segment_span = segment_span.add_any_attr((
        custom_attribute("autocorrect", "off"),
        on(ev::keydown, key_down),
        on(ev::beforeinput, before_input),
        on(ev::input, input),
        on(ev::focus, focus),
        on(ev::blur, blur),
        on(ev::pointerenter, move |event| hover.pointer_enter(&event)),
        on(ev::pointerleave, move |event| hover.pointer_leave(&event)),
    ));
    let segment_span = segment_span.add_any_attr((
        custom_attribute("aria-invalid", move || flag(context.is_invalid())),
        custom_attribute("data-invalid", move || flag(context.is_invalid())),
    ));
    segment_span.into_any()
}

/// A segment's label: its name, then its field's label inside a range
/// picker: `month, Start Date, `.
fn segment_label(kind: SegmentKind, field_label: Option<&str>) -> String {
    let name = kind.display_name();
    let Some(field_label) = field_label else {
        return format!("{name}, ");
    };
    format!("{name}, {field_label}, ")
}

/// Runs a segment's shortcut; a step clears the keys typed so far.
fn run_segment_key(
    context: &FieldContext,
    kind: SegmentKind,
    action: SegmentKey,
    entered: StoredValue<String>,
    erase: impl Fn(),
) {
    let is_erase = action == SegmentKey::Erase;
    if is_erase {
        erase();
        return;
    }
    let is_select_all = action == SegmentKey::SelectAll;
    if is_select_all {
        return;
    }
    entered.set_value(String::new());
    context.change(|state| match action {
        SegmentKey::Increment => state.increment(kind),
        SegmentKey::Decrement => state.decrement(kind),
        SegmentKey::IncrementPage => state.increment_page(kind),
        SegmentKey::DecrementPage => state.decrement_page(kind),
        SegmentKey::DecrementToMin => state.decrement_to_min(kind),
        SegmentKey::IncrementToMax => state.increment_to_max(kind),
        SegmentKey::Erase | SegmentKey::SelectAll => None,
    });
}

/// Whether `data` starts AM or PM, which some keyboards send as a
/// composition.
fn is_day_period_letter(data: &str) -> bool {
    let lower = data.to_lowercase();
    let is_empty = lower.is_empty();
    let starts_am = "am".starts_with(&lower);
    let starts_pm = "pm".starts_with(&lower);
    let is_letter = starts_am || starts_pm;
    !is_empty && is_letter
}

/// Puts back the text a composition changed, in the segment's own text
/// node, so Leptos keeps updating it.
fn restore_text(element: &Element, text: &str) {
    let first = element.first_child();
    let Some(first) = first else {
        return;
    };
    first.set_node_value(Some(text));
    let mut extra = first.next_sibling();
    while let Some(node) = extra {
        extra = node.next_sibling();
        let _ = element.remove_child(&node);
    }
}

/// Collapses the page's selection to the start of `element`, or Chrome
/// fires no input events in it.
fn collapse_selection(element: Option<Element>) {
    let Some(element) = element else {
        return;
    };
    let selection = window().get_selection().ok().flatten();
    if let Some(selection) = selection {
        let _ = selection.collapse(Some(&element));
    }
}

/// Keeps the selection collapsed while `element` holds the focus.
fn keep_selection_collapsed(element: Option<Element>) {
    let Some(element) = element else {
        return;
    };
    let selection = window().get_selection().ok().flatten();
    let Some(selection) = selection else {
        return;
    };
    let anchor = selection.anchor_node();
    let is_inside = element.contains(anchor.as_ref());
    let active = document().active_element();
    let is_focused = active.as_ref() == Some(&element);
    let collapses = is_inside && is_focused;
    if collapses {
        let _ = selection.collapse(Some(&element));
    }
}

/// When the focused segment goes away, focuses the one before it, or the
/// one after when it was the first.
fn refocus_after_removal(context: &FieldContext, element: Option<Element>) {
    let Some(element) = element else {
        return;
    };
    let active = document().active_element();
    let was_focused = active.as_ref() == Some(&element);
    if !was_focused {
        return;
    }
    let moved_back = focus_beside(context, &element, -1);
    if !moved_back {
        focus_beside(context, &element, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// The state of the field `probe` sees.
    fn state_seen(probe: OwnerProbe) -> Option<RwSignal<DateFieldState>> {
        let seen = probe.read::<FieldContext>();
        seen.map(|field| field.state)
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {

                <DateField>{first.keep()}</DateField>
                <TimeField>{second.keep()}</TimeField>
                {after.keep()}

        };
        let first_seen = state_seen(first);
        let second_seen = state_seen(second);
        assert!(first_seen.is_some());
        assert!(second_seen.is_some());
        assert_ne!(first_seen, second_seen);
        assert_eq!(state_seen(after), None);
    }
}

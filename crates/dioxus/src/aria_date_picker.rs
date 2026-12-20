//! React Aria's `DatePicker` and `DateRangePicker`, for Dioxus: a field
//! whose group holds the segments, and a button that opens a calendar in a
//! popover. The calendar inside reads its value from the picker.
//!
//! ```ignore
//! rsx! {
//!     DatePicker { class: "flex flex-col gap-1.5",
//!         Label { "Due date" }
//!         Group { class: "relative flex",
//!             DateInput {}
//!             Button { "Open" }
//!         }
//!         Popover { offset: 6.0,
//!             Dialog { Calendar {} }
//!         }
//!     }
//! }
//! ```
//!
//! Ported from react-aria-components 1.22.1 (`DatePicker`,
//! `DateRangePicker`, `Group`, `Popover`, `Dialog`, `FieldError`) and
//! react-aria 3.53.1 (`useDatePicker`, `useDateRangePicker`,
//! `useDatePickerGroup`), Apache License 2.0, Copyright 2020 Adobe.
//! THIRD_PARTY_NOTICES.md holds the notice.

use dioxus::prelude::*;
use ndekoui_core::aria_calendar::CalendarRange;
use ndekoui_core::aria_date_field::{FieldKind, FieldValue, described_by};
use ndekoui_core::aria_date_picker::{
    CALENDAR_LABEL, END_DATE_LABEL, START_DATE_LABEL, range_description, range_errors,
};
use ndekoui_core::date::CalendarDate;
use ndekoui_core::position::{Align, PositionerOptions, Side};

use crate::aria_date_field::{
    Clock, FieldContext, HiddenDateInput, PickerField, RangeFields, use_field,
};
use crate::aria_interactions::{
    PressOptions, PressPointer, shown_mark, use_aria_id, use_aria_mark, use_focus_ring,
    use_focus_within, use_hover, use_press,
};
use crate::description::use_description;
use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::focus_trap::{FocusGuard, FocusTrapOptions, use_focus_trap};
use crate::motion::use_transition_status;
use crate::portal::Portal;
use crate::position::{Anchor, AnchorPosition, use_anchor, use_anchor_position};
use crate::scroll_lock::use_scroll_lock;

const TRUE: &str = "true";
const DATE_PICKER_CLASS: &str = "react-aria-DatePicker";
const DATE_RANGE_PICKER_CLASS: &str = "react-aria-DateRangePicker";
const GROUP_CLASS: &str = "react-aria-Group";
const BUTTON_CLASS: &str = "react-aria-Button";
const POPOVER_CLASS: &str = "react-aria-Popover";
const DIALOG_CLASS: &str = "react-aria-Dialog";
const FIELD_ERROR_CLASS: &str = "react-aria-FieldError";

/// The `data-trigger` of a single day's popover.
const DATE_PICKER_TRIGGER: &str = "DatePicker";

/// The `data-trigger` of a range's popover.
const DATE_RANGE_PICKER_TRIGGER: &str = "DateRangePicker";

/// Pixels between the group and the popover, React Aria's default.
const DEFAULT_OFFSET: f64 = 8.0;

/// The layer under a modal popover that takes the presses outside it.
const UNDERLAY_STYLE: &str = "position: fixed; inset: 0px;";

/// The hidden buttons that let a screen reader close the popover.
const DISMISS_STYLE: &str = "border: 0px; clip: rect(0px, 0px, 0px, 0px); clip-path: inset(50%); height: 1px; margin: -1px; overflow: hidden; padding: 0px; position: absolute; width: 1px; white-space: nowrap;";

/// The label of those buttons.
const DISMISS_LABEL: &str = "Dismiss";

/// `Some("true")` when `is_set`, for a `data-*` attribute.
fn flag(is_set: bool) -> Option<&'static str> {
    is_set.then_some(TRUE)
}

/// The class given, else React Aria's own.
fn class_or(class: Option<String>, fallback: &str) -> String {
    class.unwrap_or_else(|| fallback.to_string())
}

/// The day a field's value holds.
fn day_of(value: Option<FieldValue>) -> Option<CalendarDate> {
    match value {
        Some(FieldValue::Date(day)) => Some(day),
        Some(FieldValue::DateTime(day, _)) => Some(day),
        _ => None,
    }
}

/// A field's value for a day.
fn value_of(day: Option<CalendarDate>) -> Option<FieldValue> {
    day.map(FieldValue::Date)
}

/// The picker's `aria-describedby`: the value's description, the slots of
/// its description and error until it is mounted, then the error while it
/// shows.
fn picker_described_by(
    value_description: Option<&str>,
    slot_ids: &str,
    error_id: &str,
    is_mounted: bool,
    has_errors: bool,
) -> Option<String> {
    let slots_pending = !is_mounted;
    let slots = slots_pending.then_some(slot_ids);
    let error_shows = is_mounted && has_errors;
    let error = error_shows.then_some(error_id);
    described_by(&[value_description, slots, error])
}

/// What a picker holds: a day, or the two ends of a range.
#[derive(Clone, Copy, PartialEq)]
struct PickerValues {
    day: Signal<Option<CalendarDate>>,
    start: Signal<Option<CalendarDate>>,
    end: Signal<Option<CalendarDate>>,
}

impl PickerValues {
    fn new() -> Self {
        Self {
            day: Signal::new(None),
            start: Signal::new(None),
            end: Signal::new(None),
        }
    }

    /// The range between both ends, once both are set.
    fn range(&self) -> Option<CalendarRange> {
        let start = (self.start)()?;
        let end = (self.end)()?;
        let range = CalendarRange::between(start, end);
        Some(range)
    }
}

/// What a range's value says to screen readers, empty without both ends.
fn range_text(values: PickerValues) -> String {
    let start = (values.start)();
    let end = (values.end)();
    let (Some(start), Some(end)) = (start, end) else {
        return String::new();
    };
    range_description(start, end)
}

/// The picker's own state, which its parts read.
#[derive(Clone, Copy, PartialEq)]
struct PickerCore {
    is_open: Signal<bool>,
    values: PickerValues,
    errors: Signal<Vec<String>>,
    is_date_unavailable: CopyValue<Option<Callback<CalendarDate, bool>>>,
    validate: CopyValue<Option<Callback<CalendarRange, Option<String>>>>,
    trigger_name: &'static str,
    label_id: CopyValue<String>,
    group_id: CopyValue<String>,
    button_id: CopyValue<String>,
    dialog_id: CopyValue<String>,
    error_id: CopyValue<String>,
    slot_ids: CopyValue<String>,
    is_mounted: Signal<bool>,
    description: Memo<String>,
    anchor: Anchor,
}

impl PickerCore {
    fn choose_day(&self, day: CalendarDate) {
        let mut picked = self.values.day;
        picked.set(Some(day));
        self.close();
    }

    fn choose_range(&self, range: CalendarRange) {
        let mut start = self.values.start;
        let mut end = self.values.end;
        start.set(Some(range.start));
        end.set(Some(range.end));
        self.commit_validation();
        self.close();
    }

    fn close(&self) {
        let mut is_open = self.is_open;
        is_open.set(false);
    }

    fn toggle(&self) {
        let mut is_open = self.is_open;
        let next = !*is_open.peek();
        is_open.set(next);
    }

    fn is_invalid(&self) -> bool {
        let errors = self.errors.read();
        !errors.is_empty()
    }

    /// The picker's `aria-describedby`, from the id of its value's
    /// description.
    fn described_by(&self, value_description: Option<&str>) -> Option<String> {
        let is_mounted = (self.is_mounted)();
        let has_errors = self.is_invalid();
        let slot_ids = self.slot_ids.cloned();
        let error_id = self.error_id.cloned();
        picker_described_by(
            value_description,
            &slot_ids,
            &error_id,
            is_mounted,
            has_errors,
        )
    }

    /// Shows the errors of the value as it stands (`commitValidation`).
    fn commit_validation(&self) {
        let errors = self.current_errors();
        let mut shown = self.errors;
        shown.set(errors);
    }

    /// Why the range is invalid: the caller's own reason first, else React
    /// Aria's.
    fn current_errors(&self) -> Vec<String> {
        let start = *self.values.start.peek();
        let end = *self.values.end.peek();
        let (Some(start), Some(end)) = (start, end) else {
            return Vec::new();
        };
        let custom = self.custom_error(start, end);
        if let Some(message) = custom {
            return vec![message];
        }
        let start_unavailable = self.is_unavailable(start);
        let end_unavailable = self.is_unavailable(end);
        range_errors(start, end, start_unavailable, end_unavailable)
    }

    /// The caller's `validate` on a range in order.
    fn custom_error(&self, start: CalendarDate, end: CalendarDate) -> Option<String> {
        let validate = (*self.validate.peek())?;
        let is_reversed = end < start;
        if is_reversed {
            return None;
        }
        let range = CalendarRange { start, end };
        validate.call(range)
    }

    fn is_unavailable(&self, day: CalendarDate) -> bool {
        let rule = *self.is_date_unavailable.peek();
        rule.is_some_and(|rule| rule.call(day))
    }
}

/// What a date picker shares with its parts, and with the calendar in its
/// popover, which reads its value and its choice from here.
#[derive(Clone, Copy, PartialEq)]
pub struct DatePickerState {
    core: PickerCore,
    day: ReadSignal<Option<CalendarDate>>,
    range: ReadSignal<Option<CalendarRange>>,
    on_day: Callback<CalendarDate>,
    on_range: Callback<CalendarRange>,
    invalid: Memo<bool>,
    described_by: Callback<Option<String>, Option<String>>,
}

impl DatePickerState {
    /// The day a calendar in the popover shows.
    pub fn day_value(&self) -> ReadSignal<Option<CalendarDate>> {
        self.day
    }

    /// Takes the day chosen in the calendar, then closes the popover.
    pub fn day_change(&self) -> EventHandler<CalendarDate> {
        self.on_day
    }

    /// The range a range calendar in the popover shows.
    pub fn range_value(&self) -> ReadSignal<Option<CalendarRange>> {
        self.range
    }

    /// Takes the range chosen in the calendar, shows whether it is valid,
    /// then closes the popover.
    pub fn range_change(&self) -> EventHandler<CalendarRange> {
        self.on_range
    }

    /// Whether the picker shows its value as invalid.
    pub fn is_invalid(&self) -> bool {
        (self.invalid)()
    }

    /// What a field of this picker reads from it.
    fn field(&self, input_id: Option<String>, field_label: Option<&'static str>) -> PickerField {
        PickerField {
            input_id,
            field_label,
            description: self.core.description,
            described_by: self.described_by,
            is_invalid: self.invalid,
        }
    }
}

/// The state of a picker whose label is `label_id` and whose value reads
/// `description`.
fn use_picker_state(
    values: PickerValues,
    label_id: CopyValue<String>,
    description: Memo<String>,
    trigger_name: &'static str,
) -> DatePickerState {
    let description_slot = use_aria_id();
    let error_id = use_aria_id();
    let group_id = use_aria_id();
    let button_id = use_aria_id();
    let dialog_id = use_aria_id();
    let anchor = use_anchor();
    let is_open = use_signal(|| false);
    let errors = use_signal(Vec::new);
    let mut is_mounted = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || is_mounted.set(true));
    let core = use_hook(|| PickerCore {
        is_open,
        values,
        errors,
        is_date_unavailable: CopyValue::new(None),
        validate: CopyValue::new(None),
        trigger_name,
        label_id,
        group_id: CopyValue::new(group_id),
        button_id: CopyValue::new(button_id),
        dialog_id: CopyValue::new(dialog_id),
        slot_ids: CopyValue::new(format!("{description_slot} {error_id}")),
        error_id: CopyValue::new(error_id),
        is_mounted,
        description,
        anchor,
    });
    let day = use_hook(|| ReadSignal::from(values.day));
    let range = use_memo(move || values.range());
    let range = use_hook(|| ReadSignal::from(range));
    let on_day = use_callback(move |day: CalendarDate| core.choose_day(day));
    let on_range = use_callback(move |range: CalendarRange| core.choose_range(range));
    let invalid = use_memo(move || core.is_invalid());
    let described_by = use_callback(move |value_description: Option<String>| {
        core.described_by(value_description.as_deref())
    });
    let state = DatePickerState {
        core,
        day,
        range,
        on_day,
        on_range,
        invalid,
        described_by,
    };
    use_context_provider(|| state)
}

/// A field for a day with a button that opens a calendar in a popover
/// (`DatePicker`): its `Label`, `Group`, `Button` and `Popover` go inside.
#[component]
pub fn DatePicker(
    /// Classes for the picker.
    class: Option<String>,
    /// The label, the group and the popover.
    children: Element,
) -> Element {
    let values = use_hook(PickerValues::new);
    let value = use_memo(move || {
        let day = (values.day)();
        value_of(day)
    });
    let on_change = use_callback(move |next: Option<FieldValue>| {
        let next_day = day_of(next);
        let mut day = values.day;
        day.set(next_day);
    });
    let field = use_field(
        FieldKind::Date,
        Clock::default(),
        Some(value),
        None,
        Some(on_change),
    );
    let description = use_memo(move || {
        let field_state = field.state.read();
        field_state.description()
    });
    let state = use_picker_state(values, field.label_id, description, DATE_PICKER_TRIGGER);
    let input_id = use_aria_id();
    let picker_field = state.field(Some(input_id), None);
    let mut picker = field.picker;
    picker.set(Some(picker_field));
    let is_open = (state.core.is_open)();
    let is_invalid = state.is_invalid();
    rsx! {
        div {
            class: class_or(class, DATE_PICKER_CLASS),
            "data-rac": "",
            "data-open": flag(is_open),
            "data-invalid": flag(is_invalid),
            {children}
        }
        HiddenDateInput { context: field }
    }
}

/// A field for a range of days, a start and an end, with a button that
/// opens a range calendar in a popover (`DateRangePicker`). Its inputs take
/// the `start` and `end` slots.
#[component]
pub fn DateRangePicker(
    /// Classes for the picker.
    class: Option<String>,
    /// Whether a day cannot be chosen: the calendar shows it so, and a
    /// range that ends on it is invalid.
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    /// The error of a range, checked before React Aria's own.
    validate: Option<Callback<CalendarRange, Option<String>>>,
    /// The label, the group, the error and the popover.
    children: Element,
) -> Element {
    let values = use_hook(PickerValues::new);
    let start_value = use_memo(move || {
        let start = (values.start)();
        value_of(start)
    });
    let end_value = use_memo(move || {
        let end = (values.end)();
        value_of(end)
    });
    let on_start = use_callback(move |next: Option<FieldValue>| {
        let next_day = day_of(next);
        let mut start = values.start;
        start.set(next_day);
    });
    let on_end = use_callback(move |next: Option<FieldValue>| {
        let next_day = day_of(next);
        let mut end = values.end;
        end.set(next_day);
    });
    let clock = Clock::default();
    let start_field = use_field(
        FieldKind::Date,
        clock,
        Some(start_value),
        None,
        Some(on_start),
    );
    let end_field = use_field(FieldKind::Date, clock, Some(end_value), None, Some(on_end));
    let end_field = FieldContext {
        label_id: start_field.label_id,
        ..end_field
    };
    // The second field took the context; the start field reads it again.
    use_context_provider(|| start_field);
    use_context_provider(|| RangeFields {
        start: start_field,
        end: end_field,
    });
    let description = use_memo(move || range_text(values));
    let label_id = start_field.label_id;
    let state = use_picker_state(values, label_id, description, DATE_RANGE_PICKER_TRIGGER);
    let mut unavailable_rule = state.core.is_date_unavailable;
    unavailable_rule.set(is_date_unavailable);
    let mut validate_rule = state.core.validate;
    validate_rule.set(validate);
    let start_link = state.field(None, Some(START_DATE_LABEL));
    let end_link = state.field(None, Some(END_DATE_LABEL));
    let mut start_picker = start_field.picker;
    start_picker.set(Some(start_link));
    let mut end_picker = end_field.picker;
    end_picker.set(Some(end_link));
    let is_open = (state.core.is_open)();
    let is_invalid = state.is_invalid();
    rsx! {
        div {
            class: class_or(class, DATE_RANGE_PICKER_CLASS),
            "data-rac": "",
            "data-open": flag(is_open),
            "data-invalid": flag(is_invalid),
            {children}
        }
    }
}

/// Focuses the segment a press on the group lands on: the last one, then
/// back over the empty ones before it, across both fields of a range.
fn focus_group(field: FieldContext, range_fields: Option<RangeFields>) {
    let Some(fields) = range_fields else {
        field.focus_from_pointer();
        return;
    };
    let end_is_empty = fields.end.is_all_empty();
    let start_ends_empty = fields.start.ends_empty();
    let goes_back = end_is_empty && start_ends_empty;
    if goes_back {
        fields.start.focus_from_pointer();
        return;
    }
    fields.end.focus_from_pointer();
}

/// The picker's group (`Group`): it names the field, and a press on it
/// focuses the segment before the press.
#[component]
pub fn Group(
    /// Classes for the group.
    class: Option<String>,
    /// The inputs, and the button when it sits inside.
    children: Element,
) -> Element {
    let picker = use_context::<DatePickerState>();
    let core = picker.core;
    let field = use_context::<FieldContext>();
    let range_fields = try_use_context::<RangeFields>();
    let mark = use_aria_mark();
    let ring = use_focus_ring();
    let hover = use_hover(&mark, false);
    let press_start = use_callback(move |pointer: PressPointer| {
        let is_mouse = pointer == PressPointer::Mouse;
        if is_mouse {
            focus_group(field, range_fields);
        }
    });
    let press_end = use_callback(move |pointer: PressPointer| {
        let is_touch = matches!(pointer, PressPointer::Touch | PressPointer::Pen);
        if is_touch {
            focus_group(field, range_fields);
        }
    });
    use_press(
        &mark,
        PressOptions {
            prevent_focus_on_press: true,
            on_press_start: Some(press_start),
            on_press: Some(press_end),
            ..PressOptions::default()
        },
    );
    let within = use_callback(move |is_within: bool| {
        if is_within {
            ring.focus();
            return;
        }
        ring.blur();
        let is_open = *core.is_open.peek();
        if is_open {
            return;
        }
        core.commit_validation();
    });
    use_focus_within(&mark, within);
    let description = (core.description)();
    let value_description = use_description(description);
    let described_by = core.described_by(value_description.as_deref());
    let is_mounted = (core.is_mounted)();
    let group_mark = shown_mark(&mark, is_mounted);
    let anchor = core.anchor;
    rsx! {
        div {
            class: class_or(class, GROUP_CLASS),
            "data-rac": "",
            role: "group",
            id: core.group_id.cloned(),
            aria_labelledby: core.label_id.cloned(),
            aria_describedby: described_by,
            "data-react-aria-pressable": TRUE,
            "data-focus-within": flag(ring.is_focused()),
            "data-focus-visible": flag(ring.is_focus_visible()),
            "data-hovered": flag(hover.is_hovered()),
            "data-invalid": flag(core.is_invalid()),
            "data-ndekoui-aria": group_mark,
            "data-ndekoui-anchor": anchor.mark(),
            onmounted: move |event| anchor.on_mounted(event),
            {children}
        }
    }
}

/// The button that opens and closes the calendar (`Button` in a picker).
#[component]
pub fn Button(
    /// Classes for the button.
    class: Option<String>,
    /// The button's content.
    children: Element,
) -> Element {
    let picker = use_context::<DatePickerState>();
    let core = picker.core;
    let mark = use_aria_mark();
    let ring = use_focus_ring();
    let hover = use_hover(&mark, false);
    let toggle = use_callback(move |_: PressPointer| core.toggle());
    let press = use_press(
        &mark,
        PressOptions {
            on_press: Some(toggle),
            ..PressOptions::default()
        },
    );
    let description = (core.description)();
    let value_description = use_description(description);
    let described_by = core.described_by(value_description.as_deref());
    let id = core.button_id.cloned();
    let label_id = core.label_id.cloned();
    let labelled_by = format!("{id} {label_id}");
    let is_open = (core.is_open)();
    let is_mounted = (core.is_mounted)();
    let button_mark = shown_mark(&mark, is_mounted);
    rsx! {
        button {
            id,
            class: class_or(class, BUTTON_CLASS),
            "data-rac": "",
            r#type: "button",
            tabindex: "0",
            "data-react-aria-pressable": TRUE,
            aria_describedby: described_by,
            aria_label: CALENDAR_LABEL,
            aria_labelledby: labelled_by,
            "aria-haspopup": "dialog",
            "aria-expanded": is_open.to_string(),
            "data-pressed": flag(press.is_pressed()),
            "data-hovered": flag(hover.is_hovered()),
            "data-focused": flag(ring.is_focused()),
            "data-focus-visible": flag(ring.is_focus_visible()),
            "data-ndekoui-aria": button_mark,
            onfocus: move |_| ring.focus(),
            onblur: move |_| ring.blur(),
            {children}
        }
    }
}

/// The popover's style: its place, the point it grows from, and the room
/// it has down.
fn popover_style(anchored: AnchorPosition) -> String {
    let mut style = anchored.positioner_style();
    style.push_str(" max-height: var(--available-height);");
    let position = anchored.position();
    let Some(position) = position else {
        return style;
    };
    let anchor_point = format!(" --trigger-anchor-point: {};", position.transform_origin);
    style.push_str(&anchor_point);
    style
}

/// The popover below the picker's group (`Popover` in a picker): a modal
/// layer that Escape and a press outside close, drawn in a portal while it
/// shows.
#[component]
pub fn Popover(
    /// Classes for the popover.
    class: Option<String>,
    /// Pixels between the group and the popover.
    #[props(default = DEFAULT_OFFSET)]
    offset: f64,
    /// The dialog.
    children: Element,
) -> Element {
    let picker = use_context::<DatePickerState>();
    let core = picker.core;
    let is_open = (core.is_open)();
    let transition = use_transition_status(is_open);
    let options = PositionerOptions {
        side: Side::Bottom,
        side_offset: offset,
        align: Align::Start,
        ..PositionerOptions::default()
    };
    let anchored = use_anchor_position(options, Some(core.anchor));
    let popover_id = use_aria_id();
    let button_id = core.button_id.cloned();
    let on_dismiss = use_callback(move |_: Dismissal| core.close());
    use_dismiss(DismissOptions {
        open: is_open,
        popup_id: Some(popover_id.clone()),
        trigger_ids: vec![button_id.clone()],
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    let is_mounted = transition.is_mounted();
    use_focus_trap(FocusTrapOptions {
        open: is_open,
        mounted: is_mounted,
        popup_id: Some(popover_id.clone()),
        trigger_id: Some(button_id),
        ..FocusTrapOptions::new()
    });
    use_scroll_lock(is_open);
    if !is_mounted {
        return rsx! {};
    }
    let mounted = move |event: MountedEvent| {
        anchored.on_positioner_mounted(event);
        transition.on_mounted();
    };
    rsx! {
        Portal {
            div { "data-testid": "underlay", style: UNDERLAY_STYLE }
            FocusGuard {}
            div {
                id: popover_id,
                class: class_or(class, POPOVER_CLASS),
                "data-rac": "",
                "data-trigger": core.trigger_name,
                "data-placement": anchored.side().as_str(),
                "data-entering": transition.starting_style(),
                "data-exiting": transition.ending_style(),
                "data-ndekoui-positioner": anchored.positioner_mark(),
                "data-ndekoui-transition": transition.mark(),
                style: popover_style(anchored),
                opacity: anchored.positioner_opacity(),
                onmounted: mounted,
                button {
                    aria_label: DISMISS_LABEL,
                    tabindex: "-1",
                    style: DISMISS_STYLE,
                    onclick: move |_| core.close(),
                }
                {children}
                button {
                    aria_label: DISMISS_LABEL,
                    tabindex: "-1",
                    style: DISMISS_STYLE,
                    onclick: move |_| core.close(),
                }
            }
            FocusGuard {}
        }
    }
}

/// The dialog in the popover (`Dialog` in a picker), named by the button
/// and the label.
#[component]
pub fn Dialog(
    /// Classes for the dialog.
    class: Option<String>,
    /// The calendar.
    children: Element,
) -> Element {
    let picker = use_context::<DatePickerState>();
    let core = picker.core;
    let button_id = core.button_id.cloned();
    let label_id = core.label_id.cloned();
    let labelled_by = format!("{button_id} {label_id}");
    rsx! {
        div {
            role: "dialog",
            tabindex: "-1",
            id: core.dialog_id.cloned(),
            aria_labelledby: labelled_by,
            class: class_or(class, DIALOG_CLASS),
            "data-rac": "",
            {children}
        }
    }
}

/// The picker's errors, joined by a space, while its value is invalid
/// (`FieldError`).
#[component]
pub fn FieldError(
    /// Classes for the error.
    class: Option<String>,
) -> Element {
    let picker = use_context::<DatePickerState>();
    let core = picker.core;
    let is_invalid = core.is_invalid();
    if !is_invalid {
        return rsx! {};
    }
    let errors = core.errors.read();
    let text = errors.join(" ");
    rsx! {
        span {
            id: core.error_id.cloned(),
            class: class_or(class, FIELD_ERROR_CLASS),
            "slot": "errorMessage",
            "{text}"
        }
    }
}

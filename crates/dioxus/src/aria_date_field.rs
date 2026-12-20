use dioxus::prelude::*;
use ndekoui_core::aria_date_field::{
    DateFieldState, FieldKind, FieldSegment, GroupKey, KeyModifiers, SegmentKey, SegmentKind,
    ValueChange, described_by, group_key, segment_key, split_date_time,
};
pub use ndekoui_core::aria_date_field::{FieldValue, Granularity, HourCycle, TimeValue};
pub use ndekoui_core::date::CalendarDate;

use crate::aria_interactions::{
    PressOptions, PressPointer, TextInput, focus_into_view, is_mac, shown_mark, use_aria_id,
    use_aria_mark, use_focus_ring, use_focus_within, use_hover, use_press, use_text_input,
};
use crate::date::use_today;
use crate::description::use_description;
use crate::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce, clear_announcer};

const TRUE: &str = "true";

const DATE_FIELD_CLASS: &str = "react-aria-DateField";
const TIME_FIELD_CLASS: &str = "react-aria-TimeField";
const DATE_INPUT_CLASS: &str = "react-aria-DateInput";
const DATE_SEGMENT_CLASS: &str = "react-aria-DateSegment";
const LABEL_CLASS: &str = "react-aria-Label";

const GROUP_STYLE: &str = "unicode-bidi: isolate;";

const SEGMENT_STYLE: &str = "caret-color: transparent;";

const HIDDEN_DATE_INPUT_STYLE: &str = "border:0;clip:rect(0 0 0 0);clip-path:inset(50%);height:1px;margin:-1px;overflow:hidden;padding:0;position:fixed;width:1px;white-space:nowrap;top:0;left:0";

const HIDDEN_DATE_INPUT_STEP: &str = "60";

const HIDDEN_HOUR_INPUT_STEP: &str = "3600";

#[derive(Clone, Copy, Default)]
pub(crate) struct Clock {
    granularity: Granularity,
    hour_cycle: HourCycle,
}

const FALLBACK_TODAY: (i32, u32, u32) = (2000, 1, 1);

fn flag(is_set: bool) -> Option<&'static str> {
    is_set.then_some(TRUE)
}

pub(crate) const START_SLOT: &str = "start";

pub(crate) const END_SLOT: &str = "end";

#[derive(Clone, PartialEq)]
pub(crate) struct PickerField {
    pub(crate) input_id: Option<String>,
    pub(crate) field_label: Option<&'static str>,
    pub(crate) description: Memo<String>,
    pub(crate) described_by: Callback<Option<String>, Option<String>>,
    pub(crate) is_invalid: Memo<bool>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct RangeFields {
    pub(crate) start: FieldContext,
    pub(crate) end: FieldContext,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct FieldContext {
    pub(crate) state: Signal<DateFieldState>,
    pub(crate) label_id: CopyValue<String>,
    pub(crate) marks: Signal<Vec<Option<String>>>,
    pub(crate) focused: Signal<Option<usize>>,
    pub(crate) on_change: CopyValue<Option<Callback<Option<FieldValue>>>>,
    pub(crate) slot_ids: CopyValue<String>,
    pub(crate) is_mounted: Signal<bool>,
    pub(crate) picker: CopyValue<Option<PickerField>>,
}

impl FieldContext {
    fn change(&self, step: impl FnOnce(&mut DateFieldState) -> Option<ValueChange>) {
        let mut state = self.state;
        let change = step(&mut state.write());
        self.report(change);
    }

    fn report(&self, change: Option<ValueChange>) {
        let Some(ValueChange(value)) = change else {
            return;
        };
        let callback = *self.on_change.peek();
        if let Some(callback) = callback {
            callback.call(value);
        }
    }

    fn described_by(&self, value_description: Option<&str>) -> Option<String> {
        let is_mounted = (self.is_mounted)();
        let slot_ids = self.slot_ids.peek();
        let slots_pending = !is_mounted;
        let slots = slots_pending.then_some(slot_ids.as_str());
        let picker = self.picker.peek().clone();
        if let Some(picker) = picker {
            let description_id = value_description.map(str::to_string);
            let picker_ids = picker.described_by.call(description_id);
            return described_by(&[slots, picker_ids.as_deref()]);
        }
        described_by(&[value_description, slots])
    }

    fn is_invalid(&self) -> bool {
        let picker = self.picker.peek().clone();
        picker.is_some_and(|picker| (picker.is_invalid)())
    }

    fn field_label(&self) -> Option<&'static str> {
        let picker = self.picker.peek().clone();
        picker.and_then(|picker| picker.field_label)
    }

    pub(crate) fn is_all_empty(&self) -> bool {
        let segments = self.state.peek().segments();
        let mut editable = segments.iter().filter(|segment| segment.is_editable);
        editable.all(|segment| segment.is_placeholder)
    }

    pub(crate) fn ends_empty(&self) -> bool {
        let segments = self.state.peek().segments();
        let mut editable = segments.iter().filter(|segment| segment.is_editable);
        let last = editable.next_back();
        last.is_some_and(|segment| segment.is_placeholder)
    }

    fn focus_last(&self) {
        let marks = self.marks.peek();
        let last = marks.iter().flatten().last();
        if let Some(mark) = last {
            focus_into_view(mark);
        }
    }

    fn focus_beside(&self, from: usize, step: isize) -> bool {
        let marks = self.marks.peek();
        let mut index = from as isize + step;
        while index >= 0 {
            let Some(entry) = marks.get(index as usize) else {
                return false;
            };
            if let Some(mark) = entry {
                let mut focused = self.focused;
                focused.set(None);
                focus_into_view(mark);
                return true;
            }
            index += step;
        }
        false
    }

    fn focus_first(&self) {
        let marks = self.marks.peek();
        let first = marks.iter().flatten().next();
        if let Some(mark) = first {
            focus_into_view(mark);
        }
    }

    pub(crate) fn focus_from_pointer(&self) {
        let segments = self.state.peek().segments();
        let editable: Vec<(usize, bool)> = segments
            .iter()
            .enumerate()
            .filter(|(_, segment)| segment.is_editable)
            .map(|(index, segment)| (index, segment.is_placeholder))
            .collect();
        let Some(mut position) = editable.len().checked_sub(1) else {
            return;
        };
        while position > 0 {
            let is_empty = editable[position].1;
            let previous_is_empty = editable[position - 1].1;
            let goes_back = is_empty && previous_is_empty;
            if !goes_back {
                break;
            }
            position -= 1;
        }
        let index = editable[position].0;
        let marks = self.marks.peek();
        let mark = marks.get(index).cloned().flatten();
        if let Some(mark) = mark {
            focus_into_view(&mark);
        }
    }
}

fn modifiers_of(event: &KeyboardEvent) -> KeyModifiers {
    let held = event.modifiers();
    KeyModifiers {
        shift: held.shift(),
        alt: held.alt(),
        ctrl: held.ctrl(),
        meta: held.meta(),
    }
}

fn date_value(date: Option<CalendarDate>) -> Option<FieldValue> {
    date.map(FieldValue::Date)
}

fn time_value(time: Option<TimeValue>) -> Option<FieldValue> {
    time.map(FieldValue::Time)
}

fn fallback_today() -> CalendarDate {
    let (year, month, day) = FALLBACK_TODAY;
    let date = CalendarDate::new(year, month, day);
    date.unwrap_or_else(|| CalendarDate::from_days_since_epoch(0))
}

pub(crate) fn use_field(
    kind: FieldKind,
    clock: Clock,
    value: Option<Memo<Option<FieldValue>>>,
    default_value: Option<FieldValue>,
    on_change: Option<Callback<Option<FieldValue>>>,
) -> FieldContext {
    let today = use_today();
    let state = use_signal(|| {
        let controlled = value.map(|value| *value.peek());
        let start_value = controlled.unwrap_or(default_value);
        let start = DateFieldState::new(kind, start_value, fallback_today());
        start.with_clock(clock.granularity, clock.hour_cycle)
    });
    use_effect(move || {
        let Some(today) = today() else {
            return;
        };
        let mut state = state;
        state.write().set_today(today);
    });
    use_effect(move || {
        let Some(value) = value else {
            return;
        };
        let next = value();
        let mut state = state;
        let is_same = state.peek().value() == next;
        if !is_same {
            state.write().replace_value(next);
        }
    });
    let label_id = use_aria_id();
    let description_id = use_aria_id();
    let error_message_id = use_aria_id();
    let mut is_mounted = use_signal(|| false);
    use_effect(move || is_mounted.set(true));
    let context = use_hook(|| FieldContext {
        state,
        label_id: CopyValue::new(label_id),
        marks: Signal::new(Vec::new()),
        focused: Signal::new(None),
        on_change: CopyValue::new(on_change),
        slot_ids: CopyValue::new(format!("{description_id} {error_message_id}")),
        is_mounted,
        picker: CopyValue::new(None),
    });
    let mut stored = context.on_change;
    stored.set(on_change);
    use_context_provider(|| context)
}

#[component]
pub fn DateField(
    class: Option<String>,
    #[props(default)] granularity: Granularity,
    #[props(default)] hour_cycle: HourCycle,
    value: Option<ReadSignal<Option<CalendarDate>>>,
    default_value: Option<CalendarDate>,
    on_change: Option<EventHandler<Option<CalendarDate>>>,
    children: Element,
) -> Element {
    let controlled = use_memo(move || value.map(|value| date_value(value())));
    let is_controlled = value.is_some();
    let value = use_memo(move || controlled().flatten());
    let changed = use_callback(move |next: Option<FieldValue>| {
        let day = match next {
            Some(FieldValue::Date(day)) => Some(day),
            Some(FieldValue::DateTime(day, _)) => Some(day),
            _ => None,
        };
        if let Some(on_change) = on_change {
            on_change.call(day);
        }
    });
    let value = is_controlled.then_some(value);
    let clock = Clock {
        granularity,
        hour_cycle,
    };
    let context = use_field(
        FieldKind::Date,
        clock,
        value,
        date_value(default_value),
        Some(changed),
    );
    let class = class.unwrap_or_else(|| DATE_FIELD_CLASS.to_string());
    rsx! {
        div { class, "data-rac": "", {children} }
        HiddenDateInput { context }
    }
}

#[component]
pub fn TimeField(
    class: Option<String>,
    value: Option<ReadSignal<Option<TimeValue>>>,
    default_value: Option<TimeValue>,
    on_change: Option<EventHandler<Option<TimeValue>>>,
    children: Element,
) -> Element {
    let controlled = use_memo(move || value.map(|value| time_value(value())));
    let is_controlled = value.is_some();
    let value = use_memo(move || controlled().flatten());
    let changed = use_callback(move |next: Option<FieldValue>| {
        let time = match next {
            Some(FieldValue::Time(time)) => Some(time),
            _ => None,
        };
        if let Some(on_change) = on_change {
            on_change.call(time);
        }
    });
    let value = is_controlled.then_some(value);
    use_field(
        FieldKind::Time,
        Clock::default(),
        value,
        time_value(default_value),
        Some(changed),
    );
    let class = class.unwrap_or_else(|| TIME_FIELD_CLASS.to_string());
    rsx! {
        div { class, "data-rac": "", {children} }
    }
}

#[component]
pub fn Label(class: Option<String>, children: Element) -> Element {
    let context = use_context::<FieldContext>();
    let class = class.unwrap_or_else(|| LABEL_CLASS.to_string());
    let id = context.label_id.peek().clone();
    rsx! {
        span { id, class, onclick: move |_| context.focus_first(), {children} }
    }
}

fn hidden_input_kind(granularity: Granularity) -> (&'static str, &'static str) {
    match granularity {
        Granularity::Day => ("date", HIDDEN_DATE_INPUT_STEP),
        Granularity::Hour => ("datetime-local", HIDDEN_HOUR_INPUT_STEP),
        Granularity::Minute => ("datetime-local", HIDDEN_DATE_INPUT_STEP),
    }
}

#[component]
pub(crate) fn HiddenDateInput(context: FieldContext) -> Element {
    let value = context.state.read().input_value();
    let granularity = context.state.peek().granularity();
    let (input_type, step) = hidden_input_kind(granularity);
    let fill = move |event: FormEvent| {
        let filled = event.value();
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
    rsx! {
        div {
            "aria-hidden": TRUE,
            "data-a11y-ignore": "aria-hidden-focus",
            "data-react-aria-prevent-focus": TRUE,
            "data-testid": "hidden-dateinput-container",
            style: HIDDEN_DATE_INPUT_STYLE,
            input {
                form: "",
                step,
                tabindex: "-1",
                r#type: input_type,
                value,
                oninput: fill,
            }
        }
    }
}

fn focus_across(fields: Option<RangeFields>, slot: Option<&str>, action: GroupKey) {
    let Some(fields) = fields else {
        return;
    };
    let is_start = slot == Some(START_SLOT);
    let is_end = slot == Some(END_SLOT);
    let leaves_start = is_start && action == GroupKey::Next;
    if leaves_start {
        fields.end.focus_first();
        return;
    }
    let leaves_end = is_end && action == GroupKey::Previous;
    if leaves_end {
        fields.start.focus_last();
    }
}

fn use_field_for(slot: Option<&str>) -> FieldContext {
    let fields = try_use_context::<RangeFields>();
    let field = use_context::<FieldContext>();
    let is_end = slot == Some(END_SLOT);
    let end = fields.filter(|_| is_end);
    if let Some(fields) = end {
        return fields.end;
    }
    field
}

fn box_role(in_picker: bool) -> &'static str {
    if in_picker {
        return "presentation";
    }
    "group"
}

fn box_id(picker: Option<&PickerField>, own: String) -> Option<String> {
    let Some(picker) = picker else {
        return Some(own);
    };
    picker.input_id.clone()
}

fn description_text(picker: Option<&PickerField>, own: String) -> String {
    let Some(picker) = picker else {
        return own;
    };
    (picker.description)()
}

#[component]
pub fn DateInput(
    class: Option<String>,
    segment_class: Option<String>,
    field_slot: Option<&'static str>,
) -> Element {
    let context = use_field_for(field_slot);
    use_context_provider(|| context);
    let range_fields = try_use_context::<RangeFields>();
    let picker = context.picker.peek().clone();
    let in_picker = picker.is_some();
    let class = class.unwrap_or_else(|| DATE_INPUT_CLASS.to_string());
    let segment_class = segment_class.unwrap_or_else(|| DATE_SEGMENT_CLASS.to_string());
    let group_id = use_aria_id();
    let mark = use_aria_mark();
    let ring = use_focus_ring();
    let hover = use_hover(&mark, false);
    let press_start = use_callback(move |pointer: PressPointer| {
        let is_mouse = pointer == PressPointer::Mouse;
        if is_mouse {
            context.focus_from_pointer();
        }
    });
    let press_end = use_callback(move |pointer: PressPointer| {
        let is_touch = matches!(pointer, PressPointer::Touch | PressPointer::Pen);
        if is_touch {
            context.focus_from_pointer();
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
        context.change(DateFieldState::confirm_placeholder);
    });
    use_focus_within(&mark, within);
    let key_down = move |event: KeyboardEvent| {
        let modifiers = modifiers_of(&event);
        let key = event.key().to_string();
        let Some(action) = group_key(&key, modifiers) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        let Some(from) = *context.focused.peek() else {
            return;
        };
        let step = match action {
            GroupKey::Previous => -1,
            GroupKey::Next => 1,
        };
        let moved = context.focus_beside(from, step);
        if !moved {
            focus_across(range_fields, field_slot, action);
        }
    };
    let state = context.state.read();
    let own_description = state.description();
    let input_value = state.input_value();
    let count = state.segments().len();
    drop(state);
    let description = description_text(picker.as_ref(), own_description);
    let value_description = use_description(description);
    let described_by = context.described_by(value_description.as_deref());
    let box_described_by = described_by.clone().filter(|_| !in_picker);
    let labelled_by = context.label_id.peek().clone();
    let box_labelled_by = (!in_picker).then_some(labelled_by);
    let id = box_id(picker.as_ref(), group_id);
    let is_invalid = context.is_invalid();
    let is_mounted = (context.is_mounted)();
    let group_mark = shown_mark(&mark, is_mounted);
    let title = is_mounted.then_some("");
    let shows_ring = ring.is_focus_visible();
    rsx! {
        div {
            class,
            "data-rac": "",
            role: box_role(in_picker),
            id,
            "slot": field_slot,
            aria_labelledby: box_labelled_by,
            aria_describedby: box_described_by,
            "data-react-aria-pressable": TRUE,
            style: GROUP_STYLE,
            "data-focus-within": flag(ring.is_focused()),
            "data-hovered": flag(hover.is_hovered()),
            "data-focus-visible": flag(shows_ring),
            "data-invalid": flag(is_invalid),
            "data-ndekoui-aria": group_mark,
            onkeydown: key_down,
            for index in 0..count {
                Segment {
                    key: "{index}",
                    index,
                    class: segment_class.clone(),
                    described_by: described_by.clone(),
                }
            }
        }
        input {
            class: "",
            "data-rac": "",
            hidden: true,
            title,
            r#type: "text",
            value: input_value,
        }
    }
}

#[component]
fn Segment(index: usize, class: String, described_by: Option<String>) -> Element {
    let context = use_context::<FieldContext>();
    let segment = segment_at(&context.state.read(), index);
    let Some(segment) = segment else {
        return rsx! {};
    };
    let is_literal = segment.kind == SegmentKind::Literal;
    if is_literal {
        return rsx! {
            span {
                "aria-hidden": TRUE,
                class,
                "data-rac": "",
                "data-type": "literal",
                "{segment.text}"
            }
        };
    }
    rsx! {
        EditableSegment {
            index,
            kind: segment.kind,
            class,
            described_by,
        }
    }
}

fn segment_at(state: &DateFieldState, index: usize) -> Option<FieldSegment> {
    let segments = state.segments();
    segments.get(index).cloned()
}

fn value_text_at(state: &DateFieldState, index: usize) -> Option<String> {
    let segment = segment_at(state, index)?;
    Some(segment.value_text)
}

fn first_editable_index(state: &DateFieldState) -> Option<usize> {
    let segments = state.segments();
    segments.iter().position(|segment| segment.is_editable)
}

#[component]
fn EditableSegment(
    index: usize,
    kind: SegmentKind,
    class: String,
    described_by: Option<String>,
) -> Element {
    let context = use_context::<FieldContext>();
    let id = use_aria_id();
    let mark = use_aria_mark();
    let ring = use_focus_ring();
    let hover = use_hover(&mark, false);
    let entered = use_hook(|| CopyValue::new(String::new()));
    let last_text = use_hook(|| CopyValue::new(None::<Option<String>>));
    let mark_value = mark.value();
    use_effect(move || {
        let mut marks = context.marks;
        let mut list = marks.write();
        let is_short = list.len() <= index;
        if is_short {
            list.resize(index + 1, None);
        }
        list[index] = Some(mark_value.clone());
    });
    use_drop(move || {
        let was_focused = *context.focused.peek() == Some(index);
        let mut marks = context.marks;
        if let Some(entry) = marks.write().get_mut(index) {
            *entry = None;
        }
        if !was_focused {
            return;
        }
        let moved_back = context.focus_beside(index, -1);
        if !moved_back {
            context.focus_beside(index, 1);
        }
    });
    use_effect(move || {
        let current = value_text_at(&context.state.read(), index);
        let mut stored = last_text;
        let previous = stored.replace(Some(current.clone()));
        let Some(previous) = previous else {
            return;
        };
        let changed = previous != current;
        let is_focused = *context.focused.peek() == Some(index);
        let announces = changed && is_focused;
        let Some(current) = current.filter(|_| announces) else {
            return;
        };
        clear_announcer(Politeness::Assertive);
        announce(&current, Politeness::Assertive, DEFAULT_TIMEOUT_MS);
    });
    let type_text = move |data: &str| {
        let mut state = context.state;
        let typed = state.write().type_text(kind, &entered.peek(), data);
        let mut stored = entered;
        stored.set(typed.entered);
        context.report(typed.change);
        if typed.focus_next {
            context.focus_beside(index, 1);
        }
    };
    let erase = move || {
        let mut state = context.state;
        let erased = state.write().erase(kind);
        if let Some(kept) = erased.entered {
            let mut stored = entered;
            stored.set(kept);
        }
        if erased.focus_previous {
            context.focus_beside(index, -1);
        }
        context.report(erased.change);
    };
    let on_input = use_callback(move |input: TextInput| {
        if input.is_composed {
            let data = input.data.unwrap_or_default();
            let is_period_letter = is_day_period_letter(&data);
            if is_period_letter {
                type_text(&data);
            }
            return;
        }
        match input.input_type.as_str() {
            "deleteContentBackward" | "deleteContentForward" => {
                let erases = context.state.peek().erases_on_delete_input(kind);
                if erases {
                    erase();
                }
            }
            "insertCompositionText" => {}
            _ => {
                if let Some(data) = input.data {
                    type_text(&data);
                }
            }
        }
    });
    use_text_input(&mark, on_input);
    let key_down = move |event: KeyboardEvent| {
        let is_composing = event.is_composing();
        if is_composing {
            return;
        }
        let modifiers = modifiers_of(&event);
        let key = event.key().to_string();
        let action = segment_key(&key, modifiers, is_mac());
        let Some(action) = action else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        run_segment_key(&context, kind, action, entered, erase);
    };
    let focus = move |_: FocusEvent| {
        let mut stored = entered;
        stored.set(String::new());
        let mut focused = context.focused;
        focused.set(Some(index));
        ring.focus();
    };
    let blur = move |_: FocusEvent| {
        let mut focused = context.focused;
        let was_this = *focused.peek() == Some(index);
        if was_this {
            focused.set(None);
        }
        ring.blur();
    };
    let segment = segment_at(&context.state.read(), index);
    let Some(segment) = segment else {
        return rsx! {};
    };
    let label_id = context.label_id.peek().clone();
    let labelled_by = format!("{id} {label_id}");
    let label = segment_label(kind, context.field_label());
    let is_invalid = context.is_invalid();
    let first_editable = first_editable_index(&context.state.read());
    let is_first = first_editable == Some(index);
    let described_by = described_by.filter(|_| is_first);
    let input_mode = kind.is_numeric().then_some("numeric");
    let value_now = segment.value.map(|value| value.to_string());
    let value_min = segment.min.map(|value| value.to_string());
    let value_max = segment.max.map(|value| value.to_string());
    let shows_ring = ring.is_focus_visible();
    let is_mounted = (context.is_mounted)();
    let segment_mark = shown_mark(&mark, is_mounted);
    rsx! {
        span {
            class,
            id,
            role: "spinbutton",
            aria_label: label,
            aria_labelledby: labelled_by,
            aria_describedby: described_by,
            aria_valuenow: value_now,
            aria_valuetext: segment.value_text.clone(),
            aria_valuemin: value_min,
            aria_valuemax: value_max,
            "autocorrect": "off",
            contenteditable: TRUE,
            spellcheck: "false",
            "enterkeyhint": "next",
            inputmode: input_mode,
            tabindex: "0",
            style: SEGMENT_STYLE,
            "data-rac": "",
            "data-placeholder": flag(segment.is_placeholder),
            "data-type": kind.data_type(),
            "data-hovered": flag(hover.is_hovered()),
            "data-focused": flag(ring.is_focused()),
            "data-focus-visible": flag(shows_ring),
            "data-ndekoui-aria": segment_mark,
            "aria-invalid": flag(is_invalid),
            "data-invalid": flag(is_invalid),
            onkeydown: key_down,
            onfocus: focus,
            onblur: blur,
            "{segment.text}"
        }
    }
}

fn segment_label(kind: SegmentKind, field_label: Option<&str>) -> String {
    let name = kind.display_name();
    let Some(field_label) = field_label else {
        return format!("{name}, ");
    };
    format!("{name}, {field_label}, ")
}

fn run_segment_key(
    context: &FieldContext,
    kind: SegmentKind,
    action: SegmentKey,
    entered: CopyValue<String>,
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
    let mut stored = entered;
    stored.set(String::new());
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

fn is_day_period_letter(data: &str) -> bool {
    let lower = data.to_lowercase();
    let is_empty = lower.is_empty();
    let starts_am = "am".starts_with(&lower);
    let starts_pm = "pm".starts_with(&lower);
    let is_letter = starts_am || starts_pm;
    !is_empty && is_letter
}

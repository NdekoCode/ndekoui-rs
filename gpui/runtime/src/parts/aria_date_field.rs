//! A date or a time typed part by part: month, day, year, hour, minute.

use gpui::{FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, Role};
pub use ndekoui_core::aria_date_field::*;
pub use ndekoui_core::date::CalendarDate;

use crate::aria_calendar::{modifiers_of, use_contact, use_focus_watch};
use crate::component;
use crate::component::Key;
use crate::control::text_of;
use crate::date::use_today;
use crate::keyboard::web_key;
use crate::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce, clear_announcer};
use crate::prelude::*;

pub(crate) const START_SLOT: &str = "start";

pub(crate) const END_SLOT: &str = "end";

/// Marks that say which way to read the time. The font has no drawing for them.
/// The marks that set the reading direction, and the space a page drops at the ends of a text.
const UNSEEN: [char; 3] = ['\u{2066}', '\u{2069}', ' '];

#[derive(Clone, Copy, Default)]
pub(crate) struct Clock {
    pub granularity: Granularity,
    pub hour_cycle: HourCycle,
}

/// What a date picker says of the field inside it.
#[derive(Clone)]
pub(crate) struct PickerField {
    pub field_label: Option<&'static str>,
    pub description: String,
    pub is_invalid: bool,
}

#[derive(Clone)]
pub(crate) struct RangeFields {
    pub start: FieldContext,
    pub end: FieldContext,
}

#[derive(Clone)]
pub(crate) struct FieldContext {
    pub state: Signal<DateFieldState>,
    pub label: Signal<Option<SharedString>>,
    pub picker: Option<PickerField>,
    /// The parts that take the focus, by place. The others hold nothing.
    handles: CopyValue<Vec<Option<FocusHandle>>>,
    focused: Signal<Option<usize>>,
    on_change: Callback<Option<FieldValue>>,
}

impl FieldContext {
    fn change(&self, step: impl FnOnce(&mut DateFieldState) -> Option<ValueChange>) {
        let change = self.state.with_mut(step);
        self.report(change);
    }

    fn report(&self, change: Option<ValueChange>) {
        if let Some(ValueChange(value)) = change {
            self.on_change.call(value);
        }
    }

    fn is_invalid(&self) -> bool {
        let picker = self.picker.as_ref();
        picker.is_some_and(|picker| picker.is_invalid)
    }

    /// The place of each part to fill in, and whether it is still empty.
    fn editable_places(&self) -> Vec<(usize, bool)> {
        let segments = self.state.peek().segments();
        let mut places = Vec::new();
        for (index, segment) in segments.iter().enumerate() {
            if segment.is_editable {
                places.push((index, segment.is_placeholder));
            }
        }
        places
    }

    pub fn is_all_empty(&self) -> bool {
        let places = self.editable_places();
        places.iter().all(|(_, is_empty)| *is_empty)
    }

    pub fn ends_empty(&self) -> bool {
        let places = self.editable_places();
        places.last().is_some_and(|(_, is_empty)| *is_empty)
    }

    fn focus_place(&self, index: usize, window: &mut Window, cx: &mut App) -> bool {
        let handles = self.handles.get();
        let handle = handles.get(index).cloned().flatten();
        let Some(handle) = handle else {
            return false;
        };
        handle.focus(window, cx);
        true
    }

    pub fn focus_first(&self, window: &mut Window, cx: &mut App) {
        if let Some((index, _)) = self.editable_places().first() {
            self.focus_place(*index, window, cx);
        }
    }

    fn focus_last(&self, window: &mut Window, cx: &mut App) {
        if let Some((index, _)) = self.editable_places().last() {
            self.focus_place(*index, window, cx);
        }
    }

    fn focus_beside(
        &self,
        from: usize,
        direction: GroupKey,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let places = self.editable_places();
        let mut indexes = places.iter().map(|(index, _)| *index);
        let beside = match direction {
            GroupKey::Previous => indexes.rfind(|index| *index < from),
            GroupKey::Next => indexes.find(|index| *index > from),
        };
        let Some(beside) = beside else {
            return false;
        };
        self.focus_place(beside, window, cx)
    }

    /// A press beside the parts goes to the first of the empty ones at the end.
    pub fn focus_from_pointer(&self, window: &mut Window, cx: &mut App) {
        let places = self.editable_places();
        let Some(mut position) = places.len().checked_sub(1) else {
            return;
        };
        while position > 0 {
            let (_, is_empty) = places[position];
            let (_, previous_is_empty) = places[position - 1];
            let goes_back = is_empty && previous_is_empty;
            if !goes_back {
                break;
            }
            position -= 1;
        }
        let (index, _) = places[position];
        self.focus_place(index, window, cx);
    }
}

pub(crate) struct FieldOptions {
    pub kind: FieldKind,
    pub clock: Clock,
    /// None when the caller does not hold the value.
    pub value: Option<Option<FieldValue>>,
    pub default_value: Option<FieldValue>,
    pub on_change: Callback<Option<FieldValue>>,
}

#[track_caller]
pub(crate) fn use_field(window: &mut Window, cx: &mut App, options: FieldOptions) -> FieldContext {
    let clock_day = use_today(window, cx).get();
    let today = clock_day.unwrap_or_else(|| CalendarDate::from_days_since_epoch(0));
    let first_value = options.value.unwrap_or(options.default_value);
    let clock = options.clock;
    let state = use_signal(window, cx, || {
        let start = DateFieldState::new(options.kind, first_value, today);
        start.with_clock(clock.granularity, clock.hour_cycle)
    });
    if let Some(next) = options.value {
        let is_same = state.peek().value() == next;
        if !is_same {
            state.with_mut(|state| state.replace_value(next));
        }
    }
    FieldContext {
        state,
        label: use_signal(window, cx, || None),
        picker: None,
        handles: use_hook(window, cx, || CopyValue::new(Vec::new())),
        focused: use_signal(window, cx, || None),
        on_change: options.on_change,
    }
}

pub(crate) fn day_of(value: Option<FieldValue>) -> Option<CalendarDate> {
    match value {
        Some(FieldValue::Date(day) | FieldValue::DateTime(day, _)) => Some(day),
        _ => None,
    }
}

pub struct DateField {
    key: Key,
    granularity: Granularity,
    hour_cycle: HourCycle,
    value: Option<ReadSignal<Option<CalendarDate>>>,
    default_value: Option<CalendarDate>,
    on_change: Option<EventHandler<Option<CalendarDate>>>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DateField);
crate::default_new!(DateField);

impl DateField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            granularity: Granularity::default(),
            hour_cycle: HourCycle::default(),
            value: None,
            default_value: None,
            on_change: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn granularity(mut self, granularity: Granularity) -> Self {
        self.granularity = granularity;
        self
    }

    pub fn hour_cycle(mut self, hour_cycle: HourCycle) -> Self {
        self.hour_cycle = hour_cycle;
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

    pub fn on_change(mut self, on_change: impl Fn(Option<CalendarDate>) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for DateField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DateField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_change = self.on_change;
        let report = move |next: Option<FieldValue>| {
            if let Some(on_change) = &on_change {
                on_change.call(day_of(next));
            }
        };
        let options = FieldOptions {
            kind: FieldKind::Date,
            clock: Clock {
                granularity: self.granularity,
                hour_cycle: self.hour_cycle,
            },
            value: self.value.map(|value| value.get().map(FieldValue::Date)),
            default_value: self.default_value.map(FieldValue::Date),
            on_change: Callback::from(report),
        };
        let context = use_field(window, cx, options);
        provide(context, div().look(self.look).children(self.children))
    }
}

pub struct TimeField {
    key: Key,
    value: Option<ReadSignal<Option<TimeValue>>>,
    default_value: Option<TimeValue>,
    on_change: Option<EventHandler<Option<TimeValue>>>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(TimeField);
crate::default_new!(TimeField);

impl TimeField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: None,
            default_value: None,
            on_change: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn value(mut self, value: ReadSignal<Option<TimeValue>>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: TimeValue) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Option<TimeValue>) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimeField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_change = self.on_change;
        let report = move |next: Option<FieldValue>| {
            let time = match next {
                Some(FieldValue::Time(time)) => Some(time),
                _ => None,
            };
            if let Some(on_change) = &on_change {
                on_change.call(time);
            }
        };
        let options = FieldOptions {
            kind: FieldKind::Time,
            clock: Clock::default(),
            value: self.value.map(|value| value.get().map(FieldValue::Time)),
            default_value: self.default_value.map(FieldValue::Time),
            on_change: Callback::from(report),
        };
        let context = use_field(window, cx, options);
        provide(context, div().look(self.look).children(self.children))
    }
}

/// Its text names the field for a screen reader. A press goes to the first part.
pub struct Label {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Label);
crate::default_new!(Label);

impl Label {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Label {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Label {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<FieldContext>(window, cx);
        let mut children = self.children;
        let text = text_of(&mut children);
        let is_same = *context.label.peek() == text;
        if !is_same {
            context.label.set(text);
        }
        div()
            .id("label")
            .on_click(move |_, window, cx| context.focus_first(window, cx))
            .look(self.look)
            .children(children)
    }
}

fn field_for(slot: Option<&str>, window: &mut Window, cx: &mut App) -> FieldContext {
    let field = use_context::<FieldContext>(window, cx);
    let fields = try_use_context::<RangeFields>(window, cx);
    let is_end = slot == Some(END_SLOT);
    let end = fields.filter(|_| is_end);
    end.map_or(field, |fields| fields.end)
}

/// The arrows go on from the first date of a range to the second one, and back.
fn focus_across(
    fields: Option<&RangeFields>,
    slot: Option<&str>,
    action: GroupKey,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(fields) = fields else {
        return;
    };
    let leaves_start = slot == Some(START_SLOT) && action == GroupKey::Next;
    if leaves_start {
        fields.end.focus_first(window, cx);
        return;
    }
    let leaves_end = slot == Some(END_SLOT) && action == GroupKey::Previous;
    if leaves_end {
        fields.start.focus_last(window, cx);
    }
}

pub struct DateInput {
    key: Key,
    segment_look: Look,
    field_slot: Option<&'static str>,
    look: Look,
}

component!(DateInput);
crate::default_new!(DateInput);

impl DateInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            segment_look: Look::new(),
            field_slot: None,
            look: Look::new(),
        }
    }

    pub fn segment_look(mut self, segment_look: Look) -> Self {
        self.segment_look = segment_look;
        self
    }

    pub fn field_slot(mut self, field_slot: &'static str) -> Self {
        self.field_slot = Some(field_slot);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for DateInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let slot = self.field_slot;
        let context = field_for(slot, window, cx);
        let range_fields = try_use_context::<RangeFields>(window, cx);
        let contact = use_contact(window, cx);
        let was_within = use_hook(window, cx, || CopyValue::new(false));
        let focused = context.focused.get();
        let is_within = focused.is_some();
        let has_left = was_within.get() && !is_within;
        was_within.set(is_within);
        if has_left {
            context.change(DateFieldState::confirm_placeholder);
        }
        let segments = context.state.get().segments();
        context.handles.set(vec![None; segments.len()]);
        leave_lost_part(&context, &segments, focused, window, cx);
        let is_invalid = context.is_invalid();
        let shows_ring = is_within && window.last_input_was_keyboard();
        let first_editable = segments.iter().position(|segment| segment.is_editable);
        let parts = segments.into_iter().enumerate();
        let parts = parts.map(|(index, segment)| {
            if !segment.is_editable {
                return literal_view(&segment.text, self.segment_look.clone());
            }
            let part = EditableSegment {
                key: Key::here().named(segment.kind.data_type()),
                context: context.clone(),
                index,
                segment,
                is_first: first_editable == Some(index),
                look: self.segment_look.clone(),
            };
            part.into_any_element()
        });
        let parts: Vec<AnyElement> = parts.collect();
        let pressed = context.clone();
        let keyed = context.clone();
        let mut group = div().id(slot.unwrap_or("date-input"));
        // Inside a picker the group around the field already has the role and the name.
        if context.picker.is_none() {
            group = group.role(Role::Group);
            if let Some(label) = context.label.get() {
                group = group.aria_label(label);
            }
        }
        let group = group
            .on_mouse_down(MouseButton::Left, move |_: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
                pressed.focus_from_pointer(window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = web_key(&event.keystroke);
                let modifiers = modifiers_of(event.keystroke.modifiers);
                let Some(action) = group_key(&key, modifiers) else {
                    return;
                };
                cx.stop_propagation();
                let Some(from) = keyed.focused.get() else {
                    return;
                };
                let has_moved = keyed.focus_beside(from, action, window, cx);
                if !has_moved {
                    focus_across(range_fields.as_ref(), slot, action, window, cx);
                }
            })
            .flex()
            .look(self.look)
            .data("focus-within", is_within)
            .data("focus-visible", shows_ring)
            .data("invalid", is_invalid)
            .children(parts);
        contact.follow(group, false, |_| {})
    }
}

/// The part that had the focus can go away, as the era does: its neighbour takes the focus.
fn leave_lost_part(
    context: &FieldContext,
    segments: &[FieldSegment],
    focused: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(index) = focused else {
        return;
    };
    let is_there = segments
        .get(index)
        .is_some_and(|segment| segment.is_editable);
    if is_there {
        return;
    }
    let context = context.clone();
    window.defer(cx, move |window, cx| {
        context.focus_beside(index, GroupKey::Previous, window, cx);
    });
}

fn literal_view(text: &str, look: Look) -> AnyElement {
    let shown = text.trim_matches(UNSEEN);
    if shown.is_empty() {
        return div().into_any_element();
    }
    div()
        .look(look)
        .data("type=literal", true)
        .child(shown.to_string())
        .into_any_element()
}

struct EditableSegment {
    key: Key,
    context: FieldContext,
    index: usize,
    segment: FieldSegment,
    is_first: bool,
    look: Look,
}

component!(EditableSegment);

/// One part of the field and the digits typed in it so far.
#[derive(Clone)]
struct Part {
    context: FieldContext,
    index: usize,
    kind: SegmentKind,
    entered: CopyValue<String>,
}

impl Part {
    fn type_text(&self, text: &str, window: &mut Window, cx: &mut App) {
        let entered = self.entered.get();
        let typed = self
            .context
            .state
            .with_mut(|state| state.type_text(self.kind, &entered, text));
        self.entered.set(typed.entered);
        self.context.report(typed.change);
        if typed.focus_next {
            self.context
                .focus_beside(self.index, GroupKey::Next, window, cx);
        }
    }

    fn erase(&self, window: &mut Window, cx: &mut App) {
        let erased = self.context.state.with_mut(|state| state.erase(self.kind));
        if let Some(kept) = erased.entered {
            self.entered.set(kept);
        }
        if erased.focus_previous {
            self.context
                .focus_beside(self.index, GroupKey::Previous, window, cx);
        }
        self.context.report(erased.change);
    }

    fn run(&self, action: SegmentKey, window: &mut Window, cx: &mut App) {
        let kind = self.kind;
        match action {
            SegmentKey::Erase => {
                self.erase(window, cx);
                return;
            }
            SegmentKey::SelectAll => return,
            _ => {}
        }
        self.entered.set(String::new());
        self.context.change(|state| match action {
            SegmentKey::Increment => state.increment(kind),
            SegmentKey::Decrement => state.decrement(kind),
            SegmentKey::IncrementPage => state.increment_page(kind),
            SegmentKey::DecrementPage => state.decrement_page(kind),
            SegmentKey::DecrementToMin => state.decrement_to_min(kind),
            SegmentKey::IncrementToMax => state.increment_to_max(kind),
            SegmentKey::Erase | SegmentKey::SelectAll => None,
        });
    }

    fn press_key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let key = web_key(&event.keystroke);
        let modifiers = modifiers_of(event.keystroke.modifiers);
        let is_mac = cfg!(target_os = "macos");
        if let Some(action) = segment_key(&key, modifiers, is_mac) {
            cx.stop_propagation();
            self.run(action, window, cx);
            return;
        }
        let holds_command = modifiers.ctrl || modifiers.meta;
        let typed = event.keystroke.key_char.as_deref();
        let typed = typed.filter(|text| !text.contains(char::is_control));
        let Some(text) = typed.filter(|_| !holds_command) else {
            return;
        };
        cx.stop_propagation();
        self.type_text(text, window, cx);
    }
}

impl EditableSegment {
    fn label(&self) -> String {
        let name = self.segment.kind.display_name();
        let picker = self.context.picker.as_ref();
        let field_label = picker.and_then(|picker| picker.field_label);
        let mut words = vec![name.to_string()];
        words.extend(field_label.map(str::to_string));
        words.extend(self.context.label.get().map(|label| label.to_string()));
        words.join(", ")
    }

    fn description(&self) -> String {
        if !self.is_first {
            return String::new();
        }
        let Some(picker) = &self.context.picker else {
            return self.context.state.get().description();
        };
        picker.description.clone()
    }

    fn follow_focus(&self, is_gained: bool, is_lost: bool, entered: CopyValue<String>) {
        if is_gained {
            entered.set(String::new());
            self.context.focused.set(Some(self.index));
            return;
        }
        let holds = self.context.focused.get() == Some(self.index);
        if is_lost && holds {
            self.context.focused.set(None);
        }
    }

    fn speak(&self, last_text: CopyValue<String>) {
        let text = &self.segment.value_text;
        let has_changed = last_text.get() != *text;
        if !has_changed {
            return;
        }
        last_text.set(text.clone());
        let is_focused = self.context.focused.get() == Some(self.index);
        if is_focused {
            clear_announcer(Politeness::Assertive);
            announce(text, Politeness::Assertive, DEFAULT_TIMEOUT_MS);
        }
    }
}

impl RenderOnce for EditableSegment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = use_focus_watch(window, cx);
        let contact = use_contact(window, cx);
        let entered = use_hook(window, cx, || CopyValue::new(String::new()));
        let first_text = self.segment.value_text.clone();
        let last_text = use_hook(window, cx, || CopyValue::new(first_text));
        let index = self.index;
        let own_handle = focus.handle.clone();
        self.context.handles.with_mut(|handles| {
            if let Some(place) = handles.get_mut(index) {
                *place = Some(own_handle);
            }
        });
        self.follow_focus(focus.is_gained(), focus.is_lost(), entered);
        self.speak(last_text);
        let label = self.label();
        let description = self.description();
        let is_invalid = self.context.is_invalid();
        let shows_ring = focus.has_focus && window.last_input_was_keyboard();
        let segment = self.segment;
        let part = Part {
            context: self.context,
            index,
            kind: segment.kind,
            entered,
        };
        let mut element = div()
            .id("segment")
            .role(Role::SpinButton)
            .aria_label(label)
            .aria_value(segment.value_text)
            .aria_description(description);
        if let Some(value) = segment.value {
            element = element.aria_numeric_value(f64::from(value));
        }
        if let (Some(min), Some(max)) = (segment.min, segment.max) {
            element = element
                .aria_min_numeric_value(f64::from(min))
                .aria_max_numeric_value(f64::from(max));
        }
        let handle = focus.handle.clone();
        let element = element
            .track_focus(&focus.in_order(true))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
                handle.focus(window, cx);
            })
            .on_key_down(move |event, window, cx| part.press_key(event, window, cx))
            .look(self.look)
            .data("placeholder", segment.is_placeholder)
            .data("focused", focus.has_focus)
            .data("focus-visible", shows_ring)
            .data("invalid", is_invalid)
            .data("aria-invalid", is_invalid)
            .child(segment.text);
        contact.follow(element, false, |_| {})
    }
}

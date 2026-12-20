use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::event::on;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::aria_calendar::CalendarRange;
use ndekoui_core::aria_date_field::{FieldKind, FieldValue, described_by};
use ndekoui_core::aria_date_picker::{
    CALENDAR_LABEL, END_DATE_LABEL, START_DATE_LABEL, range_description, range_errors,
};
use ndekoui_core::date::CalendarDate;
use ndekoui_core::popup::{InteractionType, OpenChangeReason};
use ndekoui_core::position::{Align, PositionerOptions, Side};
use web_sys::{Element, Event, Node};

use crate::aria_date_field::{
    Clock, FieldContext, HiddenDateInput, PickerField, RangeFields, focus_from_pointer,
    is_from_segment, segments_in, use_field,
};
use crate::aria_interactions::{
    PressOptions, PressPointer, use_aria_id, use_focus_ring, use_hover, use_press,
};
use crate::description::use_description;
use crate::dismiss::{DismissOptions, use_dismiss};
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, use_focus_trap,
};
use crate::motion::{TransitionPresenceNode, use_transition_status};
use crate::portal::Portal;
use crate::position::{AnchorPosition, PositionNode, use_anchor_position};
use crate::scroll_lock::use_scroll_lock;

const TRUE: &str = "true";
const DATE_PICKER_CLASS: &str = "react-aria-DatePicker";
const DATE_RANGE_PICKER_CLASS: &str = "react-aria-DateRangePicker";
const GROUP_CLASS: &str = "react-aria-Group";
const BUTTON_CLASS: &str = "react-aria-Button";
const POPOVER_CLASS: &str = "react-aria-Popover";
const DIALOG_CLASS: &str = "react-aria-Dialog";
const FIELD_ERROR_CLASS: &str = "react-aria-FieldError";

const DATE_PICKER_TRIGGER: &str = "DatePicker";

const DATE_RANGE_PICKER_TRIGGER: &str = "DateRangePicker";

const DEFAULT_OFFSET: f64 = 8.0;

const UNDERLAY_STYLE: &str = "position: fixed; inset: 0px;";

const DISMISS_STYLE: &str = "border: 0px; clip: rect(0px, 0px, 0px, 0px); clip-path: inset(50%); height: 1px; margin: -1px; overflow: hidden; padding: 0px; position: absolute; width: 1px; white-space: nowrap;";

const DISMISS_LABEL: &str = "Dismiss";

const FOCUSED_DAY_SELECTOR: &str = "[role=grid] [tabindex='0']";

fn flag(is_set: bool) -> Option<&'static str> {
    is_set.then_some(TRUE)
}

fn class_or(class: Option<String>, fallback: &str) -> String {
    class.unwrap_or_else(|| fallback.to_string())
}

fn day_of(value: Option<FieldValue>) -> Option<CalendarDate> {
    match value {
        Some(FieldValue::Date(day)) => Some(day),
        Some(FieldValue::DateTime(day, _)) => Some(day),
        _ => None,
    }
}

fn value_of(day: Option<CalendarDate>) -> Option<FieldValue> {
    day.map(FieldValue::Date)
}

fn picker_described_by(
    value_description: Option<String>,
    slot_ids: &str,
    error_id: &str,
    is_mounted: bool,
    has_errors: bool,
) -> Option<String> {
    let slots_pending = !is_mounted;
    let slots = slots_pending.then_some(slot_ids);
    let error_shows = is_mounted && has_errors;
    let error = error_shows.then_some(error_id);
    described_by(&[value_description.as_deref(), slots, error])
}

#[derive(Clone, Copy)]
struct PickerValues {
    day: RwSignal<Option<CalendarDate>>,
    start: RwSignal<Option<CalendarDate>>,
    end: RwSignal<Option<CalendarDate>>,
}

impl PickerValues {
    fn new() -> Self {
        Self {
            day: RwSignal::new(None),
            start: RwSignal::new(None),
            end: RwSignal::new(None),
        }
    }

    fn range(&self) -> Option<CalendarRange> {
        let start = self.start.get()?;
        let end = self.end.get()?;
        let range = CalendarRange::between(start, end);
        Some(range)
    }
}

#[derive(Clone, Copy)]
pub struct DatePickerState {
    is_open: RwSignal<bool>,
    values: PickerValues,
    errors: RwSignal<Vec<String>>,
    is_date_unavailable: StoredValue<Option<Callback<CalendarDate, bool>>>,
    validate: StoredValue<Option<Callback<CalendarRange, Option<String>>>>,
    trigger_name: &'static str,
    label_id: StoredValue<String>,
    group_id: StoredValue<String>,
    button_id: StoredValue<String>,
    dialog_id: StoredValue<String>,
    error_id: StoredValue<String>,
    slot_ids: StoredValue<String>,
    is_mounted: RwSignal<bool>,
    value_description: Signal<Option<String>>,
    group: NodeRef<html::Div>,
    button: NodeRef<html::Button>,
}

impl DatePickerState {
    fn new(
        values: PickerValues,
        label_id: StoredValue<String>,
        value_description: Signal<Option<String>>,
        trigger_name: &'static str,
    ) -> Self {
        let description_slot = use_aria_id();
        let error_id = use_aria_id();
        let slot_ids = format!("{description_slot} {error_id}");
        let is_mounted = RwSignal::new(false);
        Effect::new(move |_| is_mounted.set(true));
        Self {
            is_open: RwSignal::new(false),
            values,
            errors: RwSignal::new(Vec::new()),
            is_date_unavailable: StoredValue::new(None),
            validate: StoredValue::new(None),
            trigger_name,
            label_id,
            group_id: StoredValue::new(use_aria_id()),
            button_id: StoredValue::new(use_aria_id()),
            dialog_id: StoredValue::new(use_aria_id()),
            error_id: StoredValue::new(error_id),
            slot_ids: StoredValue::new(slot_ids),
            is_mounted,
            value_description,
            group: NodeRef::new(),
            button: NodeRef::new(),
        }
    }

    pub fn day_value(&self) -> Signal<Option<CalendarDate>> {
        self.values.day.into()
    }

    pub fn day_change(&self) -> Callback<CalendarDate> {
        let state = *self;
        Callback::new(move |day: CalendarDate| state.choose_day(day))
    }

    pub fn range_value(&self) -> Signal<Option<CalendarRange>> {
        let values = self.values;
        Signal::derive(move || values.range())
    }

    pub fn range_change(&self) -> Callback<CalendarRange> {
        let state = *self;
        Callback::new(move |range: CalendarRange| state.choose_range(range))
    }

    pub fn invalid(&self) -> Signal<bool> {
        let errors = self.errors;
        Signal::derive(move || errors.with(|errors| !errors.is_empty()))
    }

    fn choose_day(&self, day: CalendarDate) {
        self.values.day.set(Some(day));
        self.close();
    }

    fn choose_range(&self, range: CalendarRange) {
        self.values.start.set(Some(range.start));
        self.values.end.set(Some(range.end));
        self.commit_validation();
        self.close();
    }

    fn close(&self) {
        self.is_open.set(false);
    }

    fn toggle(&self) {
        self.is_open.update(|is_open| *is_open = !*is_open);
    }

    fn is_invalid(&self) -> bool {
        self.errors.with(|errors| !errors.is_empty())
    }

    fn described_by(&self) -> Option<String> {
        let value_description = self.value_description.get();
        let is_mounted = self.is_mounted.get();
        let has_errors = self.is_invalid();
        let slot_ids = self.slot_ids.get_value();
        let error_id = self.error_id.get_value();
        picker_described_by(
            value_description,
            &slot_ids,
            &error_id,
            is_mounted,
            has_errors,
        )
    }

    fn commit_validation(&self) {
        let errors = self.current_errors();
        self.errors.set(errors);
    }

    fn current_errors(&self) -> Vec<String> {
        let start = self.values.start.get_untracked();
        let end = self.values.end.get_untracked();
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

    fn custom_error(&self, start: CalendarDate, end: CalendarDate) -> Option<String> {
        let validate = self.validate.get_value()?;
        let is_reversed = end < start;
        if is_reversed {
            return None;
        }
        let range = CalendarRange { start, end };
        validate.run(range)
    }

    fn is_unavailable(&self, day: CalendarDate) -> bool {
        let rule = self.is_date_unavailable.get_value();
        rule.is_some_and(|rule| rule.run(day))
    }

    fn button_element(&self) -> Option<Element> {
        let button = self.button.get()?;
        let element: Element = button.into();
        Some(element)
    }

    fn is_button(&self, element: &Element) -> bool {
        let button = self.button.get_untracked();
        let Some(button) = button else {
            return false;
        };
        let node: &Node = element.as_ref();
        button.contains(Some(node))
    }

    fn field(&self, input_id: Option<String>, field_label: Option<&'static str>) -> PickerField {
        let state = *self;
        PickerField {
            input_id,
            field_label,
            described_by: Signal::derive(move || state.described_by()),
            is_invalid: self.invalid(),
        }
    }
}

#[component]
pub fn DatePicker(
    #[prop(optional, into)] class: Option<String>,
    children: Children,
) -> impl IntoView {
    let values = PickerValues::new();
    let day = values.day;
    let value = Signal::derive(move || value_of(day.get()));
    let on_change = Callback::new(move |next: Option<FieldValue>| {
        let next_day = day_of(next);
        day.set(next_day);
    });
    let clock = Clock::default();
    let field = use_field(FieldKind::Date, clock, Some(value), None, Some(on_change));
    let state = DatePickerState::new(
        values,
        field.label_id,
        field.description,
        DATE_PICKER_TRIGGER,
    );
    let input_id = Some(use_aria_id());
    let picker_field = state.field(input_id, None);
    field.picker.set_value(Some(picker_field));
    let class = class_or(class, DATE_PICKER_CLASS);
    view! {
        <div
            class=class
            data-rac=""
            data-open=move || flag(state.is_open.get())
            data-invalid=move || flag(state.is_invalid())
        >
            <Provider value=state>
                <Provider value=field>{children()}</Provider>
            </Provider>
        </div>
        <HiddenDateInput context=field />
    }
}

#[component]
pub fn DateRangePicker(
    #[prop(optional, into)] class: Option<String>,
    #[prop(optional, into)] is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[prop(optional, into)] validate: Option<Callback<CalendarRange, Option<String>>>,
    children: Children,
) -> impl IntoView {
    let values = PickerValues::new();
    let start = values.start;
    let end = values.end;
    let start_value = Signal::derive(move || value_of(start.get()));
    let end_value = Signal::derive(move || value_of(end.get()));
    let on_start = Callback::new(move |next: Option<FieldValue>| {
        let next_day = day_of(next);
        start.set(next_day);
    });
    let on_end = Callback::new(move |next: Option<FieldValue>| {
        let next_day = day_of(next);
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
    let text = Signal::derive(move || range_text(values));
    let value_description = use_description(text);
    let label_id = start_field.label_id;
    let state = DatePickerState::new(
        values,
        label_id,
        value_description,
        DATE_RANGE_PICKER_TRIGGER,
    );
    state.is_date_unavailable.set_value(is_date_unavailable);
    state.validate.set_value(validate);
    let start_picker = state.field(None, Some(START_DATE_LABEL));
    let end_picker = state.field(None, Some(END_DATE_LABEL));
    start_field.picker.set_value(Some(start_picker));
    end_field.picker.set_value(Some(end_picker));
    let fields = RangeFields {
        start: start_field,
        end: end_field,
    };
    let class = class_or(class, DATE_RANGE_PICKER_CLASS);
    view! {
        <div
            class=class
            data-rac=""
            data-open=move || flag(state.is_open.get())
            data-invalid=move || flag(state.is_invalid())
        >
            <Provider value=state>
                <Provider value=start_field>
                    <Provider value=fields>{children()}</Provider>
                </Provider>
            </Provider>
        </div>
    }
}

fn range_text(values: PickerValues) -> String {
    let start = values.start.get();
    let end = values.end.get();
    let (Some(start), Some(end)) = (start, end) else {
        return String::new();
    };
    range_description(start, end)
}

fn leaves(group: NodeRef<html::Div>, event: &ev::FocusEvent) -> bool {
    let related = event
        .related_target()
        .and_then(|target| target.dyn_into::<Node>().ok());
    let group = group.get_untracked();
    let stays = match (group, related) {
        (Some(group), Some(related)) => group.contains(Some(&related)),
        _ => false,
    };
    !stays
}

#[component]
pub fn Group(#[prop(optional, into)] class: Option<String>, children: Children) -> impl IntoView {
    let picker = expect_context::<DatePickerState>();
    let class = class_or(class, GROUP_CLASS);
    let ring = use_focus_ring();
    let hover = use_hover(Signal::stored(false));
    let pressed_at = StoredValue::new_local(None::<Element>);
    let focus_segments = move || {
        let group = picker.group.get_untracked();
        let Some(group) = group else {
            return;
        };
        let segments = segments_in(&group);
        focus_from_pointer(segments, pressed_at.get_value());
    };
    let press_start = Callback::new(move |pointer: PressPointer| {
        let is_mouse = pointer == PressPointer::Mouse;
        if is_mouse {
            focus_segments();
        }
    });
    let press_end = Callback::new(move |pointer: PressPointer| {
        let is_touch = matches!(pointer, PressPointer::Touch | PressPointer::Pen);
        if is_touch {
            focus_segments();
        }
    });
    let press = use_press(PressOptions {
        prevent_focus_on_press: true,
        on_press_start: Some(press_start),
        on_press: Some(press_end),
        ..PressOptions::default()
    });
    let focus_in = move |_: ev::FocusEvent| ring.focus();
    let focus_out = move |event: ev::FocusEvent| {
        let has_left = leaves(picker.group, &event);
        if !has_left {
            return;
        }
        ring.blur();
        let is_open = picker.is_open.get_untracked();
        if is_open {
            return;
        }
        picker.commit_validation();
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
    let group = view! {
        <div
            node_ref=picker.group
            class=class
            data-rac=""
            role="group"
            id=picker.group_id.get_value()
            aria-labelledby=picker.label_id.get_value()
            aria-describedby=move || picker.described_by()
            data-react-aria-pressable="true"
            data-focus-within=move || flag(ring.is_focused())
            data-focus-visible=move || flag(ring.is_focus_visible())
            data-hovered=move || flag(hover.is_hovered())
            data-invalid=move || flag(picker.is_invalid())
        >
            {children()}
        </div>
    };
    group.add_any_attr((
        on(ev::focusin, focus_in),
        on(ev::focusout, focus_out),
        on(ev::pointerdown, pointer_down),
        on(ev::mousedown, mouse_down),
        on(ev::pointerup, move |event| press.pointer_up(&event)),
        on(ev::click, move |event| press.click(&event)),
        on(ev::keydown, move |event| press.key_down(&event)),
        on(ev::pointerenter, enter),
        on(ev::pointerleave, leave),
    ))
}

#[component]
pub fn Button(#[prop(optional, into)] class: Option<String>, children: Children) -> impl IntoView {
    let picker = expect_context::<DatePickerState>();
    let class = class_or(class, BUTTON_CLASS);
    let id = picker.button_id.get_value();
    let label_id = picker.label_id.get_value();
    let labelled_by = format!("{id} {label_id}");
    let ring = use_focus_ring();
    let hover = use_hover(Signal::stored(false));
    let on_press = Callback::new(move |_| picker.toggle());
    let press = use_press(PressOptions {
        on_press: Some(on_press),
        ..PressOptions::default()
    });
    let enter = move |event: ev::PointerEvent| {
        press.pointer_enter(&event);
        hover.pointer_enter(&event);
    };
    let leave = move |event: ev::PointerEvent| {
        press.pointer_leave(&event);
        hover.pointer_leave(&event);
    };
    let expanded = move || picker.is_open.get().to_string();
    let button = view! {
        <button
            node_ref=picker.button
            id=id
            class=class
            data-rac=""
            type="button"
            tabindex="0"
            data-react-aria-pressable="true"
            aria-describedby=move || picker.described_by()
            aria-label=CALENDAR_LABEL
            aria-labelledby=labelled_by
            aria-haspopup="dialog"
            aria-expanded=expanded
            data-pressed=move || flag(press.is_pressed())
            data-hovered=move || flag(hover.is_hovered())
            data-focused=move || flag(ring.is_focused())
            data-focus-visible=move || flag(ring.is_focus_visible())
        >
            {children()}
        </button>
    };
    button.add_any_attr((
        on(ev::pointerdown, move |event| press.pointer_down(&event)),
        on(ev::pointerup, move |event| press.pointer_up(&event)),
        on(ev::pointerenter, enter),
        on(ev::pointerleave, leave),
        on(ev::mousedown, move |event| press.mouse_down(&event)),
        on(ev::click, move |event| press.click(&event)),
        on(ev::keydown, move |event| press.key_down(&event)),
        on(ev::dragstart, move |_| press.drag_start()),
        on(ev::focus, move |_| ring.focus()),
        on(ev::blur, move |_| ring.blur()),
    ))
}

#[derive(Clone, Copy)]
struct PopoverNode {
    position: PositionNode,
    transition: TransitionPresenceNode,
}

impl<E: ElementType> NodeRefContainer<E> for PopoverNode {
    fn load(self, element: &Element) {
        NodeRefContainer::<E>::load(self.position, element);
        NodeRefContainer::<E>::load(self.transition, element);
    }
}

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

fn focused_day(popup: Option<Element>) -> InitialFocusTarget {
    let Some(popup) = popup else {
        return InitialFocusTarget::FirstTabbable;
    };
    let day = popup.query_selector(FOCUSED_DAY_SELECTOR).ok().flatten();
    let Some(day) = day else {
        return InitialFocusTarget::FirstTabbable;
    };
    InitialFocusTarget::Element(day)
}

#[component]
pub fn Popover(
    #[prop(optional, into)] class: Option<String>,
    #[prop(default = DEFAULT_OFFSET)] offset: f64,
    children: ChildrenFn,
) -> impl IntoView {
    let picker = expect_context::<DatePickerState>();
    let class = class_or(class, POPOVER_CLASS);
    let class = StoredValue::new(class);
    let is_open: Signal<bool> = picker.is_open.into();
    let transition = use_transition_status(is_open);
    let options = PositionerOptions {
        side: Side::Bottom,
        side_offset: offset,
        align: Align::Start,
        ..PositionerOptions::default()
    };
    let anchored = use_anchor_position(Signal::stored(options));
    Effect::new(move |_| {
        let group = picker.group.get();
        let anchor = group.map(Element::from);
        anchored.set_anchor(anchor);
    });
    let popup = Signal::derive_local(move || anchored.positioner());
    let trigger = Signal::derive_local(move || picker.button_element());
    let is_trigger = Callback::new(move |element: Element| picker.is_button(&element));
    let on_dismiss = Callback::new(move |_: (OpenChangeReason, Event)| picker.close());
    use_dismiss(DismissOptions {
        open: is_open,
        popup,
        is_trigger: Some(is_trigger),
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    let mounted = Signal::derive(move || transition.is_mounted());
    let choose_focus =
        Callback::new(move |_: Option<InteractionType>| focused_day(popup.get_untracked()));
    let trap = use_focus_trap(FocusTrapOptions {
        open: is_open,
        mounted,
        popup,
        trigger,
        initial_focus: FocusOnOpen::Chosen(choose_focus),
        ..FocusTrapOptions::new()
    });
    use_scroll_lock(is_open);
    let node = PopoverNode {
        position: anchored.positioner_node(),
        transition: transition.node(),
    };
    let dismiss = move |_: ev::MouseEvent| picker.close();
    view! {
        <Show when=move || transition.is_mounted()>
            {
                let children = children.clone();
                view! {
                    <Portal>
                        <div data-testid="underlay" style=UNDERLAY_STYLE></div>
                        <FocusGuard on_focus=trap.before_guard() />
                        <div
                            node_ref=node
                            class=class.get_value()
                            data-rac=""
                            data-trigger=picker.trigger_name
                            data-placement=move || anchored.side().as_str()
                            data-entering=move || transition.starting_style()
                            data-exiting=move || transition.ending_style()
                            style=move || popover_style(anchored)
                        >
                            <button
                                aria-label=DISMISS_LABEL
                                tabindex="-1"
                                style=DISMISS_STYLE
                                on:click=dismiss
                            ></button>
                            {children()}
                            <button
                                aria-label=DISMISS_LABEL
                                tabindex="-1"
                                style=DISMISS_STYLE
                                on:click=dismiss
                            ></button>
                        </div>
                        <FocusGuard on_focus=trap.after_guard() />
                    </Portal>
                }
            }
        </Show>
    }
}

#[component]
pub fn Dialog(#[prop(optional, into)] class: Option<String>, children: Children) -> impl IntoView {
    let picker = expect_context::<DatePickerState>();
    let class = class_or(class, DIALOG_CLASS);
    let button_id = picker.button_id.get_value();
    let label_id = picker.label_id.get_value();
    let labelled_by = format!("{button_id} {label_id}");
    view! {
        <div
            role="dialog"
            tabindex="-1"
            id=picker.dialog_id.get_value()
            aria-labelledby=labelled_by
            class=class
            data-rac=""
        >
            {children()}
        </div>
    }
}

#[component]
pub fn FieldError(#[prop(optional, into)] class: Option<String>) -> impl IntoView {
    let picker = expect_context::<DatePickerState>();
    let class = class_or(class, FIELD_ERROR_CLASS);
    let class = StoredValue::new(class);
    let text = move || picker.errors.with(|errors| errors.join(" "));
    view! {
        <Show when=move || picker.is_invalid()>
            <span id=picker.error_id.get_value() class=class.get_value() slot="errorMessage">
                {text}
            </span>
        </Show>
    }
}

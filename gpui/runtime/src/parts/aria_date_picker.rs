//! A date field, or two of them, with a calendar in a popover.

use gpui::{
    Bounds, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Role, anchored, canvas,
    deferred, point,
};
use gpui_base::{FocusTrapElement, POPUP_PRIORITY, Placement, Positioner, ResolvedPosition};
pub use ndekoui_core::aria_date_picker::*;

use crate::aria_calendar::{CalendarRange, use_contact};
use crate::aria_date_field::{
    CalendarDate, Clock, FieldContext, FieldKind, FieldOptions, FieldValue, PickerField,
    RangeFields, day_of, use_field,
};
use crate::component;
use crate::component::Key;
use crate::motion::use_transition_status;
use crate::prelude::*;

const EXIT_MS: f64 = 100.0;

const EDGE_GAP: Pixels = px(5.0);

const DISMISS_LABEL: &str = "Dismiss";

#[derive(Clone, Copy)]
struct PickerValues {
    day: Signal<Option<CalendarDate>>,
    start: Signal<Option<CalendarDate>>,
    end: Signal<Option<CalendarDate>>,
}

#[track_caller]
fn use_values(window: &mut Window, cx: &mut App) -> PickerValues {
    PickerValues {
        day: use_signal(window, cx, || None),
        start: use_signal(window, cx, || None),
        end: use_signal(window, cx, || None),
    }
}

impl PickerValues {
    fn range(self) -> Option<CalendarRange> {
        let start = self.start.get()?;
        let end = self.end.get()?;
        Some(CalendarRange::between(start, end))
    }

    fn range_text(self) -> String {
        let start = self.start.get();
        let end = self.end.get();
        let (Some(start), Some(end)) = (start, end) else {
            return String::new();
        };
        range_description(start, end)
    }
}

#[derive(Clone, Default)]
struct RangeRules {
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    validate: Option<Callback<CalendarRange, Option<String>>>,
}

impl RangeRules {
    fn is_unavailable(&self, day: CalendarDate) -> bool {
        let Some(rule) = &self.is_date_unavailable else {
            return false;
        };
        rule.call(day)
    }

    fn custom_error(&self, start: CalendarDate, end: CalendarDate) -> Option<String> {
        let validate = self.validate.as_ref()?;
        let is_reversed = end < start;
        if is_reversed {
            return None;
        }
        validate.call(CalendarRange { start, end })
    }

    fn errors(&self, start: CalendarDate, end: CalendarDate) -> Vec<String> {
        if let Some(message) = self.custom_error(start, end) {
            return vec![message];
        }
        let start_unavailable = self.is_unavailable(start);
        let end_unavailable = self.is_unavailable(end);
        range_errors(start, end, start_unavailable, end_unavailable)
    }
}

/// What a calendar inside the picker reads: the chosen day or range, and how to change it.
#[derive(Clone)]
pub struct DatePickerState {
    values: PickerValues,
    range: ReadSignal<Option<CalendarRange>>,
    rules: RangeRules,
    is_open: Signal<bool>,
    errors: Signal<Vec<String>>,
    label: Signal<Option<SharedString>>,
    description: String,
    group: Signal<Bounds<Pixels>>,
    popup: Signal<Option<ResolvedPosition>>,
    button: FocusHandle,
}

impl DatePickerState {
    pub fn day_value(&self) -> ReadSignal<Option<CalendarDate>> {
        self.values.day
    }

    pub fn day_change(&self) -> EventHandler<CalendarDate> {
        let state = self.clone();
        EventHandler::from(move |day: CalendarDate| {
            state.values.day.set(Some(day));
            state.close();
        })
    }

    pub fn range_value(&self) -> ReadSignal<Option<CalendarRange>> {
        self.range
    }

    pub fn range_change(&self) -> EventHandler<CalendarRange> {
        let state = self.clone();
        EventHandler::from(move |range: CalendarRange| {
            state.values.start.set(Some(range.start));
            state.values.end.set(Some(range.end));
            state.commit_validation();
            state.close();
        })
    }

    pub fn is_invalid(&self) -> bool {
        self.errors.with(|errors| !errors.is_empty())
    }

    fn close(&self) {
        self.is_open.set(false);
    }

    fn commit_validation(&self) {
        let errors = self.current_errors();
        let is_same = *self.errors.peek() == errors;
        if !is_same {
            self.errors.set(errors);
        }
    }

    fn current_errors(&self) -> Vec<String> {
        let start = self.values.start.get();
        let end = self.values.end.get();
        let (Some(start), Some(end)) = (start, end) else {
            return Vec::new();
        };
        self.rules.errors(start, end)
    }

    fn calendar_label(&self) -> String {
        let Some(label) = self.label.get() else {
            return CALENDAR_LABEL.to_string();
        };
        format!("{CALENDAR_LABEL} {label}")
    }

    fn field(&self, field_label: Option<&'static str>) -> PickerField {
        PickerField {
            field_label,
            description: self.description.clone(),
            is_invalid: self.is_invalid(),
        }
    }

    /// The popover grows from the middle of the group, on the edge that faces it.
    fn origin(&self) -> Look {
        let Some(position) = self.popup.get() else {
            return Look::new().origin(0.0, 0.0);
        };
        let popup = position.bounds;
        let middle = self.group.get().center().x - popup.left();
        let mut across = 0.5;
        let has_width = popup.size.width > px(0.0);
        if has_width {
            across = middle / popup.size.width;
        }
        let is_above = position.placement == Some(Placement::Top);
        let down = f32::from(u8::from(is_above));
        Look::new().origin(across.clamp(0.0, 1.0), down)
    }
}

struct Start {
    values: PickerValues,
    label: Signal<Option<SharedString>>,
    description: String,
    rules: RangeRules,
}

#[track_caller]
fn use_picker(window: &mut Window, cx: &mut App, start: Start) -> DatePickerState {
    let new_button = cx.focus_handle();
    let values = start.values;
    DatePickerState {
        values,
        range: use_memo(window, cx, move || values.range()),
        rules: start.rules,
        is_open: use_signal(window, cx, || false),
        errors: use_signal(window, cx, Vec::new),
        label: start.label,
        description: start.description,
        group: use_signal(window, cx, Bounds::default),
        popup: use_signal(window, cx, || None),
        button: use_hook(window, cx, || new_button),
    }
}

#[track_caller]
fn use_day_field(
    window: &mut Window,
    cx: &mut App,
    day: Signal<Option<CalendarDate>>,
) -> FieldContext {
    let options = FieldOptions {
        kind: FieldKind::Date,
        clock: Clock::default(),
        value: Some(day.get().map(FieldValue::Date)),
        default_value: None,
        on_change: Callback::from(move |next: Option<FieldValue>| day.set(day_of(next))),
    };
    use_field(window, cx, options)
}

fn picker_root(state: &DatePickerState, look: Look, children: Vec<AnyElement>) -> AnyElement {
    div()
        .look(look)
        .data("open", state.is_open.get())
        .data("invalid", state.is_invalid())
        .children(children)
        .into_any_element()
}

pub struct DatePicker {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DatePicker);
crate::default_new!(DatePicker);

impl DatePicker {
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

impl ParentElement for DatePicker {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let values = use_values(window, cx);
        let mut field = use_day_field(window, cx, values.day);
        let start = Start {
            values,
            label: field.label,
            description: field.state.with(|state| state.description()),
            rules: RangeRules::default(),
        };
        let state = use_picker(window, cx, start);
        field.picker = Some(state.field(None));
        let root = picker_root(&state, self.look, self.children);
        provide(state, provide(field, root))
    }
}

pub struct DateRangePicker {
    key: Key,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    validate: Option<Callback<CalendarRange, Option<String>>>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DateRangePicker);
crate::default_new!(DateRangePicker);

impl DateRangePicker {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_date_unavailable: None,
            validate: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn is_date_unavailable(
        mut self,
        is_date_unavailable: impl Fn(CalendarDate) -> bool + 'static,
    ) -> Self {
        self.is_date_unavailable = Some(Callback::new(is_date_unavailable));
        self
    }

    pub fn validate(
        mut self,
        validate: impl Fn(CalendarRange) -> Option<String> + 'static,
    ) -> Self {
        self.validate = Some(Callback::new(validate));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for DateRangePicker {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let values = use_values(window, cx);
        let mut start_field = use_day_field(window, cx, values.start);
        let mut end_field = use_day_field(window, cx, values.end);
        end_field.label = start_field.label;
        let start = Start {
            values,
            label: start_field.label,
            description: values.range_text(),
            rules: RangeRules {
                is_date_unavailable: self.is_date_unavailable,
                validate: self.validate,
            },
        };
        let state = use_picker(window, cx, start);
        start_field.picker = Some(state.field(Some(START_DATE_LABEL)));
        end_field.picker = Some(state.field(Some(END_DATE_LABEL)));
        let fields = RangeFields {
            start: start_field.clone(),
            end: end_field,
        };
        let root = picker_root(&state, self.look, self.children);
        provide(state, provide(fields, provide(start_field, root)))
    }
}

fn focus_group(
    field: &FieldContext,
    range_fields: Option<&RangeFields>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(fields) = range_fields else {
        field.focus_from_pointer(window, cx);
        return;
    };
    let end_is_empty = fields.end.is_all_empty();
    let start_ends_empty = fields.start.ends_empty();
    let goes_back = end_is_empty && start_ends_empty;
    if goes_back {
        fields.start.focus_from_pointer(window, cx);
        return;
    }
    fields.end.focus_from_pointer(window, cx);
}

/// Goes in the group, as one of its children, and follows its box.
fn group_probe(group: Signal<Bounds<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            let is_same = *group.peek() == bounds;
            if !is_same {
                group.set(bounds);
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

pub struct Group {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Group);
crate::default_new!(Group);

impl Group {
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

impl ParentElement for Group {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Group {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<DatePickerState>(window, cx);
        let field = use_context::<FieldContext>(window, cx);
        let range_fields = try_use_context::<RangeFields>(window, cx);
        let contact = use_contact(window, cx);
        let new_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || new_focus);
        let was_within = use_hook(window, cx, || CopyValue::new(false));
        let is_within = focus.contains_focused(window, cx);
        let has_left = was_within.get() && !is_within;
        was_within.set(is_within);
        let is_open = state.is_open.get();
        let checks_values = has_left && !is_open;
        if checks_values {
            state.commit_validation();
        }
        let shows_ring = is_within && window.last_input_was_keyboard();
        let mut group = div()
            .id("group")
            .role(Role::Group)
            .aria_description(state.description.clone());
        if let Some(label) = state.label.get() {
            group = group.aria_label(label);
        }
        let group = group
            .track_focus(&focus)
            .on_mouse_down(MouseButton::Left, move |_: &MouseDownEvent, window, cx| {
                window.prevent_default();
                focus_group(&field, range_fields.as_ref(), window, cx);
            })
            .relative()
            .look(self.look)
            .data("focus-within", is_within)
            .data("focus-visible", shows_ring)
            .data("invalid", state.is_invalid())
            .children(self.children)
            .child(group_probe(state.group));
        contact.follow(group, false, |_| {})
    }
}

pub struct Button {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Button);
crate::default_new!(Button);

impl Button {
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

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<DatePickerState>(window, cx);
        let contact = use_contact(window, cx);
        let has_focus = state.button.is_focused(window);
        let shows_ring = has_focus && window.last_input_was_keyboard();
        let is_open = state.is_open;
        let is_shown = is_open.get();
        let focus = state.button.clone();
        let button = div()
            .id("button")
            .role(Role::Button)
            .aria_label(state.calendar_label())
            .aria_description(state.description.clone())
            .aria_expanded(is_shown)
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, _, _| is_open.toggle())
            .look(self.look)
            .data("aria-haspopup", true)
            .data("aria-expanded", is_shown)
            .data("focused", has_focus)
            .data("focus-visible", shows_ring)
            .children(self.children);
        contact.follow(button, false, |_| {})
    }
}

/// Moves the focus into the popover that opens, and back to the button when it closes.
#[track_caller]
fn use_popover_focus(
    window: &mut Window,
    cx: &mut App,
    state: &DatePickerState,
    inside: &FocusHandle,
) {
    let was_open = use_hook(window, cx, || CopyValue::new(false));
    let is_open = state.is_open.get();
    let is_same = was_open.get() == is_open;
    if is_same {
        return;
    }
    was_open.set(is_open);
    if is_open {
        let inside = inside.clone();
        window.on_next_frame(move |window, cx| focus_first_inside(&inside, window, cx));
        return;
    }
    let is_nowhere = window.focused(cx).is_none();
    let gives_back = is_nowhere || inside.contains_focused(window, cx);
    if gives_back {
        let button = state.button.clone();
        window.defer(cx, move |window, cx| button.focus(window, cx));
    }
}

fn focus_first_inside(inside: &FocusHandle, window: &mut Window, cx: &mut App) {
    inside.focus(window, cx);
    window.focus_next(cx);
    let has_left = !inside.contains_focused(window, cx);
    if has_left {
        inside.focus(window, cx);
    }
}

/// The way out for a screen reader, before and after what the popover shows.
fn dismiss_button(name: &'static str, is_open: Signal<bool>) -> impl IntoElement {
    div()
        .id(name)
        .role(Role::Button)
        .aria_label(DISMISS_LABEL)
        .on_click(move |_, _, _| is_open.set(false))
        .look(Look::new().sr_only())
}

/// The text style of a page: a popover does not take the one of the place it is written in.
fn page_text() -> Look {
    let theme = theme();
    Look::new()
        .font_family(FONT)
        .font_weight(FontWeight::NORMAL)
        .text_size(rems(1.0))
        .line_height(relative(1.5))
        .text_left()
        .whitespace_normal()
        .text_color(theme.foreground)
}

fn room_beside(group: Bounds<Pixels>, offset: Pixels, window: &Window) -> Pixels {
    let window_height = window.viewport_size().height;
    let gap = offset + EDGE_GAP;
    let above = group.top() - gap;
    let below = window_height - group.bottom() - gap;
    above.max(below).max(px(0.0))
}

/// Its look reads `available-height`, and grows from the group by itself. The page under it does
/// not take the pointer while it is open: a press there closes it.
pub struct Popover {
    key: Key,
    offset: f64,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Popover);
crate::default_new!(Popover);

impl Popover {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            offset: 8.0,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn offset(mut self, offset: f64) -> Self {
        self.offset = offset;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<DatePickerState>(window, cx);
        let is_open = state.is_open;
        let is_shown = is_open.get();
        let transition = use_transition_status(window, cx, is_shown, EXIT_MS);
        let new_inside = cx.focus_handle();
        let inside = use_hook(window, cx, || new_inside);
        use_popover_focus(window, cx, &state, &inside);
        if !transition.is_mounted() {
            return gpui::Empty.into_any_element();
        }
        let group = state.group.get();
        let offset = px(self.offset as f32);
        let height = room_beside(group, offset, window);
        let measured = Look::new().var("available-height", height).max_h(height);
        let popup = div()
            .id("popup")
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                let is_escape = event.keystroke.key == "escape";
                if is_escape {
                    cx.stop_propagation();
                    is_open.set(false);
                }
            })
            .look(cn([measured, state.origin(), self.look]))
            .data("entering", transition.starting_style())
            .data("exiting", transition.ending_style())
            .child(dismiss_button("dismiss-before", is_open))
            .children(self.children)
            .child(dismiss_button("dismiss-after", is_open));
        let trapped = div().focus_trap("popover", &inside).child(popup);
        let popup_position = state.popup;
        let positioner = Positioner::side(group)
            .placement(Placement::Bottom)
            .align(gpui_base::Align::Start)
            .offset(offset)
            .margin(EDGE_GAP)
            .on_position(move |position| {
                let is_same = *popup_position.peek() == Some(position);
                if !is_same {
                    popup_position.set(Some(position));
                }
            })
            .occlude()
            .child(trapped);
        let viewport = window.viewport_size();
        let mut whole = div().w(viewport.width).h(viewport.height);
        if is_shown {
            let shield = div()
                .absolute()
                .inset_0()
                .occlude()
                .on_any_mouse_down(move |_, _, _| is_open.set(false));
            whole = whole.child(shield);
        }
        let whole = whole.relative().look(page_text().z(0)).child(positioner);
        let corner = point(px(0.0), px(0.0));
        let placed = anchored().position(corner).child(whole);
        deferred(placed)
            .with_priority(POPUP_PRIORITY)
            .into_any_element()
    }
}

pub struct Dialog {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Dialog);
crate::default_new!(Dialog);

impl Dialog {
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

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<DatePickerState>(window, cx);
        div()
            .id("dialog")
            .role(Role::Dialog)
            .aria_label(state.calendar_label())
            .look(self.look)
            .children(self.children)
    }
}

pub struct FieldError {
    key: Key,
    look: Look,
}

component!(FieldError);
crate::default_new!(FieldError);

impl FieldError {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for FieldError {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<DatePickerState>(window, cx);
        let errors = state.errors.get();
        if errors.is_empty() {
            return gpui::Empty.into_any_element();
        }
        div()
            .look(self.look)
            .child(errors.join(" "))
            .into_any_element()
    }
}

//! What the floating pieces share: when they are open, where they stand, their focus, their rows,
//! and how they are drawn above the page.

use std::cell::RefCell;
use std::time::Duration;

use gpui::{
    AvailableSpace, Bounds, ClickEvent, Display, Element, FocusHandle, GlobalElementId,
    InspectorElementId, KeyDownEvent, LayoutId, MouseDownEvent, Pixels, Point, Role, ScrollHandle,
    Size, Style, canvas, deferred, point, size,
};
use gpui_base::motion::{Easing, Presence, PresencePhase, Transition, transition};
use gpui_base::{POPUP_PRIORITY, Placement, Positioner, ResolvedPosition};
use ndekoui_core::list_index::{ListStep, first_enabled, last_enabled, next_position};
use ndekoui_core::popup::{InteractionType, OpenChangeReason};
use ndekoui_core::position::{Align, Side};

use crate::control;
use crate::control::{Attributes, Pressable, text_of, use_focus_handle};
use crate::focus_trap::InitialFocusTarget;
use crate::labels::{focus_handle_of, press_control, use_labelled};
use crate::look::env;
use crate::prelude::*;
use crate::typeahead::TypeaheadEntry;

const EDGE_GAP: Pixels = px(5.0);

/// The room left between a row reached with the keys and the edge of its list.
const ROW_GAP: Pixels = px(4.0);

/// How long the popups of the library take to leave.
pub const EXIT_MS: u64 = 100;

pub type OpenChange = Callback<(bool, OpenChangeReason)>;

pub type ChooseFocus = Callback<Option<InteractionType>, InitialFocusTarget>;

/// The box of a trigger, in the window.
pub type Anchor = Signal<Bounds<Pixels>>;

/// What the parts of a floating piece share: whether it is open, what it hangs from, and the
/// pieces opened from inside it.
#[derive(Clone, Copy, PartialEq)]
pub struct Layer {
    given_open: CopyValue<Option<bool>>,
    own_open: Signal<bool>,
    on_change: CopyValue<Option<OpenChange>>,
    opened_with: CopyValue<Option<InteractionType>>,
    anchor: CopyValue<Option<Anchor>>,
    popup: CopyValue<Bounds<Pixels>>,
    placement: CopyValue<Option<Placement>>,
    label: Signal<Option<SharedString>>,
    description: Signal<Option<SharedString>>,
    gives_focus_back: CopyValue<bool>,
    inner: CopyValue<Vec<Layer>>,
}

impl Layer {
    pub fn new(default_open: bool) -> Self {
        Self {
            given_open: CopyValue::new(None),
            own_open: Signal::new(default_open),
            on_change: CopyValue::new(None),
            opened_with: CopyValue::new(None),
            anchor: CopyValue::new(None),
            popup: CopyValue::new(Bounds::default()),
            placement: CopyValue::new(None),
            label: Signal::new(None),
            description: Signal::new(None),
            gives_focus_back: CopyValue::new(true),
            inner: CopyValue::new(Vec::new()),
        }
    }

    /// Follows the props of this draw.
    pub fn follow(&self, open: Option<bool>, on_change: Option<OpenChange>) {
        self.given_open.set(open);
        self.on_change.set(on_change);
    }

    pub fn is_open(&self) -> bool {
        let given = self.given_open.get();
        given.unwrap_or_else(|| self.own_open.get())
    }

    pub fn change(&self, next: bool, reason: OpenChangeReason) {
        let is_same = self.is_open() == next;
        if is_same {
            return;
        }
        let on_change = self.on_change.get();
        if let Some(on_change) = on_change {
            on_change.call((next, reason));
        }
        self.own_open.set(next);
    }

    pub fn opened_with(&self) -> Option<InteractionType> {
        self.opened_with.get()
    }

    pub fn forget_opened_with(&self) {
        self.opened_with.set(None);
    }

    pub fn set_opened_with(&self, is_from_key: bool) {
        let mut opened_with = InteractionType::Mouse;
        if is_from_key {
            opened_with = InteractionType::Keyboard;
        }
        self.opened_with.set(Some(opened_with));
    }

    /// Hangs the popup from this trigger, which may be one of several.
    pub fn hang_from(&self, anchor: Anchor) {
        self.anchor.set(Some(anchor));
    }

    pub fn hangs_from(&self, anchor: Anchor) -> bool {
        self.anchor.get() == Some(anchor)
    }

    pub fn anchor_bounds(&self) -> Bounds<Pixels> {
        let anchor = self.anchor.get();
        let bounds = anchor.and_then(|anchor| anchor.try_peek().ok().map(|bounds| *bounds));
        bounds.unwrap_or_default()
    }

    pub fn set_popup_bounds(&self, bounds: Bounds<Pixels>) {
        self.popup.set(bounds);
    }

    pub fn popup_bounds(&self) -> Bounds<Pixels> {
        self.popup.get()
    }

    /// The role of the popup, its name and its description, unless its caller gave them.
    pub fn described(&self, mut attributes: Attributes, role: Role) -> Attributes {
        attributes.set_default_role(role);
        let title = self.label.get();
        let label = attributes.label().or(title);
        if let Some(label) = label {
            attributes.set_label(label);
        }
        if let Some(description) = self.description.get() {
            attributes.change(|element| element.aria_description(description));
        }
        attributes
    }

    /// Names the popup for screen readers, from the text of its title.
    pub fn name_from(&self, children: &mut [AnyElement]) {
        remember_text(self.label, children);
    }

    pub fn describe_from(&self, children: &mut [AnyElement]) {
        remember_text(self.description, children);
    }

    /// Whether the point is on this open popup, or on one opened from inside it.
    fn holds(&self, position: Point<Pixels>) -> bool {
        let is_open = self.is_open();
        if !is_open {
            return false;
        }
        let is_on_popup = self.popup.get().contains(&position);
        is_on_popup || self.inner_holds(position)
    }

    pub fn inner_holds(&self, position: Point<Pixels>) -> bool {
        let inner = self.inner.get();
        inner.iter().any(|layer| layer.holds(position))
    }

    pub fn has_open_inner(&self) -> bool {
        let inner = self.inner.get();
        inner.iter().any(Layer::is_open)
    }

    /// Closes the popups opened from inside this one.
    pub fn close_inner(&self, reason: OpenChangeReason) {
        let inner = self.inner.get();
        for layer in inner {
            layer.close_inner(reason);
            layer.change(false, reason);
        }
    }

    /// Closes on a press that is neither on the trigger nor on a popup opened from this one.
    pub fn press_outside(&self, event: &MouseDownEvent) {
        let is_on_trigger = self.anchor_bounds().contains(&event.position);
        let is_inside = self.inner_holds(event.position);
        if is_on_trigger || is_inside {
            return;
        }
        self.change(false, OpenChangeReason::OutsidePress);
    }

    pub fn close_on_escape(&self, event: &KeyDownEvent, cx: &mut App) {
        let is_escape = event.keystroke.key == "escape";
        if !is_escape || !self.is_open() {
            return;
        }
        cx.stop_propagation();
        self.change(false, OpenChangeReason::EscapeKey);
    }

    /// Opens from this trigger, closes when it is already open from it, and moves to it when it
    /// is open from another one.
    pub fn press_trigger(&self, anchor: Anchor, event: &ClickEvent) {
        let is_open_here = self.is_open() && self.hangs_from(anchor);
        if is_open_here {
            self.change(false, OpenChangeReason::TriggerPress);
            return;
        }
        self.set_opened_with(event.is_keyboard());
        self.hang_from(anchor);
        self.change(true, OpenChangeReason::TriggerPress);
    }

    /// The side of the trigger that the popup is on, once it has been placed.
    pub fn placement(&self) -> Placement {
        self.placement.get().unwrap_or(Placement::Bottom)
    }

    /// Whether the focus goes back to where it was when the popup closes.
    pub fn give_focus_back(&self, is_given_back: bool) {
        self.gives_focus_back.set(is_given_back);
    }

    /// Where the popup grows from: the middle of its trigger, on the edge that faces it.
    pub fn origin(&self) -> Look {
        let anchor = self.anchor_bounds();
        let popup = self.popup.get();
        let placement = self.placement();
        let middle = anchor.center();
        let across = share_of(middle.x - popup.left(), popup.size.width);
        let down = share_of(middle.y - popup.top(), popup.size.height);
        match placement {
            Placement::Bottom => Look::new().origin(across, 0.0),
            Placement::Top => Look::new().origin(across, 1.0),
            Placement::Right => Look::new().origin(0.0, down),
            Placement::Left => Look::new().origin(1.0, down),
        }
    }

    /// The side asked for, until the popup has been placed.
    fn expect_placement(&self, placement: Placement) {
        let is_known = self.placement.get().is_some();
        if !is_known {
            self.placement.set(Some(placement));
        }
    }

    fn receive_position(&self, position: ResolvedPosition) {
        self.popup.set(position.bounds);
        self.placement.set(position.placement);
    }
}

fn share_of(length: Pixels, whole: Pixels) -> f32 {
    let is_empty = whole <= px(0.0);
    if is_empty {
        return 0.5;
    }
    let share = length / whole;
    share.clamp(0.0, 1.0)
}

fn remember_text(kept: Signal<Option<SharedString>>, children: &mut [AnyElement]) {
    let text = text_of(children);
    let is_same = *kept.peek() == text;
    if is_same {
        return;
    }
    kept.set(text);
}

pub struct LayerOptions {
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<OpenChange>,
}

#[track_caller]
pub fn use_layer(window: &mut Window, cx: &mut App, options: LayerOptions) -> Layer {
    let parent = try_use_context::<Layer>(window, cx);
    let default_open = options.default_open;
    let layer = use_hook(window, cx, || {
        let layer = Layer::new(default_open);
        if let Some(parent) = parent {
            parent.inner.write().push(layer);
        }
        layer
    });
    use_drop(window, cx, move || forget_inner(parent, layer));
    layer.follow(options.open, options.on_open_change);
    layer
}

fn forget_inner(parent: Option<Layer>, layer: Layer) {
    let Some(parent) = parent else {
        return;
    };
    let Ok(mut inner) = parent.inner.try_write() else {
        return;
    };
    inner.retain(|kept| *kept != layer);
}

/// The box of the trigger being drawn. The first trigger of a piece is the one it hangs from
/// until another one opens it.
#[track_caller]
pub fn use_anchor(window: &mut Window, cx: &mut App, layer: Layer) -> Anchor {
    let anchor = use_signal(window, cx, Bounds::default);
    let has_anchor = layer.anchor.get().is_some();
    if !has_anchor {
        layer.hang_from(anchor);
    }
    anchor
}

/// Goes in the trigger, as one of its children, and follows its box.
pub fn anchor_probe(anchor: Anchor) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            let bounds = env::map().upright(bounds);
            let is_same = *anchor.peek() == bounds;
            if is_same {
                return;
            }
            anchor.set(bounds);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset(px(0.0))
}

pub struct BareButton {
    pub attributes: Attributes,
    pub look: Look,
    pub disabled: bool,
    pub focusable_when_disabled: bool,
}

/// A button without a style of its own.
#[track_caller]
pub fn bare_button(
    window: &mut Window,
    cx: &mut App,
    button: BareButton,
    on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Boxed {
    let focus = use_focus_handle(window, cx);
    button_with_focus(window, cx, button, &focus, on_press)
}

/// The same button, for a part that also follows its focus.
#[track_caller]
pub fn button_with_focus(
    window: &mut Window,
    cx: &mut App,
    button: BareButton,
    held_focus: &FocusHandle,
    on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Boxed {
    let mut attributes = button.attributes;
    attributes.set_default_role(Role::Button);
    if let Some(name) = attributes.name() {
        let named = held_focus.clone();
        use_labelled(window, cx, name, move |window, cx| named.focus(window, cx));
    }
    let takes_focus = !button.disabled || button.focusable_when_disabled;
    let focus = attributes.focus_of(window, cx, held_focus, takes_focus);
    let element = attributes.draw(button.look);
    let pressable = Pressable {
        focus,
        is_disabled: button.disabled,
        is_focusable_when_disabled: button.focusable_when_disabled,
    };
    pressable.press(element, window, on_press)
}

/// Runs the handler of the caller. Tells whether it keeps the part from doing its own work.
pub fn is_kept_by(
    on_click: Option<&Callback<ClickEvent>>,
    event: &ClickEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let Some(on_click) = on_click else {
        return false;
    };
    let asked = control::handle(window, cx, || on_click.call(event.clone()));
    asked.prevents_default
}

/// Marks a button that opens something.
pub fn mark_trigger(button: Boxed, is_open: bool) -> Boxed {
    button
        .data("popup-open", is_open)
        .data("aria-haspopup", true)
        .aria_expanded(is_open)
}

#[derive(Clone, Copy)]
pub struct Stage {
    pub is_mounted: bool,
    pub is_first: bool,
    pub is_starting: bool,
    pub is_ending: bool,
}

/// Keeps a popup drawn while it leaves, and marks its first frame, so that its look can move
/// from `starting` and to `ending`.
#[track_caller]
pub fn use_stage(window: &mut Window, cx: &mut App, is_open: bool, exit_ms: u64) -> Stage {
    let duration = Duration::from_millis(exit_ms);
    let presence = Presence::new("stage", is_open)
        .transition(Transition::new(duration))
        .sample(window, cx);
    let was_mounted = use_hook(window, cx, || CopyValue::new(false));
    let is_mounted = is_open || presence.should_render();
    let is_first = is_mounted && !was_mounted.get();
    was_mounted.set(is_mounted);
    let is_still = prefers_reduced_motion(cx);
    let is_animated = exit_ms > 0 && !is_still;
    let is_starting = is_first && is_animated;
    if is_starting {
        window.request_animation_frame();
    }
    Stage {
        is_mounted,
        is_first,
        is_starting,
        is_ending: presence.phase == PresencePhase::Exiting,
    }
}

impl Stage {
    pub fn mark(self, popup: Boxed, is_open: bool) -> Boxed {
        popup
            .data("open", is_open)
            .data("closed", !is_open)
            .data("starting-style", self.is_starting)
            .data("ending-style", self.is_ending)
    }
}

/// Moves the focus into a popup that opens, and back to where it was when it closes.
#[track_caller]
pub fn use_popup_focus(
    window: &mut Window,
    cx: &mut App,
    layer: Layer,
    inside: &FocusHandle,
    choose: Option<ChooseFocus>,
) {
    let was_open = use_hook(window, cx, || CopyValue::new(false));
    let before = use_hook(window, cx, || CopyValue::new(None::<FocusHandle>));
    let is_open = layer.is_open();
    let is_same = was_open.get() == is_open;
    if is_same {
        return;
    }
    was_open.set(is_open);
    if is_open {
        let inside = inside.clone();
        window.on_next_frame(move |window, cx| {
            before.set(window.focused(cx));
            let target = initial_target(layer, choose);
            focus_target(target, &inside, window, cx);
        });
        return;
    }
    let focused = window.focused(cx);
    let is_inside = inside.contains_focused(window, cx);
    let is_free = is_inside || focused.is_none();
    let gives_back = is_free && layer.gives_focus_back.get();
    if !gives_back {
        return;
    }
    let Some(before) = before.get() else {
        return;
    };
    window.defer(cx, move |window, cx| before.focus(window, cx));
}

/// Runs when the focus was in the open popup and moves to something outside of it.
#[track_caller]
pub fn use_focus_out(
    window: &mut Window,
    cx: &mut App,
    layer: Layer,
    inside: &FocusHandle,
    on_leave: impl FnOnce() + 'static,
) {
    let had_focus = use_hook(window, cx, || CopyValue::new(false));
    let is_open = layer.is_open();
    let has_any_focus = window.focused(cx).is_some();
    let has_focus = is_open && inside.contains_focused(window, cx);
    let had_focus_before = had_focus.get();
    had_focus.set(has_focus);
    let has_left = is_open && had_focus_before && has_any_focus && !has_focus;
    if has_left {
        window.defer(cx, move |_, _| on_leave());
    }
}

fn initial_target(layer: Layer, choose: Option<ChooseFocus>) -> InitialFocusTarget {
    let Some(choose) = choose else {
        return InitialFocusTarget::FirstTabbable;
    };
    choose.call(layer.opened_with())
}

fn focus_target(
    target: InitialFocusTarget,
    inside: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    match target {
        InitialFocusTarget::Unchanged => {}
        InitialFocusTarget::Popup => inside.focus(window, cx),
        InitialFocusTarget::FirstTabbable => focus_first_inside(inside, window, cx),
        InitialFocusTarget::Element(id) => {
            if let Some(control) = focus_handle_of(&id) {
                control.focus(window, cx);
                return;
            }
            // What takes the focus in its own way, such as the slots of a code.
            let is_found = press_control(&SharedString::from(id), window, cx);
            if !is_found {
                focus_first_inside(inside, window, cx);
            }
        }
    }
}

fn focus_first_inside(inside: &FocusHandle, window: &mut Window, cx: &mut App) {
    let has_focus = inside.contains_focused(window, cx);
    if has_focus {
        return;
    }
    inside.focus(window, cx);
    window.focus_next(cx);
    let has_left = !inside.contains_focused(window, cx);
    if has_left {
        inside.focus(window, cx);
    }
}

#[derive(Clone)]
pub struct Row {
    pub label: Option<SharedString>,
    pub disabled: bool,
    /// Whether the row opens a list of its own, which the right arrow also does.
    pub is_branch: bool,
    pub press: Callback<ClickEvent>,
}

/// The rows of a list in a popup, in the order they are drawn, and the one that the keys and the
/// pointer are on. The rows join the list again on each draw.
#[derive(Clone, Copy, PartialEq)]
pub struct Rows {
    rows: CopyValue<Vec<Row>>,
    active: Signal<Option<usize>>,
    reveals: CopyValue<bool>,
    scroll: CopyValue<ScrollHandle>,
    outer_scroll: CopyValue<ScrollHandle>,
}

#[track_caller]
pub fn use_rows(window: &mut Window, cx: &mut App) -> Rows {
    use_hook(window, cx, || Rows {
        rows: CopyValue::new(Vec::new()),
        active: Signal::new(None),
        reveals: CopyValue::new(false),
        scroll: CopyValue::new(ScrollHandle::new()),
        outer_scroll: CopyValue::new(ScrollHandle::new()),
    })
}

impl Rows {
    /// Called by the list before its rows are drawn. The rows of the last draw are given back.
    pub fn start_draw(&self) -> Vec<Row> {
        let mut rows = self.rows.write();
        std::mem::take(&mut *rows)
    }

    pub fn join(&self, row: Row) -> usize {
        let mut rows = self.rows.write();
        rows.push(row);
        rows.len() - 1
    }

    pub fn last_index(&self) -> Option<usize> {
        self.rows.peek().len().checked_sub(1)
    }

    pub fn scroll(&self) -> ScrollHandle {
        self.scroll.get()
    }

    pub fn active(&self) -> Option<usize> {
        self.active.get()
    }

    pub fn is_active(&self, index: usize) -> bool {
        self.active.get() == Some(index)
    }

    pub fn set_active(&self, index: Option<usize>) {
        let is_same = *self.active.peek() == index;
        if is_same {
            return;
        }
        self.active.set(index);
    }

    /// Moves to a row and brings it into view.
    pub fn reach(&self, index: Option<usize>) {
        self.reveals.set(true);
        self.set_active(index);
    }

    pub fn reach_edge(&self, rows: &[Row], is_last: bool) {
        let disabled = disabled_flags(rows);
        let mut edge = first_enabled(&disabled);
        if is_last {
            edge = last_enabled(&disabled);
        }
        self.reach(usize::try_from(edge).ok());
    }

    /// Follows the arrows, Home and End. Tells whether the key was one of them.
    pub fn step(&self, key: &str) -> bool {
        let rows = self.rows.get();
        match key {
            "home" => self.reach_edge(&rows, false),
            "end" => self.reach_edge(&rows, true),
            "down" => self.step_from(&rows, false),
            "up" => self.step_from(&rows, true),
            _ => return false,
        }
        true
    }

    fn step_from(&self, rows: &[Row], is_backwards: bool) {
        let Some(active) = self.active.get() else {
            self.reach_edge(rows, is_backwards);
            return;
        };
        let disabled = disabled_flags(rows);
        let step = ListStep {
            backwards: is_backwards,
            loops: true,
            allows_escape: false,
        };
        let landing = next_position(&disabled, active as isize, step);
        self.reach(landing.index);
    }

    fn active_row(&self) -> Option<Row> {
        let active = self.active.get()?;
        self.rows.peek().get(active).cloned()
    }

    pub fn is_on_branch(&self) -> bool {
        let row = self.active_row();
        row.is_some_and(|row| row.is_branch)
    }

    /// Presses the active row.
    pub fn press(&self) {
        let Some(row) = self.active_row() else {
            return;
        };
        if row.disabled {
            return;
        }
        row.press.call(ClickEvent::default());
    }

    /// Goes in a row, as one of its children, to bring it into view when the keys reach it.
    pub fn probe(&self, index: usize) -> impl IntoElement + use<> {
        let rows = *self;
        canvas(
            move |bounds, window, _| rows.reveal(index, bounds, window),
            |_, (), _, _| {},
        )
        .absolute()
        .inset(px(0.0))
    }

    /// The scroll box around the one of the list, when the popup scrolls too.
    pub fn outer_scroll(&self) -> ScrollHandle {
        self.outer_scroll.get()
    }

    fn reveal(&self, index: usize, bounds: Bounds<Pixels>, window: &Window) {
        let is_wanted = self.reveals.get() && self.is_active(index);
        if !is_wanted {
            return;
        }
        self.reveals.set(false);
        let mut scroll = self.outer_scroll.get();
        let is_outer_still = scroll.max_offset().y <= px(0.0);
        if is_outer_still {
            scroll = self.scroll.get();
        }
        bring_into_view(&scroll, bounds, window);
    }
}

/// Scrolls just enough for the row to be seen whole.
pub fn bring_into_view(scroll: &ScrollHandle, row: Bounds<Pixels>, window: &Window) {
    let view = scroll.bounds();
    let above = view.top() + ROW_GAP - row.top();
    let below = row.bottom() + ROW_GAP - view.bottom();
    let mut offset = scroll.offset();
    if above > px(0.0) {
        offset.y += above;
    } else if below > px(0.0) {
        offset.y -= below;
    } else {
        return;
    }
    scroll.set_offset(offset);
    window.on_next_frame(|window, _| window.refresh());
}

fn disabled_flags(rows: &[Row]) -> Vec<bool> {
    rows.iter().map(|row| row.disabled).collect()
}

pub fn typeahead_entries(rows: &[Row]) -> Vec<TypeaheadEntry> {
    let entries = rows.iter().map(|row| TypeaheadEntry {
        label: row.label.as_ref().map(ToString::to_string),
        available: true,
    });
    entries.collect()
}

thread_local! {
    static FLOATING_NODES: RefCell<Vec<LayoutId>> = const { RefCell::new(Vec::new()) };
}

/// Something drawn above the page, or nothing. It takes no room where it is written, and is laid
/// out against the whole window.
pub struct Floating {
    child: Option<AnyElement>,
}

pub fn floating(child: Option<AnyElement>) -> Floating {
    Floating { child }
}

fn empty_node(window: &mut Window, cx: &mut App) -> LayoutId {
    let style = Style {
        display: Display::None,
        ..Style::default()
    };
    window.request_layout(style, [], cx)
}

impl Element for Floating {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let node = empty_node(window, cx);
        FLOATING_NODES.with_borrow_mut(|nodes| nodes.push(node));
        (node, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(child) = &mut self.child else {
            return;
        };
        let viewport = window.viewport_size();
        let room = size(
            AvailableSpace::Definite(viewport.width),
            AvailableSpace::Definite(viewport.height),
        );
        child.prepaint_as_root(Point::default(), room, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

/// The parts of a piece, without a box around them: a single part in the page is laid out as if
/// it were written alone, and the floating ones take no room. Several parts in the page share a
/// row, since GPUI has no way to hand several children to the parent.
pub struct Parts {
    children: Vec<AnyElement>,
}

pub fn parts(children: Vec<AnyElement>) -> Parts {
    Parts { children }
}

impl Element for Parts {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let outer = FLOATING_NODES.take();
        let mut nodes = Vec::new();
        for child in &mut self.children {
            let node = child.request_layout(window, cx);
            let is_floating = FLOATING_NODES.with_borrow(|floating| floating.contains(&node));
            if !is_floating {
                nodes.push(node);
            }
        }
        FLOATING_NODES.set(outer);
        if let [only] = nodes[..] {
            return (only, ());
        }
        if nodes.is_empty() {
            let node = empty_node(window, cx);
            FLOATING_NODES.with_borrow_mut(|floating| floating.push(node));
            return (node, ());
        }
        let style = Style {
            display: Display::Flex,
            ..Style::default()
        };
        let node = window.request_layout(style, nodes, cx);
        (node, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for child in &mut self.children {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for child in &mut self.children {
            child.paint(window, cx);
        }
    }
}

/// The text style of a page, so that a popup does not take the one of the place it is written in.
pub fn page_text() -> Look {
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

/// A box as large as the window, above the page, for what places itself.
pub fn above_the_page(content: impl IntoElement, window: &Window) -> AnyElement {
    above_the_page_at(content, POPUP_PRIORITY, window)
}

pub fn above_the_page_at(
    content: impl IntoElement,
    priority: usize,
    window: &Window,
) -> AnyElement {
    let viewport = window.viewport_size();
    let whole = div()
        .relative()
        .w(viewport.width)
        .h(viewport.height)
        .look(page_text().z(0))
        .child(content);
    deferred(whole).with_priority(priority).into_any_element()
}

#[derive(Clone, Copy)]
pub struct Spot {
    pub side: Side,
    pub side_offset: f64,
    pub align: Align,
    pub align_offset: f64,
    /// A modal popup keeps the pointer off the rest of the window.
    pub is_modal: bool,
    /// A popup that the pointer goes through, such as a hint, does not keep it.
    pub takes_pointer: bool,
    /// With no room above nor below, the popup goes beside its trigger.
    pub turns_sideways: bool,
    /// The least room between the popup and the edges of the window.
    pub edge_gap: Pixels,
}

impl Default for Spot {
    fn default() -> Self {
        Self {
            side: Side::Bottom,
            side_offset: 0.0,
            align: Align::Center,
            align_offset: 0.0,
            is_modal: false,
            takes_pointer: true,
            turns_sideways: false,
            edge_gap: EDGE_GAP,
        }
    }
}

fn placement_of(side: Side) -> Placement {
    match side {
        Side::Top => Placement::Top,
        Side::Bottom => Placement::Bottom,
        Side::Left | Side::InlineStart => Placement::Left,
        Side::Right | Side::InlineEnd => Placement::Right,
    }
}

fn base_align(align: Align) -> gpui_base::Align {
    match align {
        Align::Start => gpui_base::Align::Start,
        Align::Center => gpui_base::Align::Center,
        Align::End => gpui_base::Align::End,
    }
}

/// The trigger's box, moved along the edge it shares with the popup by the align offset.
fn shifted(bounds: Bounds<Pixels>, spot: Spot, placement: Placement) -> Bounds<Pixels> {
    let mut shift = px(spot.align_offset as f32);
    let is_from_end = spot.align == Align::End;
    if is_from_end {
        shift = -shift;
    }
    let mut offset = point(shift, px(0.0));
    if placement.is_horizontal() {
        offset = point(px(0.0), shift);
    }
    Bounds::new(bounds.origin + offset, bounds.size)
}

/// The room of the larger side: the popup turns to that side when the first one is too small.
fn available_height(
    anchor: Bounds<Pixels>,
    spot: Spot,
    placement: Placement,
    window: &Window,
) -> Pixels {
    let window_height = window.viewport_size().height;
    if placement.is_horizontal() {
        return window_height - EDGE_GAP * 2.0;
    }
    let gap = px(spot.side_offset as f32) + EDGE_GAP;
    let above = anchor.top() - gap;
    let below = window_height - anchor.bottom() - gap;
    above.max(below).max(px(0.0))
}

/// The side of the popup once its size is known.
fn roomy_placement(
    anchor: Bounds<Pixels>,
    spot: Spot,
    popup: Size<Pixels>,
    window: &Window,
) -> Placement {
    let wanted = placement_of(spot.side);
    let may_turn = spot.turns_sideways && !wanted.is_horizontal();
    if !may_turn {
        return wanted;
    }
    let fits_in_height = popup.height <= available_height(anchor, spot, wanted, window);
    if fits_in_height {
        return wanted;
    }
    let gap = px(spot.side_offset as f32) + EDGE_GAP;
    let room_at_right = window.viewport_size().width - anchor.right() - gap;
    let room_at_left = anchor.left() - gap;
    if popup.width <= room_at_right {
        return Placement::Right;
    }
    if popup.width <= room_at_left {
        return Placement::Left;
    }
    wanted
}

/// A popup that would leave the window by one edge hangs from the other edge of its trigger.
fn roomy_align(
    anchor: Bounds<Pixels>,
    spot: Spot,
    placement: Placement,
    width: Pixels,
    window: &Window,
) -> Align {
    if placement.is_horizontal() {
        return spot.align;
    }
    let last = window.viewport_size().width - spot.edge_gap;
    let offset = px(spot.align_offset as f32);
    let right_from_start = anchor.left() + offset + width;
    let left_from_end = anchor.right() - offset - width;
    let fits_from_start = right_from_start <= last;
    let fits_from_end = left_from_end >= spot.edge_gap;
    match spot.align {
        Align::Start if !fits_from_start && fits_from_end => Align::End,
        Align::End if !fits_from_end && fits_from_start => Align::Start,
        wanted => wanted,
    }
}

/// Draws the popup beside a box of the window.
pub fn float_beside(
    layer: Layer,
    anchor: Bounds<Pixels>,
    spot: Spot,
    popup: impl IntoElement,
    window: &Window,
) -> Floating {
    let popup_size = layer.popup_bounds().size;
    let placement = roomy_placement(anchor, spot, popup_size, window);
    layer.expect_placement(placement);
    let align = roomy_align(anchor, spot, placement, popup_size.width, window);
    let spot = Spot { align, ..spot };
    let height = available_height(anchor, spot, placement, window);
    let measures = Look::new()
        .var("anchor-width", anchor.size.width)
        .var(
            "available-width",
            window.viewport_size().width - EDGE_GAP * 2.0,
        )
        .var("available-height", height);
    let measured = div().look(measures).child(popup);
    let mut positioner = Positioner::side(shifted(anchor, spot, placement))
        .placement(placement)
        .align(base_align(spot.align))
        .offset(px(spot.side_offset as f32))
        .margin(spot.edge_gap)
        .on_position(move |position| layer.receive_position(position));
    if spot.takes_pointer {
        positioner = positioner.occlude();
    }
    let mut stack = div().size_full();
    if spot.is_modal {
        let shield = div()
            .absolute()
            .inset_0()
            .occlude()
            .on_any_mouse_down(move |_, _, _| {
                layer.change(false, OpenChangeReason::OutsidePress);
            });
        stack = stack.child(shield);
    }
    let stack = stack.child(positioner.child(measured));
    floating(Some(above_the_page(stack, window)))
}

/// Where the parts of a popup are drawn.
#[derive(Clone, Copy)]
pub struct PositionerScope {
    pub anchor: Bounds<Pixels>,
    pub align: Align,
}

/// What a positioner without a style is made of.
pub struct Positioned {
    /// Another box than the one of the trigger.
    pub anchor: Option<Bounds<Pixels>>,
    pub spot: Spot,
    /// How long the popup takes to go from one trigger to another, 0 when it jumps.
    pub glide_ms: u64,
    pub attributes: Attributes,
    pub look: Look,
    pub children: Vec<AnyElement>,
}

#[track_caller]
pub fn use_positioned(
    window: &mut Window,
    cx: &mut App,
    layer: Layer,
    positioned: Positioned,
) -> Floating {
    let own_anchor = layer.anchor_bounds();
    let mut anchor = positioned.anchor.unwrap_or(own_anchor);
    let glides = positioned.glide_ms > 0 && layer.is_open();
    if glides {
        let moves = glide(positioned.glide_ms);
        anchor = transition("glide", anchor, moves, window, cx);
    }
    let scope = PositionerScope {
        anchor,
        align: positioned.spot.align,
    };
    let content = positioned
        .attributes
        .draw(positioned.look)
        .children(positioned.children);
    let content = provide(scope, mark_side(content, layer, scope));
    float_beside(layer, anchor, positioned.spot, content, window)
}

/// What the web writes as `data-side` and `data-align`.
pub fn mark_side(element: Boxed, layer: Layer, scope: PositionerScope) -> Boxed {
    let side = match layer.placement() {
        Placement::Top => "side=top",
        Placement::Bottom => "side=bottom",
        Placement::Left => "side=left",
        Placement::Right => "side=right",
    };
    let align = match scope.align {
        Align::Start => "align=start",
        Align::Center => "align=center",
        Align::End => "align=end",
    };
    element.data(side, true).data(align, true)
}

/// The move of a popup from one trigger to another.
pub fn glide(duration_ms: u64) -> Transition {
    let easing = Easing::cubic_bezier(0.23, 1.0, 0.32, 1.0);
    let easing = easing.expect("the curve is valid");
    Transition::new(Duration::from_millis(duration_ms)).easing(easing)
}

/// Tells when the popup has finished to open or to close.
#[track_caller]
pub fn use_change_complete(
    window: &mut Window,
    cx: &mut App,
    layer: Layer,
    on_complete: Option<Callback<bool>>,
) {
    let is_open = layer.is_open();
    let told = use_hook(window, cx, || CopyValue::new(is_open));
    let presence = Presence::new("change", is_open)
        .transition(Transition::new(Duration::from_millis(EXIT_MS)))
        .sample(window, cx);
    let is_settled = matches!(
        presence.phase,
        PresencePhase::Present | PresencePhase::Absent
    );
    let is_told = told.get() == is_open;
    if !is_settled || is_told {
        return;
    }
    told.set(is_open);
    let Some(on_complete) = on_complete else {
        return;
    };
    window.defer(cx, move |_, _| on_complete.call(is_open));
}

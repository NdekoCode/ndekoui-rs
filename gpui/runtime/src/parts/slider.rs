//! A slider without a style: its values, the pointer, the keys, and the place of each piece on the
//! track.

use gpui::{FocusHandle, KeyDownEvent, Role, accesskit};
use ndekoui_core::Orientation;
use ndekoui_core::number_format::NumberFormatOptions;
pub use ndekoui_core::slider::*;

use crate::control;
use crate::control::{FocusEvents, Held, use_focus_events, use_held};
use crate::keyboard::web_key;
use crate::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use crate::prelude::*;
use crate::tabs::mark_orientation;

fn share_of(percent: f64) -> f32 {
    let share = percent / 100.0;
    share as f32
}

type ValueText = Callback<(String, f64, usize), String>;

#[derive(Clone, Default)]
struct Press {
    thumb: Option<usize>,
    /// From the middle of the thumb to the pointer that took it.
    offset: f64,
    initial: Option<Vec<f64>>,
    current: Option<Vec<f64>>,
}

type DetailedChange = Callback<(Vec<f64>, SliderChangeReason)>;

/// Provided by the root to its parts.
#[derive(Clone, Copy)]
pub struct SliderScope {
    values: Held<Vec<f64>>,
    range: CopyValue<SliderRange>,
    collision: CopyValue<ThumbCollision>,
    on_details: CopyValue<Option<DetailedChange>>,
    on_committed: CopyValue<Option<Callback<Vec<f64>>>>,
    focuses: CopyValue<Vec<FocusHandle>>,
    dragging: Signal<bool>,
    active: Signal<Option<usize>>,
    last_used: Signal<Option<usize>>,
    /// The thumb under a press, told by the thumb before the control hears the press.
    touched: CopyValue<Option<usize>>,
    press: CopyValue<Press>,
    format: CopyValue<Option<NumberFormatOptions>>,
    orientation: Orientation,
    is_vertical: bool,
    is_disabled: bool,
}

impl SliderScope {
    fn mark(self, element: Boxed) -> Boxed {
        let element = element
            .data("disabled", self.is_disabled)
            .data("dragging", self.dragging.get());
        mark_orientation(element, self.orientation)
    }

    fn shown(self) -> Vec<f64> {
        let range = *self.range.peek();
        shown_values(&self.values.peek(), &range)
    }

    fn change(self, next: Vec<f64>, reason: SliderChangeReason) -> bool {
        let is_same = next == self.shown();
        let is_invalid = next.iter().any(|value| value.is_nan());
        if is_same || is_invalid {
            return false;
        }
        self.values.change(next.clone());
        let on_details = self.on_details.peek().clone();
        if let Some(on_details) = on_details {
            on_details.call((next, reason));
        }
        true
    }

    fn commit(self, values: Vec<f64>) {
        let on_committed = self.on_committed.peek().clone();
        if let Some(on_committed) = on_committed {
            on_committed.call(values);
        }
    }

    fn step_to(self, input: f64, index: usize, reason: SliderChangeReason) {
        let range = *self.range.peek();
        let next = slider_value(input, index, &self.shown(), &range);
        if !keeps_min_distance(&next, &range) {
            return;
        }
        let is_applied = self.change(next.clone(), reason);
        if is_applied {
            self.commit(next);
        }
    }

    fn hear(self, step: PointerStep, spot: PointerSpot) {
        match step {
            PointerStep::Press => self.take(spot),
            PointerStep::Drag => self.drag(spot, SliderChangeReason::Drag),
            PointerStep::Release => self.release(),
            PointerStep::Hover | PointerStep::Leave => {}
        }
    }

    fn take(self, spot: PointerSpot) {
        let values = self.shown();
        let range = *self.range.peek();
        let touched = self.touched.get();
        self.touched.set(None);
        let pointer = self.along(spot);
        let distances: Vec<_> = values
            .iter()
            .map(|value| {
                let middle = self.middle_of(*value, spot);
                Some((pointer - middle).abs())
            })
            .collect();
        let Some(thumb) = pressed_thumb(touched, &values, range.max, &distances) else {
            return;
        };
        let mut offset = 0.0;
        if touched.is_some() {
            offset = pointer - self.middle_of(values[thumb], spot);
        }
        let is_range = values.len() > 1;
        self.press.set(Press {
            thumb: Some(thumb),
            offset,
            initial: is_range.then_some(values),
            current: None,
        });
        self.focus(thumb);
        self.dragging.set(true);
        if touched.is_none() {
            self.drag(spot, SliderChangeReason::TrackPress);
        }
    }

    fn drag(self, spot: PointerSpot, reason: SliderChangeReason) {
        let press = self.press.peek().clone();
        let Some(thumb) = press.thumb else {
            return;
        };
        let values = self.shown();
        if thumb >= values.len() {
            return;
        }
        let range = *self.range.peek();
        let geometry = self.geometry(spot);
        let x = f64::from(spot.position.x);
        let y = f64::from(spot.position.y);
        let next_value = pointer_value(&geometry, x, y, press.offset, &range);
        let input = CollisionInput {
            values: &values,
            current: press.current.as_deref(),
            initial: press.initial.as_deref(),
            pressed_index: thumb,
            next_value,
        };
        let collision = *self.collision.peek();
        let outcome = resolve_thumb_collision(collision, input, &range);
        if !keeps_min_distance(&outcome.values, &range) {
            return;
        }
        let is_applied = self.change(outcome.values.clone(), reason);
        if !is_applied {
            return;
        }
        self.press
            .with_mut(|press| press.current = Some(outcome.values));
        if outcome.did_swap {
            self.press.with_mut(|press| {
                press.thumb = Some(outcome.thumb_index);
                press.offset = 0.0;
            });
            self.focus(outcome.thumb_index);
        }
    }

    fn release(self) {
        let press = self.press.peek().clone();
        if press.thumb.is_none() {
            return;
        }
        self.press.set(Press::default());
        self.dragging.set(false);
        self.active.set(None);
        if let Some(values) = press.current {
            self.commit(values);
        }
    }

    fn focus(self, thumb: usize) {
        let focus = self.focuses.peek().get(thumb).cloned();
        if let Some(focus) = focus {
            control::focus(&focus);
        }
    }

    fn along(self, spot: PointerSpot) -> f64 {
        if self.is_vertical {
            return f64::from(spot.position.y);
        }
        f64::from(spot.position.x)
    }

    fn middle_of(self, value: f64, spot: PointerSpot) -> f64 {
        let range = *self.range.peek();
        let share = value_to_percent(value, range.min, range.max) / 100.0;
        if self.is_vertical {
            let bottom = f64::from(spot.bounds.bottom());
            return bottom - spot.height() * share;
        }
        let left = f64::from(spot.bounds.left());
        left + spot.width() * share
    }

    fn geometry(self, spot: PointerSpot) -> ControlGeometry {
        ControlGeometry {
            left: f64::from(spot.bounds.left()),
            right: f64::from(spot.bounds.right()),
            bottom: f64::from(spot.bounds.bottom()),
            width: spot.width(),
            height: spot.height(),
            vertical: self.is_vertical,
            ..ControlGeometry::default()
        }
    }

    fn press_key(self, index: usize, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let Some(key) = SliderKey::from_key(&web_key(&event.keystroke)) else {
            return;
        };
        if key.is_composite() {
            cx.stop_propagation();
        }
        window.prevent_default();
        let press = KeyPress {
            key,
            shift: event.keystroke.modifiers.shift,
            rtl: false,
        };
        let range = *self.range.peek();
        let next = key_value(press, index, &self.shown(), &range);
        self.step_to(next, index, SliderChangeReason::Keyboard);
    }
}

/// One thumb fills the track from its start, several fill it between the first and the last.
fn filled_part(values: &[f64], range: &SliderRange) -> (f64, f64) {
    let first = values.first().copied().unwrap_or(range.min);
    let last = values.last().copied().unwrap_or(range.min);
    let end = value_to_percent(last, range.min, range.max);
    let is_range = values.len() > 1;
    if is_range {
        let start = value_to_percent(first, range.min, range.max);
        return (start, end);
    }
    (0.0, end)
}

control! {
    Slider as "slider" {
        props {
            min: f64 = 0.0,
            max: f64 = 100.0,
            step: f64 = 1.0,
            large_step: f64 = 10.0,
            min_steps_between_values: f64 = 0.0,
            orientation: Orientation = Orientation::default(),
            disabled: bool = false,
            thumb_collision: ThumbCollision = ThumbCollision::default(),
        }
        options {
            value: Vec<f64>,
            default_value: Vec<f64>,
            format: NumberFormatOptions,
        }
        texts { name }
        events {
            on_value_change(Vec<f64>),
            on_value_change_details((Vec<f64>, SliderChangeReason)),
            on_value_committed(Vec<f64>),
        }
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let range = SliderRange {
            min: self.min,
            max: self.max,
            step: self.step,
            large_step: self.large_step,
            min_steps_between_values: self.min_steps_between_values,
        };
        let min = self.min;
        let default_value = self.default_value;
        let values = use_held(
            window,
            cx,
            self.value,
            || default_value.unwrap_or_else(|| vec![min]),
            self.on_value_change,
        );
        let scope = SliderScope {
            values,
            range: use_hook(window, cx, || CopyValue::new(range)),
            collision: use_hook(window, cx, || CopyValue::new(ThumbCollision::default())),
            on_details: use_hook(window, cx, || CopyValue::new(None)),
            on_committed: use_hook(window, cx, || CopyValue::new(None)),
            focuses: use_hook(window, cx, || CopyValue::new(Vec::new())),
            dragging: use_signal(window, cx, || false),
            active: use_signal(window, cx, || None),
            last_used: use_signal(window, cx, || None),
            touched: use_hook(window, cx, || CopyValue::new(None)),
            press: use_hook(window, cx, || CopyValue::new(Press::default())),
            format: use_hook(window, cx, || CopyValue::new(None)),
            orientation: self.orientation,
            is_vertical: self.orientation == Orientation::Vertical,
            is_disabled: self.disabled,
        };
        scope.range.set(range);
        scope.collision.set(self.thumb_collision);
        scope.on_details.set(self.on_value_change_details);
        scope.on_committed.set(self.on_value_committed);
        scope.format.set(self.format);
        let shown = shown_values(&values.get(), &range);
        let mut focuses = scope.focuses.peek().clone();
        focuses.resize_with(shown.len(), || cx.focus_handle());
        scope.focuses.set(focuses);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Group);
        let root = scope.mark(attributes.draw(self.look));
        provide(scope, root.children(self.children))
    }
}

control! { SliderControl as "slider-control" {} }

impl RenderOnce for SliderControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<SliderScope>(window, cx);
        let area = use_pointer_area(window, cx);
        let is_enabled = !scope.is_disabled;
        let layer = area.layer(move |step, spot| scope.hear(step, spot));
        let control = self.attributes.draw(self.look);
        scope
            .mark(control)
            .when(is_enabled, |control| control.child(layer))
            .children(self.children)
    }
}

control! { SliderTrack as "slider-track" {} }

impl RenderOnce for SliderTrack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<SliderScope>(window, cx);
        let look = cn([Look::new().relative(), self.look]);
        let track = self.attributes.draw(look);
        scope.mark(track).children(self.children)
    }
}

fn indicator_place(is_vertical: bool, start: f64, end: f64) -> Look {
    let from = relative(share_of(start));
    let length = relative(share_of(end - start));
    let look = Look::new().absolute();
    if is_vertical {
        return look.left_0().w_full().bottom(from).h(length);
    }
    look.top_0().h_full().left(from).w(length)
}

control! { SliderIndicator as "slider-indicator" {} }

impl RenderOnce for SliderIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<SliderScope>(window, cx);
        let range = *scope.range.peek();
        let shown = shown_values(&scope.values.get(), &range);
        let (start, end) = filled_part(&shown, &range);
        let place = indicator_place(scope.is_vertical, start, end);
        let indicator = self.attributes.draw(cn([self.look, place]));
        scope.mark(indicator).children(self.children)
    }
}

fn thumb_place(is_vertical: bool, percent: f64, layer: Option<u8>) -> Look {
    let along = relative(share_of(percent));
    let layer = i32::from(layer.unwrap_or_default());
    let look = Look::new().absolute().z(layer);
    if is_vertical {
        return look
            .bottom(along)
            .left(relative(0.5))
            .translate(relative(-0.5), relative(0.5));
    }
    look.left(along)
        .top(relative(0.5))
        .translate(relative(-0.5), relative(-0.5))
}

fn spoken_orientation(is_vertical: bool) -> accesskit::Orientation {
    if is_vertical {
        return accesskit::Orientation::Vertical;
    }
    accesskit::Orientation::Horizontal
}

control! {
    SliderThumb as "slider-thumb" {
        props { index: usize = 0 }
        options { value_text: ValueText }
    }
}

impl RenderOnce for SliderThumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let index = self.index;
        let scope = use_context::<SliderScope>(window, cx);
        let own_focus = control::use_focus_handle(window, cx);
        let known_focus = scope.focuses.peek().get(index).cloned();
        let focus = known_focus.unwrap_or(own_focus);
        let on_focus = EventHandler::new(move |()| {
            scope.active.set(Some(index));
            scope.last_used.set(Some(index));
        });
        let on_blur = EventHandler::new(move |()| scope.active.set(None));
        let events = FocusEvents {
            on_focus: Some(on_focus),
            on_blur: Some(on_blur),
            on_mounted: None,
        };
        use_focus_events(window, cx, &focus, events);
        let range = *scope.range.peek();
        let values = shown_values(&scope.values.get(), &range);
        let value = values.get(index).copied().unwrap_or(range.min);
        let percent = value_to_percent(value, range.min, range.max);
        let is_range = values.len() > 1;
        let active = scope.active.get();
        let last_used = scope.last_used.get();
        let layer = thumb_z_index(is_range, index, active, last_used);
        let place = thumb_place(scope.is_vertical, percent, layer);
        let format = *scope.format.peek();
        let value_text = match self.value_text {
            Some(write) => {
                let written = formatted_number(value, format.as_ref());
                Some(write.call((written, value, index)))
            }
            None => formatted_value_text(&values, index, format.as_ref()),
        };
        let nudge = move |direction: f64| {
            let shown = scope.shown();
            let from = shown.get(index).copied().unwrap_or(range.min);
            let next = from + direction * range.step;
            scope.step_to(next, index, SliderChangeReason::InputChange);
        };
        let is_enabled = !scope.is_disabled;
        let focus = self.attributes.focus_of(window, cx, &focus, is_enabled);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Slider);
        let thumb = attributes
            .draw(cn([self.look, place]))
            .aria_orientation(spoken_orientation(scope.is_vertical))
            .aria_numeric_value(value)
            .aria_min_numeric_value(range.min)
            .aria_max_numeric_value(range.max)
            .aria_numeric_value_step(range.step)
            .when_some(value_text, |thumb, text| thumb.aria_value(text));
        scope
            .mark(thumb)
            .when(is_enabled, |thumb| {
                thumb
                    .track_focus(&focus)
                    .on_mouse_down(MouseButton::Left, move |_, _, _| {
                        scope.touched.set(Some(index));
                    })
                    .on_key_down(move |event, window, cx| {
                        scope.press_key(index, event, window, cx);
                    })
                    .on_a11y_action(accesskit::Action::Increment, move |_, _, _| nudge(1.0))
                    .on_a11y_action(accesskit::Action::Decrement, move |_, _, _| nudge(-1.0))
            })
            .children(self.children)
    }
}

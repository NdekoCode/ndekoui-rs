use gpui::{FocusHandle, KeyDownEvent, Role, accesskit};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{FocusEvents, use_focus_events, use_held};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::{
    CollisionInput, ControlGeometry, KeyPress, SliderKey, SliderRange, formatted_number,
    formatted_value_text, keeps_min_distance, key_value, pointer_value, pressed_thumb,
    resolve_thumb_collision, shown_values, slider_value, thumb_z_index, value_to_percent,
};

pub use ndekoui_gpui::Orientation;
pub use ndekoui_gpui::slider::{SliderChangeReason, ThumbCollision};

const GROUP: &str = "thumb";
const DRAGGING: &str = "dragging";

fn root(is_vertical: bool) -> Look {
    if is_vertical {
        return Look::new().h_full();
    }
    Look::new().w_full()
}

fn control_look(is_vertical: bool) -> Look {
    let look = Look::new()
        .relative()
        .flex()
        .items_center()
        .select_none()
        .disabled(|look| look.opacity(0.5));
    if is_vertical {
        return look.h_full().min_h(rems(10.0)).flex_col().px_2();
    }
    look.w_full().py_2()
}

fn track(is_vertical: bool) -> Look {
    let look = Look::new()
        .relative()
        .flex_grow_1()
        .rounded_full()
        .bg(theme().foreground.opacity(0.1));
    if is_vertical {
        return look.h_full().w_1();
    }
    look.h_1().w_full()
}

fn indicator(is_vertical: bool, start: f64, end: f64) -> Look {
    let from = relative(share_of(start));
    let length = relative(share_of(end - start));
    let look = Look::new().absolute().rounded_full().bg(theme().primary);
    if is_vertical {
        return look.left_0().w_full().bottom(from).h(length);
    }
    look.top_0().h_full().left(from).w(length)
}

fn thumb() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.18)).blur_radius(px(3.0));
    Look::new()
        .group(GROUP)
        .size_4()
        .flex_shrink_0()
        .rounded_full()
        .bg(white())
        .shadow_css(&[shade])
        .ring(theme.hairline, theme.foreground.opacity(0.15))
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::OutStrong)
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.3)))
        .when_data(DRAGGING, |look| look.scale(1.1))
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

fn thumb_value() -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .bottom(relative(1.0))
        .left(relative(0.5))
        .mb_2()
        .translate_x(relative(-0.5))
        .rounded(theme.radius_md)
        .bg(theme.foreground)
        .px_1p5()
        .py_0p5()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(theme.background)
        .tabular()
        .origin(0.5, 1.0)
        .scale(0.95)
        .opacity(0.0)
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .group_data(GROUP, DRAGGING, |look| look.scale(1.0).opacity(1.0))
        .group_focus_visible(GROUP, |look| look.scale(1.0).opacity(1.0))
}

fn share_of(percent: f64) -> f32 {
    let share = percent / 100.0;
    share as f32
}

control! {
    /// The value above a thumb, shown while it is dragged or has the keyboard focus.
    SliderThumbValue as "slider-thumb-value" {}
}

impl RenderOnce for SliderThumbValue {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes
            .silent()
            .draw(cn([thumb_value(), self.look]))
            .children(self.children)
    }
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

#[derive(Clone, Copy)]
struct SliderScope {
    values: control::Held<Vec<f64>>,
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
    is_vertical: bool,
}

impl SliderScope {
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

struct Thumb {
    key: Key,
    index: usize,
    scope: SliderScope,
    focus: FocusHandle,
    is_disabled: bool,
    label: Option<SharedString>,
    value_text: Option<String>,
    look: Look,
    content: Option<AnyElement>,
}

component!(Thumb);

impl Thumb {
    fn spoken_orientation(&self) -> accesskit::Orientation {
        if self.scope.is_vertical {
            return accesskit::Orientation::Vertical;
        }
        accesskit::Orientation::Horizontal
    }
}

impl RenderOnce for Thumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let orientation = self.spoken_orientation();
        let index = self.index;
        let scope = self.scope;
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
        use_focus_events(window, cx, &self.focus, events);
        let values = scope.shown();
        let range = *scope.range.peek();
        let value = values.get(index).copied().unwrap_or(range.min);
        let percent = value_to_percent(value, range.min, range.max);
        let is_range = values.len() > 1;
        let active = scope.active.get();
        let last_used = scope.last_used.get();
        let layer = thumb_z_index(is_range, index, active, last_used);
        let place = thumb_place(scope.is_vertical, percent, layer);
        let is_enabled = !self.is_disabled;
        let nudge = move |direction: f64| {
            let shown = scope.shown();
            let from = shown.get(index).copied().unwrap_or(range.min);
            let next = from + direction * range.step;
            scope.step_to(next, index, SliderChangeReason::InputChange);
        };
        let focus = self.focus.tab_index(0).tab_stop(true);
        div()
            .id(("slider-thumb", index))
            .look(cn([thumb(), self.look, place]))
            .data("index", true)
            .role(Role::Slider)
            .aria_orientation(orientation)
            .aria_numeric_value(value)
            .aria_min_numeric_value(range.min)
            .aria_max_numeric_value(range.max)
            .aria_numeric_value_step(range.step)
            .when_some(self.label, |thumb, label| thumb.aria_label(label))
            .when_some(self.value_text, |thumb, text| thumb.aria_value(text))
            .data("disabled", self.is_disabled)
            .data(DRAGGING, scope.dragging.get())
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
            .children(self.content)
    }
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
            thumb_labels: Vec<String> = Vec::new(),
            thumb_look: Look = Look::new(),
            track_look: Look = Look::new(),
            indicator_look: Look = Look::new(),
        }
        options {
            value: Vec<f64>,
            default_value: Vec<f64>,
            format: NumberFormatOptions,
            thumb_content: Callback<usize, AnyElement>,
            get_aria_value_text: ValueText,
        }
        texts { name }
        events {
            on_value_change(Vec<f64>),
            on_value_change_details((Vec<f64>, SliderChangeReason)),
            on_value_committed(Vec<f64>),
        }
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

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_vertical = self.orientation == Orientation::Vertical;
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
            is_vertical,
        };
        scope.range.set(range);
        scope.collision.set(self.thumb_collision);
        scope.on_details.set(self.on_value_change_details);
        scope.on_committed.set(self.on_value_committed);
        let area = use_pointer_area(window, cx);

        let shown = shown_values(&values.get(), &range);
        let mut focuses = scope.focuses.peek().clone();
        focuses.resize_with(shown.len(), || cx.focus_handle());
        scope.focuses.set(focuses.clone());
        let mut thumbs = Vec::new();
        for (index, focus) in focuses.into_iter().enumerate() {
            let value_text = match &self.get_aria_value_text {
                Some(write) => {
                    let written = formatted_number(shown[index], self.format.as_ref());
                    Some(write.call((written, shown[index], index)))
                }
                None => formatted_value_text(&shown, index, self.format.as_ref()),
            };
            let label = self.thumb_labels.get(index).cloned();
            let content = self.thumb_content.as_ref().map(|draw| draw.call(index));
            let thumb = Thumb {
                key: Key::here(),
                index,
                scope,
                focus,
                is_disabled: self.disabled,
                label: label.map(SharedString::from),
                value_text,
                look: self.thumb_look.clone(),
                content,
            };
            thumbs.push(thumb.key(index));
        }

        let (start, end) = filled_part(&shown, &range);
        let filled = cn([indicator(is_vertical, start, end), self.indicator_look]);
        let track = div()
            .look(cn([track(is_vertical), self.track_look]))
            .child(div().look(filled))
            .children(thumbs);
        let is_enabled = !self.disabled;
        let layer = area.layer(move |step, spot| scope.hear(step, spot));
        let control = div()
            .look(control_look(is_vertical))
            .data("disabled", self.disabled)
            .when(is_enabled, |control| control.child(layer))
            .child(track);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Group);
        attributes
            .draw(cn([root(is_vertical), self.look]))
            .data("disabled", self.disabled)
            .data(DRAGGING, scope.dragging.get())
            .child(control)
            .children(self.children)
    }
}

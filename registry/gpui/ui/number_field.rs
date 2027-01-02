#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, KeyDownEvent, Modifiers, MouseDownEvent, Role};
use gpui_base::A11yDisabledExt;
use gpui_base::input::InputMode;
use ndekoui_gpui::control;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::number_field::{
    NumberFieldBlur, NumberFieldChangeReason, NumberFieldKey, NumberFieldKeyAction,
    NumberFieldRules, is_change,
};
pub use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::{FormEvent, TextSettings, focus_act, paint_text, use_text_field};
use ndekoui_gpui::time::{Ticker, wait_ms};

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};

const PIXELS_PER_STEP: f64 = 4.0;
const PRECISION: f64 = 1_000_000.0;
const REPEAT_AFTER_MS: u64 = 400;
const REPEAT_EVERY_MS: u64 = 60;

fn group() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    Look::new()
        .flex()
        .h_8()
        .items_stretch()
        .overflow_hidden()
        .disabled(|look| look.opacity(0.5))
        .focus_within(move |look| {
            look.border_color(ink.opacity(0.3))
                .ring(px(3.0), theme.ring.opacity(0.25))
                .dark(move |look| look.border_color(ink.opacity(0.25)))
        })
}

fn step_button(direction: f64) -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let look = Look::new()
        .flex()
        .h_full()
        .aspect_square()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .text_color(theme.muted_foreground)
        .select_none()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(ink.opacity(0.03)).text_color(ink))
        .active(move |look| look.bg(ink.opacity(0.06)))
        .disabled(|look| look.cursor_default().opacity(0.5));
    // The clip of a box is square, so the outer buttons round their own corners.
    let is_last = direction > 0.0;
    if is_last {
        return look.rounded_r(theme.radius_md);
    }
    look.rounded_l(theme.radius_md)
}

fn separator() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    Look::new()
        .w(theme.hairline)
        .flex_shrink_0()
        .bg(ink.opacity(0.12))
        .dark(move |look| look.bg(ink.opacity(0.15)))
}

fn input() -> Look {
    Look::new()
        .flex()
        .h_full()
        .min_w_0()
        .flex_1()
        .cursor_text()
        .items_center()
        .px_2p5()
        .text_center()
        .tabular()
}

fn scrub() -> Look {
    let line = theme().foreground.opacity(0.3);
    Look::new()
        .relative()
        .cursor_ew_resize()
        .select_none()
        .hover(move |look| look.underline().text_decoration_color(line))
}

fn error_look() -> Look {
    Look::new()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .text_color(theme().destructive_ink)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(px(-2.0)).opacity(0.0))
        .motion_reduce(|look| look.no_transition())
}

fn within(value: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let raised = min.map_or(value, |min| value.max(min));
    max.map_or(raised, |max| raised.min(max))
}

fn scrubbed_of(start: f64, offset: f64, step: f64) -> f64 {
    let steps = (offset / PIXELS_PER_STEP).round();
    let moved = start + steps * step;
    (moved * PRECISION).round() / PRECISION
}

fn press_reason_of(direction: f64) -> NumberFieldChangeReason {
    let is_up = direction > 0.0;
    if is_up {
        return NumberFieldChangeReason::IncrementPress;
    }
    NumberFieldChangeReason::DecrementPress
}

/// The number, and the text that shows it while someone types.
#[derive(Clone, Copy)]
struct Number {
    own_value: Signal<Option<f64>>,
    /// A caller that clears the number hands nothing: the own value, cleared too, then shows.
    given: CopyValue<Option<f64>>,
    on_change: CopyValue<Option<EventHandler<Option<f64>>>>,
    rules: CopyValue<NumberFieldRules>,
    typed: Signal<String>,
    /// The text is the one typed, not the number written with its format.
    is_typing: Signal<bool>,
}

impl Number {
    fn value(self) -> Option<f64> {
        let own_value = self.own_value.get();
        self.given.get().or(own_value)
    }

    fn value_now(self) -> Option<f64> {
        let own_value = *self.own_value.peek();
        self.given.get().or(own_value)
    }

    fn set(self, next: Option<f64>) {
        self.own_value.set(next);
        let on_change = self.on_change.peek().clone();
        if let Some(on_change) = on_change {
            on_change.call(next);
        }
    }

    fn text(self) -> String {
        if self.is_typing.get() {
            return self.typed.cloned();
        }
        self.rules.peek().text_of(self.value())
    }

    fn text_now(self) -> String {
        let is_typing = *self.is_typing.peek();
        if is_typing {
            return self.typed.peek().clone();
        }
        self.rules.peek().text_of(self.value_now())
    }

    fn change(
        self,
        next: Option<f64>,
        reason: NumberFieldChangeReason,
        direction: Option<f64>,
    ) -> bool {
        let value = self.value_now();
        let rules = *self.rules.peek();
        let validated = rules.validated(next, direction.is_some());
        let allows_sync = !*self.is_typing.peek();
        let changes = is_change(validated, next, value, reason, allows_sync);
        if changes {
            self.set(validated);
        }
        changes
    }

    /// Whether the number moved: it stays at its bounds.
    fn step(
        self,
        direction: f64,
        modifiers: Modifiers,
        from: Option<f64>,
        reason: NumberFieldChangeReason,
    ) -> bool {
        let start = from.or(self.value_now());
        let Some(start) = start else {
            return self.change(Some(0.0), reason, None);
        };
        let amount = self
            .rules
            .peek()
            .step_amount(modifiers.alt, modifiers.shift);
        let next = start + amount * direction;
        self.change(Some(next), reason, Some(direction))
    }

    fn read_typed(self, typed: String) {
        self.is_typing.set(true);
        let is_blank = typed.trim().is_empty();
        if is_blank {
            self.typed.set(typed);
            self.change(None, NumberFieldChangeReason::InputClear, None);
            return;
        }
        let rules = *self.rules.peek();
        let parsed = rules.parse(&typed);
        let is_refused = parsed.is_none() && !rules.is_typeable(&typed);
        if is_refused {
            return;
        }
        self.typed.set(typed);
        if parsed.is_some() {
            self.change(parsed, NumberFieldChangeReason::InputChange, None);
        }
    }

    /// What was typed counts before a press on a button.
    fn commit_typed(self, reason: NumberFieldChangeReason) {
        let was_typing = *self.is_typing.peek();
        let shown = self.text_now();
        self.is_typing.set(false);
        if !was_typing {
            return;
        }
        let parsed = self.rules.peek().parse(&shown);
        if parsed.is_some() {
            self.change(parsed, reason, None);
        }
    }

    fn leave(self) {
        let was_typing = *self.is_typing.peek();
        let shown = self.text_now();
        self.is_typing.set(false);
        let value = self.value_now();
        let blur = self.rules.peek().blur_of(&shown, value, was_typing);
        match blur {
            NumberFieldBlur::Clear => {
                self.change(None, NumberFieldChangeReason::InputClear, None);
            }
            NumberFieldBlur::Unread => {}
            NumberFieldBlur::Commit(committed) => {
                if committed != value {
                    self.change(committed, NumberFieldChangeReason::InputBlur, None);
                }
            }
        }
    }

    fn press_key(self, event: &KeyDownEvent) {
        let modifiers = event.keystroke.modifiers;
        let was_typing = *self.is_typing.peek();
        let shown = self.text_now();
        let rules = *self.rules.peek();
        let name = web_key(&event.keystroke);
        let key = NumberFieldKey {
            key: &name,
            alt: modifiers.alt,
            ctrl: modifiers.control,
            meta: modifiers.platform,
            is_composing: false,
            selection: None,
        };
        let reason = NumberFieldChangeReason::Keyboard;
        match rules.key_action(&key, &shown) {
            NumberFieldKeyAction::Pass => return,
            NumberFieldKeyAction::Refuse => {}
            NumberFieldKeyAction::Step(direction) => {
                self.is_typing.set(false);
                let from = rules.parse(&shown).filter(|_| was_typing);
                self.step(direction, modifiers, from, reason);
            }
            NumberFieldKeyAction::Bound(bound) => {
                self.is_typing.set(false);
                self.change(Some(bound), reason, None);
            }
        }
        control::prevent_default();
    }
}

struct Stepper {
    key: Key,
    number: Number,
    direction: f64,
    label: String,
    is_disabled: bool,
    take_focus: control::Act,
}

component!(Stepper);

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let number = self.number;
        let direction = self.direction;
        let reason = press_reason_of(direction);
        let value = number.value();
        let is_at_bound = number.rules.peek().is_at_bound(value, direction);
        let is_disabled = self.is_disabled || is_at_bound;
        let repeating = use_hook(window, cx, || CopyValue::new(None::<Task>));
        let was_pressed = use_hook(window, cx, || CopyValue::new(false));
        let stop = move || {
            let running = *repeating.peek();
            if let Some(running) = running {
                running.cancel();
            }
            repeating.set(None);
        };
        if is_disabled {
            stop();
        }
        let take_focus = self.take_focus;
        let press = move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
            window.prevent_default();
            was_pressed.set(true);
            number.commit_typed(reason);
            take_focus(window, cx);
            let modifiers = event.modifiers;
            let has_stepped = number.step(direction, modifiers, None, reason);
            stop();
            if !has_stepped {
                return;
            }
            let running = spawn(async move {
                wait_ms(REPEAT_AFTER_MS).await;
                let mut ticker = Ticker::every_ms(REPEAT_EVERY_MS);
                while ticker.next().await {
                    let has_stepped = number.step(direction, modifiers, None, reason);
                    if !has_stepped {
                        break;
                    }
                }
            });
            repeating.set(Some(running));
        };
        // A press has already stepped. A click without one comes from a finger or a screen reader.
        let click = move |event: &ClickEvent, _: &mut Window, _: &mut App| {
            let is_done = was_pressed.get();
            was_pressed.set(false);
            if is_done {
                return;
            }
            number.commit_typed(reason);
            number.step(direction, event.modifiers(), None, reason);
        };
        let icon_look = Look::new().size_4();
        let is_up = direction > 0.0;
        let icon = if is_up {
            PlusIcon::new().look(icon_look).into_any_element()
        } else {
            MinusIcon::new().look(icon_look).into_any_element()
        };
        div()
            .id("number-field-step")
            .look(step_button(direction))
            .role(Role::Button)
            .aria_label(self.label)
            .data("disabled", is_disabled)
            .when(!is_disabled, |button| {
                button
                    .on_mouse_down(MouseButton::Left, press)
                    .on_click(click)
            })
            .on_mouse_up(MouseButton::Left, move |_, _, _| stop())
            .on_mouse_up_out(MouseButton::Left, move |_, _, _| {
                stop();
                was_pressed.set(false);
            })
            .on_hover(move |is_over, _, _| {
                if !is_over {
                    stop();
                }
            })
            .child(icon)
            .a11y_disabled(is_disabled)
    }
}

/// The group reads the state of the field around it, so it is a component inside the field.
struct NumberGroup {
    key: Key,
    number: Number,
    label: SharedString,
    is_invalid: bool,
}

component!(NumberGroup);

impl RenderOnce for NumberGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let number = self.number;
        let settings = TextSettings {
            value: Some(number.text().into()),
            label: Some(self.label.clone()),
            on_input: Some(EventHandler::new(move |event: FormEvent| {
                number.read_typed(event.value());
            })),
            on_blur: Some(EventHandler::new(move |()| number.leave())),
            on_key_down: Some(EventHandler::new(move |event| number.press_key(&event))),
            ..TextSettings::default()
        };
        let text = use_text_field::<InputMode>(window, cx, settings);
        let look = input();
        paint_text(&text.state, &look, cx);
        let is_disabled = text.field.disabled;
        let take_focus = focus_act(&text.focus);
        let less = Stepper {
            key: Key::here(),
            number,
            direction: -1.0,
            label: format!("Decrease {}", self.label),
            is_disabled,
            take_focus: take_focus.clone(),
        };
        let more = Stepper {
            key: Key::here(),
            number,
            direction: 1.0,
            label: format!("Increase {}", self.label),
            is_disabled,
            take_focus: take_focus.clone(),
        };
        let editor = div()
            .look(look)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let is_free = !window.default_prevented() && !is_disabled;
                if is_free {
                    window.prevent_default();
                    take_focus(window, cx);
                }
            })
            .child(
                div()
                    .look(Look::new().flex_1().min_w_0())
                    .child(TypedText::new(text.state)),
            );
        div()
            .id("number-field-group")
            .look(cn([control_recipe(), group()]))
            .role(Role::Group)
            .data("disabled", is_disabled)
            .data("invalid", self.is_invalid)
            .child(less)
            .child(div().look(separator()))
            .child(editor)
            .child(div().look(separator()))
            .child(more)
    }
}

pub struct NumberField {
    key: Key,
    label: SharedString,
    description: Option<SharedString>,
    error: Option<SharedString>,
    value: Option<f64>,
    default_value: f64,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    format: NumberFormatOptions,
    disabled: bool,
    on_value_change: Option<EventHandler<Option<f64>>>,
    look: Look,
}

component!(NumberField);
ndekoui_gpui::default_new!(NumberField);

impl NumberField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            description: None,
            error: None,
            value: None,
            default_value: 0.0,
            min: None,
            max: None,
            step: 1.0,
            format: NumberFormatOptions::default(),
            disabled: false,
            on_value_change: None,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: f64) -> Self {
        self.default_value = default_value;
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn format(mut self, format: NumberFormatOptions) -> Self {
        self.format = format;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Option<f64>) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rules = NumberFieldRules {
            min: self.min,
            max: self.max,
            step: self.step,
            locale: Default::default(),
            format: self.format,
        };
        let default_value = self.default_value;
        let number = Number {
            own_value: use_signal(window, cx, || Some(default_value)),
            given: use_hook(window, cx, || CopyValue::new(None)),
            on_change: use_hook(window, cx, || CopyValue::new(None)),
            rules: use_hook(window, cx, || CopyValue::new(rules)),
            typed: use_signal(window, cx, String::new),
            is_typing: use_signal(window, cx, || false),
        };
        number.rules.set(rules);
        number.given.set(self.value);
        number.on_change.set(self.on_value_change);

        let start = use_hook(window, cx, || CopyValue::new((0.0_f64, 0.0_f64)));
        let is_disabled = self.disabled;
        let (min, max, step) = (self.min, self.max, self.step);
        let area = use_pointer_area(window, cx);
        let layer = area.layer(move |pointer: PointerStep, spot: PointerSpot| {
            let x = f64::from(spot.position.x);
            let held = number.value_now();
            match pointer {
                PointerStep::Press => start.set((x, held.or(min).unwrap_or_default())),
                PointerStep::Drag if !is_disabled => {
                    let (from, value) = start.get();
                    let scrubbed = scrubbed_of(value, x - from, step);
                    let next = Some(within(scrubbed, min, max));
                    if next != held {
                        number.is_typing.set(false);
                        number.set(next);
                    }
                }
                _ => {}
            }
        });
        let name = div().look(scrub()).child(self.label.clone()).child(layer);
        let has_error = self.error.is_some();
        let group = NumberGroup {
            key: Key::here(),
            number,
            label: self.label.clone(),
            is_invalid: has_error,
        };
        let description = self
            .description
            .map(|description| FieldDescription::new().child(description));
        let error = self.error.map(|error| {
            div()
                .id("number-field-error")
                .look(error_look())
                .role(Role::Alert)
                .aria_label(error.clone())
                .child(error)
        });
        Field::new()
            .look(self.look)
            .disabled(is_disabled)
            .invalid(has_error)
            .child(FieldLabel::new().aria_label(self.label).child(name))
            .child(group)
            .children(description)
            .children(error)
    }
}

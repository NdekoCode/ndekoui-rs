//! A number field without a style: the text typed, the steps, and the bounds.

use gpui::{ClickEvent, KeyDownEvent, Modifiers, MouseDownEvent, Role};
use gpui_base::A11yDisabledExt;
use gpui_base::input::InputMode;
use ndekoui_core::field::FieldState;
pub use ndekoui_core::number_field::*;
use ndekoui_core::number_format::{NumberFormatOptions, NumberLocale};

use crate::control;
use crate::control::Attributes;
use crate::field_scope::{FieldScope, mark_field};
use crate::keyboard::web_key;
use crate::labels::use_labelled;
use crate::prelude::*;
use crate::text_field::{FormEvent, TextSettings, focus_act, paint_text, use_text_field};
use crate::time::{Ticker, wait_ms};

const REPEAT_AFTER_MS: u64 = 400;

const REPEAT_EVERY_MS: u64 = 60;

fn press_reason_of(direction: f64) -> NumberFieldChangeReason {
    let is_up = direction > 0.0;
    if is_up {
        return NumberFieldChangeReason::IncrementPress;
    }
    NumberFieldChangeReason::DecrementPress
}

type NumberChange = EventHandler<(Option<f64>, NumberFieldChangeReason)>;

/// The number, and the text that shows it while someone types. Provided by the root to its parts.
#[derive(Clone, Copy)]
struct Number {
    own_value: Signal<Option<f64>>,
    /// A caller that clears the number hands nothing: the own value, cleared too, then shows.
    given: CopyValue<Option<f64>>,
    on_change: CopyValue<Option<NumberChange>>,
    rules: CopyValue<NumberFieldRules>,
    typed: Signal<String>,
    /// The text is the one typed, not the number written with its format.
    is_typing: Signal<bool>,
    /// The focus of the input, that a press on a button gives back to it.
    take_focus: CopyValue<Option<control::Act>>,
    name: CopyValue<Option<SharedString>>,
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

    fn set(self, next: Option<f64>, reason: NumberFieldChangeReason) {
        self.own_value.set(next);
        let on_change = self.on_change.peek().clone();
        if let Some(on_change) = on_change {
            on_change.call((next, reason));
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
            self.set(validated, reason);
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

control! {
    NumberField as "number-field" {
        props {
            step: f64 = 1.0,
            locale: NumberLocale = NumberLocale::default(),
        }
        options {
            value: f64,
            default_value: f64,
            min: f64,
            max: f64,
            format: NumberFormatOptions,
        }
        events { on_value_change((Option<f64>, NumberFieldChangeReason)) }
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rules = NumberFieldRules {
            min: self.min,
            max: self.max,
            step: self.step,
            locale: self.locale,
            format: self.format.unwrap_or_default(),
        };
        let default_value = self.default_value;
        let number = Number {
            own_value: use_signal(window, cx, || default_value),
            given: use_hook(window, cx, || CopyValue::new(None)),
            on_change: use_hook(window, cx, || CopyValue::new(None)),
            rules: use_hook(window, cx, || CopyValue::new(rules)),
            typed: use_signal(window, cx, String::new),
            is_typing: use_signal(window, cx, || false),
            take_focus: use_hook(window, cx, || CopyValue::new(None)),
            name: use_hook(window, cx, || CopyValue::new(None)),
        };
        number.rules.set(rules);
        number.given.set(self.value);
        number.on_change.set(self.on_value_change);
        // The id names the input, as on the web: a press on its label gives it the focus.
        number.name.set(self.attributes.name());
        let field = self.attributes.draw(self.look);
        provide(number, field.children(self.children))
    }
}

fn field_state(window: &mut Window, cx: &mut App) -> FieldState {
    let around = try_use_context::<FieldScope>(window, cx);
    around.map(FieldScope::state).unwrap_or_default()
}

control! { NumberFieldGroup as "number-field-group" {} }

impl RenderOnce for NumberFieldGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = field_state(window, cx);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Group);
        let group = attributes.draw(self.look);
        mark_field(group, state).children(self.children)
    }
}

control! { NumberFieldInput as "number-field-input" {} }

impl RenderOnce for NumberFieldInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let number = use_context::<Number>(window, cx);
        let settings = TextSettings {
            value: Some(number.text().into()),
            label: self.attributes.label(),
            on_input: Some(EventHandler::new(move |event: FormEvent| {
                number.read_typed(event.value());
            })),
            on_blur: Some(EventHandler::new(move |()| number.leave())),
            on_key_down: Some(EventHandler::new(move |event| number.press_key(&event))),
            ..TextSettings::default()
        };
        let text = use_text_field::<InputMode>(window, cx, settings);
        let take_focus = focus_act(&text.focus);
        number.take_focus.set(Some(take_focus.clone()));
        let own_name = self.attributes.name();
        let root_name = number.name.peek().clone();
        if let Some(name) = own_name.or(root_name) {
            let take_focus = take_focus.clone();
            use_labelled(window, cx, name, move |window, cx| take_focus(window, cx));
        }
        let row = Look::new().flex().items_center().cursor_text();
        let look = cn([row, self.look]);
        paint_text(&text.state, &look, cx);
        let is_disabled = text.field.disabled;
        let is_focused = text.focus.is_focused(window);
        mark_field(self.attributes.silent().draw(look), text.field)
            .data("focus", is_focused)
            .data("focus-visible", is_focused)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let is_free = !window.default_prevented() && !is_disabled;
                if is_free {
                    window.prevent_default();
                    take_focus(window, cx);
                }
            })
            .child(div().flex_1().min_w_0().child(text.state))
    }
}

struct Stepper {
    key: Key,
    direction: f64,
    attributes: Attributes,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Stepper);

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let number = use_context::<Number>(window, cx);
        let state = field_state(window, cx);
        let direction = self.direction;
        let reason = press_reason_of(direction);
        let value = number.value();
        let is_at_bound = number.rules.peek().is_at_bound(value, direction);
        let is_disabled = state.disabled || is_at_bound;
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
        let press = move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
            window.prevent_default();
            was_pressed.set(true);
            number.commit_typed(reason);
            let take_focus = number.take_focus.peek().clone();
            if let Some(take_focus) = take_focus {
                take_focus(window, cx);
            }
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
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Button);
        let button = attributes.draw(self.look);
        mark_field(button, state)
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
            .children(self.children)
            .a11y_disabled(is_disabled)
    }
}

control! { NumberFieldIncrement as "number-field-increment" {} }

impl RenderOnce for NumberFieldIncrement {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        Stepper {
            key: Key::here(),
            direction: 1.0,
            attributes: self.attributes,
            look: self.look,
            children: self.children,
        }
    }
}

control! { NumberFieldDecrement as "number-field-decrement" {} }

impl RenderOnce for NumberFieldDecrement {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        Stepper {
            key: Key::here(),
            direction: -1.0,
            attributes: self.attributes,
            look: self.look,
            children: self.children,
        }
    }
}

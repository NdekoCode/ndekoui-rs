use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowLeftToLineIcon;
use ndekoui_gpui::prelude::*;

const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

const LONGEST: usize = 6;

fn pad_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(3)
        .gap_1p5()
        .rounded(theme().radius_lg)
}

fn pad_key_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .h_12()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .text_lg()
        .line_height(rems(1.75))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn with_digit(text: &str, digit: &str) -> String {
    if text == "0" {
        return digit.to_string();
    }
    if text.len() >= LONGEST {
        return text.to_string();
    }
    format!("{text}{digit}")
}

fn without_last(text: &str) -> String {
    let mut next = text.to_string();
    next.pop();
    if next.is_empty() {
        return "0".to_string();
    }
    next
}

fn typed_from(key: &str, text: &str) -> Option<String> {
    if key == "Backspace" {
        return Some(without_last(text));
    }
    let is_digit = key.len() == 1 && key.chars().all(|digit| digit.is_ascii_digit());
    if is_digit {
        return Some(with_digit(text, key));
    }
    None
}

struct PadKey {
    key: Key,
    digit: &'static str,
    value: String,
    on_change: EventHandler<String>,
}

component!(PadKey);

impl PadKey {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            digit: "",
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn digit(mut self, digit: &'static str) -> Self {
        self.digit = digit;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for PadKey {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            digit,
            value,
            on_change,
            ..
        } = self;

        html::button()
            .look(pad_key_look())
            .on_click({
                let digit = digit;
                move |_| on_change.call(with_digit(&value, digit))
            })
            .child(digit)
    }
}

pub struct Keypad {
    key: Key,
    value: String,
    on_change: EventHandler<String>,
}

component!(Keypad);
ndekoui_gpui::default_new!(Keypad);

#[allow(dead_code)]
impl Keypad {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for Keypad {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, on_change, ..
        } = self;

        let typed = value.clone();
        let shortened = without_last(&value);
        let press_key = {
            let on_change = on_change.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let Some(next) = typed_from(&key, &typed) else {
                    return;
                };
                prevent_default();
                on_change.call(next);
            }
        };
        html::tag()
            .look(pad_look())
            .role(Role::Group)
            .aria_label("Number of shares")
            .on_key_down(press_key)
            .children(DIGITS.into_iter().map(|digit| {
                PadKey::new()
                    .key(digit)
                    .digit(digit)
                    .value(value.clone())
                    .on_change({
                        let on_change = on_change.clone();
                        move |event| on_change.call(event)
                    })
            }))
            .child(
                html::button()
                    .look(cn([pad_key_look(), Look::new().text_size(px(13.0))]))
                    .on_click({
                        let on_change = on_change.clone();
                        move |_| on_change.call("0".to_string())
                    })
                    .child("Clear"),
            )
            .child(PadKey::new().digit("0").value(value.clone()).on_change({
                let on_change = on_change.clone();
                move |event| on_change.call(event)
            }))
            .child(
                html::button()
                    .look(pad_key_look())
                    .aria_label("Delete the last digit")
                    .on_click(move |_| on_change.call(shortened.clone()))
                    .child(ArrowLeftToLineIcon::new().look(Look::new().size_4())),
            )
    }
}

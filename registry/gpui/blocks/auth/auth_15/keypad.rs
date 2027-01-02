use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowLeftIcon;
use ndekoui_gpui::prelude::*;

use super::data::{CODE_LENGTH, DELETE_KEY, KEYS, typed_key_of};

fn key_look() -> Look {
    Look::new()
        .flex()
        .h_12()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_lg()
        .line_height(rems(1.75))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .select_none()
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.bg(theme().foreground.opacity(0.09)).scale(0.95))
        .disabled(|look| look.pointer_events_none().opacity(0.4))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn slot_look_of(index: usize, count: usize, has_error: bool) -> Look {
    if has_error {
        return Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink)
            .flex()
            .h(rems(3.25))
            .w_12()
            .items_center()
            .justify_center()
            .rounded(theme().radius_md)
            .text_xl()
            .line_height(rems(1.75))
            .font_weight(FontWeight::SEMIBOLD)
            .tabular()
            .transition(Moves::COLORS, 150, Curve::Default);
    }
    if index == count {
        return Look::new()
            .bg(theme().card)
            .ring(theme().hairline, theme().primary.opacity(0.6))
            .flex()
            .h(rems(3.25))
            .w_12()
            .items_center()
            .justify_center()
            .rounded(theme().radius_md)
            .text_xl()
            .line_height(rems(1.75))
            .font_weight(FontWeight::SEMIBOLD)
            .tabular()
            .transition(Moves::COLORS, 150, Curve::Default);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h(rems(3.25))
        .w_12()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_xl()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
}

pub struct CodeSlots {
    key: Key,
    code: String,
    has_error: bool,
}

roots!(CodeSlots);
ndekoui_gpui::default_new!(CodeSlots);

#[allow(dead_code)]
impl CodeSlots {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            code: String::new(),
            has_error: false,
        }
    }

    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = code.into();
        self
    }

    pub fn has_error(mut self, has_error: bool) -> Self {
        self.has_error = has_error;
        self
    }
}

impl RenderRoots for CodeSlots {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            code, has_error, ..
        } = self;

        let digits: Vec<char> = code.chars().collect();
        let count = digits.len();
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().justify_center().gap_2p5())
                    .data("aria-hidden", true)
                    .children((0..CODE_LENGTH).map(|index| {
                        div()
                            .id(index)
                            .look(slot_look_of(index, count, has_error))
                            .when_some(digits.get(index), |parent, digit| {
                                parent.child(digit.to_string())
                            })
                    })),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!("{count} of {CODE_LENGTH} digits typed")),
            )
    }
}

pub struct Keypad {
    key: Key,
    is_locked: bool,
    on_key: EventHandler<&'static str>,
}

component!(Keypad);
ndekoui_gpui::default_new!(Keypad);

#[allow(dead_code)]
impl Keypad {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_locked: false,
            on_key: Callback::new(|_| {}),
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_key(mut self, on_key: impl Fn(&'static str) + 'static) -> Self {
        self.on_key = Callback::new(on_key);
        self
    }
}

impl RenderOnce for Keypad {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_locked, on_key, ..
        } = self;

        let type_key = {
            let is_locked = is_locked.clone();
            let on_key = on_key.clone();
            move |event: KeyDownEvent| {
                if is_locked {
                    return;
                }
                let name = html::key_of(&event).to_string();
                if let Some(key) = typed_key_of(&name) {
                    on_key.call(key);
                }
            }
        };
        html::tag()
            .look(Look::new().grid().grid_cols(3).gap_1())
            .role(Role::Group)
            .aria_label("Keypad")
            .on_key_down(type_key)
            .children(KEYS.into_iter().map(|name| {
                if name.is_empty() {
                    return div().into_any_element();
                }
                if name == DELETE_KEY {
                    html::button()
                        .key(name)
                        .look(key_look())
                        .aria_label("Delete the last digit")
                        .disabled(is_locked)
                        .on_click({
                            let on_key = on_key.clone();
                            move |_| on_key.call(name)
                        })
                        .child(ArrowLeftIcon::new().look(Look::new().size_5()))
                        .into_any_element()
                } else {
                    html::button()
                        .key(name)
                        .look(key_look())
                        .disabled(is_locked)
                        .on_click({
                            let name = name;
                            let on_key = on_key.clone();
                            move |_| on_key.call(name)
                        })
                        .child(name)
                        .into_any_element()
                }
            }))
    }
}

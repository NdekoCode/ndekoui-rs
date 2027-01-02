use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;

use super::data::PAINTS;
use super::dom::hold_typing;
use super::model::Field;
use super::store::{Store, act};

fn swatch_look() -> Look {
    Look::new()
        .relative()
        .size_8()
        .cursor_pointer()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded_full()
        .ring(px(2.0), transparent_black())
        .transition(Moves::SHADOW | Moves::MOVE, 150, Curve::Default)
        .active(|look| look.scale(0.94))
        .focus_visible(|look| look.ring_color(theme().ring))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn swatch_ring_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new().ring_color(theme().primary);
    }
    Look::new()
}

fn tab_index_of(is_entry: bool) -> i32 {
    if is_entry {
        return 0;
    }
    -1
}

/// The arrow keys pick the paint before or after, around the list.
fn walk_paints(store: Store, index: usize, event: &KeyDownEvent) {
    hold_typing(event);
    let count = PAINTS.len();
    let next = match html::key_of(&event) {
        WebKey::ArrowRight | WebKey::ArrowDown => (index + 1) % count,
        WebKey::ArrowLeft | WebKey::ArrowUp => (index + count - 1) % count,
        _ => return,
    };
    prevent_default();
    act(store, |studio| studio.set_paint(next));
    page::focus_on(&format!("[data-swatch=\"{next}\"]"));
}

fn dot_look() -> Look {
    Look::new()
        .size_6()
        .rounded_full()
        .shadow_css(&[BoxShadow::new(px(0.0), px(0.0), black().opacity(0.12))
            .spread_radius(px(1.0))
            .inset()])
        .dark(|look| {
            look.shadow_css(&[BoxShadow::new(px(0.0), px(0.0), white().opacity(0.16))
                .spread_radius(px(1.0))
                .inset()])
        })
}

fn step_of(event: &KeyDownEvent) -> f64 {
    let mut step = 1.0;
    if event.keystroke.modifiers.shift {
        step = 10.0;
    }
    match html::key_of(&event) {
        WebKey::ArrowUp => step,
        WebKey::ArrowDown => -step,
        _ => 0.0,
    }
}

pub struct NumberInput {
    key: Key,
    store: Store,
    field: Field,
    value: f64,
}

component!(NumberInput);

#[allow(dead_code)]
impl NumberInput {
    #[track_caller]
    pub fn new(store: Store, field: Field) -> Self {
        Self {
            key: Key::here(),
            store,
            field,
            value: 0.0,
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            store,
            field,
            value,
            ..
        } = self;

        let typed = use_signal(window, cx, || None::<String>);
        let shown = typed().unwrap_or_else(|| value.round().to_string());
        let change = {
            let field = field.clone();
            let store = store.clone();
            move |text: String| {
                let number = text.trim().parse::<i32>();
                typed.set(Some(text));
                if let Ok(number) = number {
                    let number = f64::from(number);
                    act(store, |studio| studio.set_field(field, number));
                }
            }
        };
        let press = {
            let field = field.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                let step = step_of(&event);
                if step == 0.0 {
                    return;
                }
                prevent_default();
                typed.set(None);
                act(store, |studio| {
                    studio.set_field(field, value.round() + step)
                });
            }
        };
        html::label()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_11()
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(field.name()),
            )
            .child(
                Input::new()
                    .look(Look::new().h_8().min_w_0().flex_1().tabular())
                    .value(shown)
                    .on_value_change(change)
                    .on_key_down(press)
                    .on_blur(move |_| typed.set(None)),
            )
    }
}

pub struct RangeField {
    key: Key,
    label: &'static str,
    value: f64,
    max: f64,
    unit: &'static str,
    on_change: EventHandler<f64>,
}

component!(RangeField);
ndekoui_gpui::default_new!(RangeField);

#[allow(dead_code)]
impl RangeField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: 0.0,
            max: 0.0,
            unit: "",
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn unit(mut self, unit: &'static str) -> Self {
        self.unit = unit;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(f64) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for RangeField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            max,
            unit,
            on_change,
            ..
        } = self;

        let change = move |values: Vec<f64>| {
            if let Some(value) = values.first() {
                on_change.call(*value);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(label),
                    )
                    .child(
                        div()
                            .look(Look::new().tabular())
                            .child(format!("{}{unit}", value.round())),
                    ),
            )
            .child(
                Slider::new()
                    .look(Look::new().px_2())
                    .value(vec![value])
                    .max(max)
                    .thumb_labels(vec![label.to_string()])
                    .on_value_change(change),
            )
    }
}

pub struct PaintField {
    key: Key,
    store: Store,
    chosen: Option<usize>,
}

component!(PaintField);

#[allow(dead_code)]
impl PaintField {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            chosen: None,
        }
    }

    pub fn chosen(mut self, chosen: usize) -> Self {
        self.chosen = Some(chosen);
        self
    }
}

impl RenderOnce for PaintField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, chosen, .. } = self;

        div()
            .look(Look::new())
            .role(Role::RadioGroup)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mb_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Fill"),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_0p5().grid().w_fit().grid_cols(4).gap_1())
                    .children(PAINTS.iter().enumerate().map(|(index, paint)| {
                        let is_chosen = chosen == Some(index);
                        let is_entry = index == chosen.unwrap_or(0);
                        html::button()
                            .key(paint.name)
                            .look(cn([swatch_look(), swatch_ring_of(is_chosen)]))
                            .role(Role::RadioButton)
                            .data(format!("swatch={index}"), true)
                            .title(paint.name)
                            .aria_label(paint.name)
                            .aria_checked(is_chosen)
                            .tabindex(tab_index_of(is_entry))
                            .on_click(move |_| act(store, |studio| studio.set_paint(index)))
                            .on_key_down(move |event| walk_paints(store, index, &event))
                            .child(div().look(dot_look().bg((paint.color)())))
                    })),
            )
    }
}

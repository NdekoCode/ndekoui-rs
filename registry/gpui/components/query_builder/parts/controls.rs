use gpui::Role;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::fields::{FIELDS, Field, field_named};
use super::query::Query;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_2()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

fn joiner_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_11()
        .flex_shrink_0()
        .items_center()
        .text_xs()
        .line_height(rems(1.0))
}

pub struct WordSelect {
    key: Key,
    label: String,
    value: String,
    options: Vec<&'static str>,
    on_choose: EventHandler<String>,
}

component!(WordSelect);

#[allow(dead_code)]
impl WordSelect {
    #[track_caller]
    pub fn new(options: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            options,
            on_choose: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_choose(mut self, on_choose: impl Fn(String) + 'static) -> Self {
        self.on_choose = Callback::new(on_choose);
        self
    }
}

impl RenderOnce for WordSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            options,
            on_choose,
            ..
        } = self;

        let choose = move |next: Option<String>| {
            if let Some(next) = next {
                on_choose.call(next);
            }
        };
        Select::new()
            .value(Some(value.clone()))
            .on_value_change(choose)
            .child(
                SelectTrigger::new()
                    .look(Look::new().w_auto().max_w_full().min_w_0())
                    .size(ControlSize::Sm)
                    .aria_label(label.clone())
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new().children(
                    options
                        .clone()
                        .into_iter()
                        .map(|option| SelectItem::new().key(option).value(option).child(option)),
                ),
            )
    }
}

fn field_labels() -> Vec<&'static str> {
    FIELDS.into_iter().map(Field::label).collect()
}

pub struct RuleRow {
    key: Key,
    id: usize,
    query: Signal<Query>,
}

component!(RuleRow);

#[allow(dead_code)]
impl RuleRow {
    #[track_caller]
    pub fn new(query: Signal<Query>) -> Self {
        Self {
            key: Key::here(),
            id: 0,
            query,
        }
    }

    pub fn id(mut self, id: usize) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for RuleRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, query, .. } = self;

        let set_field = {
            let id = id.clone();
            let query = query.clone();
            move |next: String| {
                let field = field_named(&next);
                query.write().edit_rule(id, |rule| rule.set_field(field));
            }
        };
        let set_test = {
            let id = id.clone();
            let query = query.clone();
            move |next: String| {
                query.write().edit_rule(id, |rule| rule.set_test(&next));
            }
        };
        let set_value = {
            let id = id.clone();
            let query = query.clone();
            move |next: String| {
                query.write().edit_rule(id, |rule| rule.value = next);
            }
        };
        div()
            .look(row_look())
            .role(Role::Group)
            .aria_label(query.read().rule(id).text())
            .child(div().look(joiner_look()).child(query.read().joiner_of(id)))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_wrap()
                            .items_center()
                            .gap_1p5(),
                    )
                    .child(
                        WordSelect::new(field_labels())
                            .label("Field".to_string())
                            .value(query.read().rule(id).field.label().to_string())
                            .on_choose(set_field),
                    )
                    .child(
                        WordSelect::new(query.read().rule(id).field.tests().to_vec())
                            .label("Test".to_string())
                            .value(query.read().rule(id).test.to_string())
                            .on_choose(set_test),
                    )
                    .map(|parent| {
                        if query.read().rule(id).field.is_number() {
                            return parent.child(
                                Input::new()
                                    .look(Look::new().w_24().tabular())
                                    .size(ControlSize::Sm)
                                    .aria_label("Value")
                                    .aria_invalid(!query.read().rule(id).is_ready())
                                    .value(query.read().rule(id).value.clone())
                                    .on_value_change(set_value),
                            );
                        }
                        parent.child(
                            WordSelect::new(query.read().rule(id).field.options().to_vec())
                                .label("Value".to_string())
                                .value(query.read().rule(id).value.clone())
                                .on_choose(set_value),
                        )
                    })
                    .when(!query.read().rule(id).is_ready(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().destructive_ink)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .role(Role::Alert)
                                .child("Enter a whole number"),
                        )
                    }),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Remove this rule")
                    .on_click(move |_| query.write().remove(id))
                    .child(XIcon::new()),
            )
    }
}

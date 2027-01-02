use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::data::RoleOption;

fn role_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_start()
        .gap_3()
        .px_4()
        .py_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .first(|look| look.rounded_t(theme().radius_xl))
        .last(|look| look.rounded_b(theme().radius_xl))
        .has_data("checked", |look| look.bg(theme().primary.opacity(0.06)))
}

fn holders_line_of(holders: u32) -> String {
    if holders == 1 {
        return "1 person has this role today".to_string();
    }
    format!("{holders} people have this role today")
}

#[allow(dead_code)]
pub struct RoleChoice {
    key: Key,
    labelled_by: String,
    options: &'static [RoleOption],
    value: &'static str,
    on_value_change: EventHandler<&'static str>,
}

component!(RoleChoice);

#[allow(dead_code)]
impl RoleChoice {
    #[track_caller]
    pub fn new(options: &'static [RoleOption]) -> Self {
        Self {
            key: Key::here(),
            labelled_by: String::new(),
            options,
            value: "",
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn labelled_by(mut self, labelled_by: impl Into<String>) -> Self {
        self.labelled_by = labelled_by.into();
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for RoleChoice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            options,
            value,
            on_value_change,
            ..
        } = self;

        let change_value = {
            let options = options;
            move |next: String| {
                let found = options.iter().find(|candidate| candidate.value == next);
                if let Some(option) = found {
                    on_value_change.call(option.value);
                }
            }
        };
        RadioGroup::new()
            .look(
                Look::new()
                    .children_look(|look| {
                        look.not_last(|look| {
                            look.border_b(theme().hairline).border_color(theme().border)
                        })
                    })
                    .gap_0(),
            )
            .value(value.to_string())
            .on_value_change(change_value)
            .children(options.iter().map(|option| {
                html::label()
                    .key(option.value)
                    .look(role_look())
                    .child(
                        RadioGroupItem::new()
                            .look(Look::new().mt_0p5())
                            .value(option.value),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(option.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(option.line),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(holders_line_of(option.holders)),
                            ),
                    )
            }))
    }
}

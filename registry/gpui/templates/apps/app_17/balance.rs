use gpui::Role;
use ndekoui_gpui::icons::BankIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;
use crate::components::ui::sparkline::{Sparkline, SparklineTone};

use super::data::TAKINGS;
use super::model::Console;
use super::money::money_of;

struct Side {
    key: Key,
    label: &'static str,
    value: String,
    hint: &'static str,
}

component!(Side);

impl Side {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
            hint: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }
}

impl RenderOnce for Side {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, value, hint, ..
        } = self;

        div()
            .look(Look::new().min_w_0())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_0p5()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(value),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .text_xs()
                            .line_height(rems(1.0))
                            .at_container(px(896.0), |look| look.block()),
                    )
                    .child(hint),
            )
    }
}

pub struct Balance {
    key: Key,
    desk: Signal<Console>,
}

component!(Balance);

#[allow(dead_code)]
impl Balance {
    #[track_caller]
    pub fn new(desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for Balance {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let available = desk.read().available;
        let on_the_way = desk.read().on_the_way();
        let held = desk.read().held();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .grid()
                    .flex_shrink_0()
                    .grid_columns(&[Track::Fr(1.0), Track::Auto])
                    .items_center()
                    .gap_x_8()
                    .gap_y_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .at_container(px(768.0), |look| {
                        look.grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto])
                    }),
            )
            .role(Role::Region)
            .aria_label("Balance")
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Available, illustrative"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_0p5()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(money_of(available)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .order(9999)
                            .col_span(2)
                            .grid()
                            .grid_cols(2)
                            .gap_6()
                            .at_container(px(768.0), |look| {
                                look.order(0)
                                    .col_span(1)
                                    .grid_columns(&[Track::Auto, Track::Auto, Track::Fr(1.0)])
                                    .items_center()
                            }),
                    )
                    .child(
                        Side::new()
                            .label("On the way")
                            .value(money_of(on_the_way))
                            .hint("To your bank"),
                    )
                    .child(
                        Side::new()
                            .label("Held")
                            .value(money_of(held))
                            .hint("Until disputes close"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .min_w_0()
                                    .max_w_64()
                                    .at_container(px(896.0), |look| look.block()),
                            )
                            .child(
                                Sparkline::new()
                                    .values(TAKINGS.to_vec())
                                    .label("Takings of the last 14 days")
                                    .tone(SparklineTone::Brand)
                                    .is_area(true)
                                    .height(40.0),
                            ),
                    ),
            )
            .child(
                Button::new()
                    .disabled(available == 0)
                    .on_click(move |_| desk.write().is_paying_out = true)
                    .child(BankIcon::new())
                    .child("Pay out"),
            )
    }
}

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::{CUSTOMER_FIELDS, Customer, customer_value_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

pub struct CustomerCard {
    key: Key,
    customer: &'static Customer,
    looked_up_fields: usize,
}

component!(CustomerCard);

#[allow(dead_code)]
impl CustomerCard {
    #[track_caller]
    pub fn new(customer: &'static Customer) -> Self {
        Self {
            key: Key::here(),
            customer,
            looked_up_fields: 0,
        }
    }

    pub fn looked_up_fields(mut self, looked_up_fields: usize) -> Self {
        self.looked_up_fields = looked_up_fields;
        self
    }
}

impl RenderOnce for CustomerCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            customer,
            looked_up_fields,
            ..
        } = self;

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Customer")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(Avatar::new().seed(customer.name))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(customer.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(customer.email),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .children(CUSTOMER_FIELDS.iter().enumerate().map(|(index, field)| {
                        div()
                            .id(field.label)
                            .look(Look::new().flex().h_5().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_24()
                                            .flex_shrink_0(),
                                    )
                                    .child(field.label),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .when(index < looked_up_fields, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .transition(
                                                            Moves::OPACITY,
                                                            300,
                                                            Curve::Default,
                                                        )
                                                        .starting(|look| look.opacity(0.0)),
                                                )
                                                .child(customer_value_of(customer, field.key)),
                                        )
                                    })
                                    .when(index >= looked_up_fields, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().foreground.opacity(0.1))
                                                        .block()
                                                        .h_2()
                                                        .w_20()
                                                        .rounded_full(),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().sr_only())
                                                        .child("Not looked up yet"),
                                                ),
                                        )
                                    }),
                            )
                    })),
            )
    }
}

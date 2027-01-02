use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::model::{CustomerRow, Shop};
use super::parts::{EmptyList, SearchField};

fn row_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto, Track::Auto])
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container(px(768.0), |look| {
            look.grid_columns(&[
                Track::Auto,
                Track::Fr(1.4),
                Track::Fr(1.0),
                Track::Fr(1.0),
                Track::Rem(5.0),
                Track::Rem(6.0),
                Track::Auto,
            ])
        })
}

struct CustomerButton {
    key: Key,
    row: CustomerRow,
    on_open: EventHandler<&'static str>,
}

component!(CustomerButton);

impl CustomerButton {
    #[track_caller]
    pub fn new(row: CustomerRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for CustomerButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, on_open, .. } = self;

        let customer = row.customer;
        html::button()
            .look(row_look())
            .on_click({
                let customer = customer.clone();
                move |_| on_open.call(customer.name)
            })
            .child(Avatar::new().look(Look::new().size_8()).seed(customer.name))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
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
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .truncate()
                            .at_container(px(768.0), |look| look.block()),
                    )
                    .child(customer.town),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .truncate()
                            .tabular()
                            .at_container(px(768.0), |look| look.block()),
                    )
                    .child(row.last),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .tabular()
                            .at_container(px(768.0), |look| look.block()),
                    )
                    .child(row.orders.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_right()
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(row.spent.clone()),
            )
            .child(
                ChevronRightIcon::new()
                    .look(Look::new().text_color(theme().muted_foreground).size_4()),
            )
    }
}

pub struct CustomersPage {
    key: Key,
    shop: Signal<Shop>,
}

component!(CustomersPage);

#[allow(dead_code)]
impl CustomersPage {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for CustomersPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let shop = shop;
        let rows = shop.read().customer_rows();
        let is_empty = rows.is_empty();
        let query = shop.read().customer_query.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .overflow_y_scroll()
                    .p_4()
                    .at_container(px(672.0), |look| look.p_5()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .at_container(px(672.0), |look| {
                                look.flex_row().items_center().justify_between()
                            }),
                    )
                    .child(
                        SearchField::new()
                            .label("Search name or town")
                            .value(query)
                            .on_change({
                                let shop = shop.clone();
                                move |text: String| shop.write().customer_query = text
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Pick a customer to see their orders"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .rounded(theme().radius_xl)
                            .p_1()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .map(|parent| {
                        if is_empty {
                            return parent.child(
                                EmptyList::new()
                                    .title("Nobody by that name")
                                    .line("Check the spelling, or search for a town.")
                                    .action("Show all customers")
                                    .on_action(move |()| shop.write().customer_query.clear()),
                            );
                        }
                        parent.child(div().look(Look::new().flex().flex_col().gap_px()).children(
                            rows.into_iter().map(|row| {
                                CustomerButton::new(row.clone())
                                    .key(row.customer.id)
                                    .on_open({
                                        let shop = shop.clone();
                                        move |name: &'static str| shop.write().show_orders_of(name)
                                    })
                            }),
                        ))
                    }),
            )
    }
}

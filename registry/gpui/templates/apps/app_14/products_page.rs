use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

use super::model::{ProductRow, Shop, StockLevel};
use super::parts::{EmptyList, LevelBadge, ProductTile, SearchField};

const LOW_ONLY_ID: &str = "app-14-low-only";

fn meter_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn meter_look_of(level: StockLevel) -> Look {
    match level {
        StockLevel::Good => Look::new().bg(theme().success),
        StockLevel::Low => Look::new().bg(theme().warning),
        StockLevel::Out => Look::new().bg(theme().destructive),
    }
}

fn meter_style_of(fill: f64) -> Look {
    let share = fill / 100.0;
    Look::new().scale_x(share as f32)
}

struct ProductItem {
    key: Key,
    row: ProductRow,
    shop: Signal<Shop>,
}

component!(ProductItem);

impl ProductItem {
    #[track_caller]
    pub fn new(row: ProductRow, shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            row,
            shop,
        }
    }
}

impl RenderOnce for ProductItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, shop, .. } = self;

        let shop = shop;
        let product = row.product;
        let is_full = row.count >= product.target;
        let less_label = format!("Remove one {}", product.name);
        let more_label = format!("Add one {}", product.name);
        let restock_label = format!("Restock to {}", product.target);
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .grid()
                    .grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto])
                    .items_center()
                    .gap_x_3()
                    .gap_y_3()
                    .px_3()
                    .py_3()
                    .last(|look| look.border_b_0())
                    .at_container(px(768.0), |look| {
                        look.grid_columns(&[
                            Track::Auto,
                            Track::Fr(1.4),
                            Track::Rem(5.0),
                            Track::AtLeast(8.0, 1.0),
                            Track::Auto,
                            Track::Rem(8.0),
                        ])
                    }),
            )
            .child(ProductTile::new(product.kind))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(product.name),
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
                            .child(format!("{}, {}", product.sku, product.shelf)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().text_right().text_size(px(13.0)).tabular())
                    .child(row.price.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .col_span(3)
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .at_container(px(768.0), |look| look.col_span(1)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(LevelBadge::new(row.level))
                            .when_some(row.waiting, |parent, waiting| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(waiting),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .h_1()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(cn([
                                cn([meter_look(), meter_look_of(row.level)]),
                                meter_style_of(row.fill),
                            ]))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .col_span(2)
                            .flex()
                            .items_center()
                            .gap_1()
                            .at_container(px(768.0), |look| look.col_span(1)),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(less_label)
                            .disabled(row.count == 0)
                            .on_click({
                                let product = product.clone();
                                let shop = shop.clone();
                                move |_| shop.write().adjust(product.id, -1)
                            })
                            .child(MinusIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .w_8()
                                    .text_center()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(row.count.to_string()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(more_label)
                            .on_click({
                                let product = product.clone();
                                let shop = shop.clone();
                                move |_| shop.write().adjust(product.id, 1)
                            })
                            .child(PlusIcon::new()),
                    ),
            )
            .child(
                div().look(Look::new().flex().justify_end()).child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .disabled(is_full)
                        .on_click(move |_| shop.write().restock(product.id))
                        .child(restock_label),
                ),
            )
    }
}

pub struct ProductsPage {
    key: Key,
    shop: Signal<Shop>,
}

component!(ProductsPage);

#[allow(dead_code)]
impl ProductsPage {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for ProductsPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let shop = shop;
        let rows = shop.read().product_rows();
        let is_empty = rows.is_empty();
        let query = shop.read().product_query.clone();
        let shows_low_only = shop.read().shows_low_only;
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
                            .gap_3()
                            .at_container(
                                px(672.0),
                                |look| look.flex_row().items_center().justify_between(),
                            ),
                    )
                    .child(
                        SearchField::new()
                            .label("Search products")
                            .value(query)
                            .on_change({
                                let shop = shop.clone();
                                move |text: String| shop.write().product_query = text
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Switch::new()
                                    .id(LOW_ONLY_ID)
                                    .checked(shows_low_only)
                                    .on_checked_change({
                                        let shop = shop.clone();
                                        move |is_on: bool| shop.write().shows_low_only = is_on
                                    }),
                            )
                            .child(
                                Label::new()
                                    .r#for(LOW_ONLY_ID)
                                    .child("Low or out of stock only"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .rounded(theme().radius_xl)
                            .shadow_css(
                                &[
                                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                        .blur_radius(px(2.0)),
                                ],
                            ),
                    )
                    .map(|parent| {
                        if is_empty {
                            return parent
                                .child(
                                    EmptyList::new()
                                        .title("No product here")
                                        .line(
                                            "Nothing matches these filters, which can be good news for the stock.",
                                        )
                                        .action("Show all products")
                                        .on_action(move |()| shop.write().clear_product_filters()),
                                );
                        }
                        parent
                            .child(
                                div()
                                    .look(Look::new())
                                    .role(Role::List)
                                    .children(
                                        rows
                                            .into_iter()
                                            .map(|row| {
                                                ProductItem::new(row.clone(), shop).key(row.product.id)
                                            }),
                                    ),
                            )
                    }),
            )
    }
}

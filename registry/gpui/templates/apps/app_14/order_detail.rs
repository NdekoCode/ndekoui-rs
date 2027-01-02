use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, MapPinIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::customer_of;
use super::format::money_of;
use super::fulfilment::{FulfilmentCard, StepTrack};
use super::model::{LineRow, Shop, Stage};
use super::parts::{ProductTile, StageBadge};

struct LineItem {
    key: Key,
    row: LineRow,
    can_pick: bool,
    on_toggle: EventHandler<usize>,
}

component!(LineItem);

impl LineItem {
    #[track_caller]
    pub fn new(row: LineRow) -> Self {
        Self {
            key: Key::here(),
            row,
            can_pick: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn can_pick(mut self, can_pick: bool) -> Self {
        self.can_pick = can_pick;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(usize) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for LineItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            can_pick,
            on_toggle,
            ..
        } = self;

        let index = row.index;
        let label = format!("Picked {}", row.product.name);
        div()
            .look(Look::new().flex().items_center().gap_3().py_2())
            .when(can_pick, |parent| {
                parent.child(
                    Checkbox::new()
                        .checked(row.is_picked)
                        .on_checked_change(move |_: bool| on_toggle.call(index))
                        .aria_label(label),
                )
            })
            .child(ProductTile::new(row.product.kind))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(row.product.name),
                    )
                    .map(|parent| {
                        if let Some(shortage) = row.shortage {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().destructive_ink)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(shortage),
                            );
                        }
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(format!("{}, {} ordered", row.product.sku, row.quantity)),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)).tabular())
                    .child(row.total.clone()),
            )
    }
}

struct AmountRow {
    key: Key,
    label: &'static str,
    value: String,
}

component!(AmountRow);

impl AmountRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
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
}

impl RenderOnce for AmountRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(Look::new().flex().justify_between().gap_3())
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(div().look(Look::new().tabular()).child(value))
    }
}

pub struct OrderDetail {
    key: Key,
    shop: Signal<Shop>,
}

roots!(OrderDetail);

#[allow(dead_code)]
impl OrderDetail {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderRoots for OrderDetail {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { shop, .. } = self;

        let shop = shop;
        let current = shop.read().current().cloned();
        let Some(order) = current else {
            return Roots::new().child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .p_8()
                            .text_center()
                            .text_size(px(13.0)),
                    )
                    .child("Pick an order to see what it needs"),
            );
        };
        let customer = customer_of(order.customer);
        let rows = shop.read().line_rows();
        let can_pick = order.stage == Stage::New;
        let subtotal = money_of(order.subtotal());
        let shipping = money_of(order.shipping);
        let total = money_of(order.total());
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .py_3(),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(1024.0), |look| look.hidden()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Back to the orders")
                            .on_click({
                                let shop = shop.clone();
                                move |_| shop.write().close_detail()
                            })
                            .child(ArrowLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(format!("Order #{}", order.number)),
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
                                    .child(format!("Placed {}", order.placed)),
                            ),
                    )
                    .child(StageBadge::new(order.stage)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_5()
                            .overflow_y_scroll()
                            .px_4()
                            .pb_5(),
                    )
                    .child(StepTrack::new(order.stage))
                    .child(FulfilmentCard::new(shop).key(order.number.to_string()))
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::Region)
                            .aria_label("Items")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Items"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .children(rows.into_iter().map(|row| {
                                        LineItem::new(row.clone())
                                            .key(row.index)
                                            .can_pick(can_pick)
                                            .on_toggle({
                                                let shop = shop.clone();
                                                move |index: usize| {
                                                    shop.write().toggle_picked(index)
                                                }
                                            })
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .mt_2()
                                            .flex()
                                            .flex_col()
                                            .gap_1p5()
                                            .rounded(theme().radius_lg)
                                            .px_3()
                                            .py_2p5()
                                            .text_size(px(13.0)),
                                    )
                                    .child(AmountRow::new().label("Items").value(subtotal))
                                    .child(AmountRow::new().label("Shipping").value(shipping))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .justify_between()
                                                    .gap_3()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(div().child("Total"))
                                            .child(div().look(Look::new().tabular()).child(total)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::Region)
                            .aria_label("Customer")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Customer"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2p5())
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_8())
                                            .seed(customer.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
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
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click({
                                                let customer = customer.clone();
                                                move |_| shop.write().show_orders_of(customer.name)
                                            })
                                            .child("All orders"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_start()
                                            .gap_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        MapPinIcon::new()
                                            .look(Look::new().mt_0p5().size_4().flex_shrink_0()),
                                    )
                                    .child(format!("{}, {}", customer.address, customer.town)),
                            ),
                    ),
            )
    }
}

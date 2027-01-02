pub mod customers_page;
pub mod data;
pub mod dom;
pub mod format;
pub mod fulfilment;
pub mod glyphs;
pub mod model;
pub mod navigation;
pub mod order_detail;
pub mod orders_page;
pub mod parts;
pub mod products_page;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::customers_page::CustomersPage;
use self::dom::keep_focus;
use self::model::{Page, Shop, Stage};
use self::navigation::{BottomNavigation, SideNavigation};
use self::orders_page::{OPEN_ROW, OrdersPage};
use self::products_page::ProductsPage;

#[derive(Clone, Copy)]
struct Place {
    order: Option<(u32, Stage)>,
    is_detail_shown: bool,
}

fn place_of(shop: &Shop) -> Place {
    let current = shop.current();
    Place {
        order: current.map(|order| (order.number, order.stage)),
        is_detail_shown: shop.is_detail_shown,
    }
}

fn has_moved_on(before: Place, now: Place) -> bool {
    let Some((number, stage)) = before.order else {
        return false;
    };
    let Some((number_now, stage_now)) = now.order else {
        return false;
    };
    let is_same_order = number == number_now;
    is_same_order && stage != stage_now
}

fn landings_of(before: Place, now: Place) -> Vec<String> {
    let mut landings = Vec::new();
    if has_moved_on(before, now) {
        landings.push("[data-fulfilment]".to_string());
    }
    if now.is_detail_shown {
        landings.push("[aria-label='Back to the orders']".to_string());
    }
    if before.is_detail_shown {
        landings.push(OPEN_ROW.to_string());
    }
    landings
}

pub struct App14 {
    key: Key,
}

component!(App14);
ndekoui_gpui::default_new!(App14);

#[allow(dead_code)]
impl App14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shop = use_signal(window, cx, Shop::new);
        let page = shop.read().page;
        let message = shop.read().spoken.clone();
        let last = use_signal(window, cx, || place_of(&shop.peek()));
        let keep = {
            let shop = shop.clone();
            move || {
                let now = place_of(&shop.peek());
                let before = std::mem::replace(&mut *last.write(), now);
                keep_focus(landings_of(before, now));
            }
        };
        let close_on_escape = {
            let keep = keep.clone();
            let shop = shop.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                if is_escape {
                    shop.write().close_detail();
                    keep();
                }
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_click(move |_| keep())
            .on_key_down(close_on_escape)
            .child(
                div()
                    .look(Look::new().flex().h_full())
                    .child(SideNavigation::new(shop))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .at_container(px(768.0), |look| look.py_2().pr_2()),
                            )
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .bg(theme().background)
                                            .flex()
                                            .min_h_0()
                                            .flex_1()
                                            .flex_col()
                                            .overflow_hidden()
                                            .at_container(px(768.0), |look| {
                                                look.ring(theme().hairline, theme().border)
                                                    .rounded(theme().radius_xl)
                                            }),
                                    )
                                    .role(Role::Main)
                                    .tabindex(-1)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hairline_b()
                                                    .border_color(theme().border)
                                                    .flex()
                                                    .h_12()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .gap_2()
                                                    .px_4()
                                                    .at_container(px(672.0), |look| look.px_5()),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(page.label()),
                                            )
                                            .child(
                                                Badge::new()
                                                    .variant(BadgeVariant::Secondary)
                                                    .child("Illustrative data"),
                                            ),
                                    )
                                    .child(match page {
                                        Page::Orders => OrdersPage::new(shop).into_any_element(),
                                        Page::Products => {
                                            ProductsPage::new(shop).into_any_element()
                                        }
                                        Page::Customers => {
                                            CustomersPage::new(shop).into_any_element()
                                        }
                                    }),
                            )
                            .child(BottomNavigation::new(shop)),
                    )
                    .child(LiveRegion::new().message(message)),
            )
    }
}

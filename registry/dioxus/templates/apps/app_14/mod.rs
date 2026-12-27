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

use dioxus::prelude::*;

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

#[component]
pub fn App14() -> Element {
    let mut shop = use_signal(Shop::new);
    let page = shop.read().page;
    let message = shop.read().spoken.clone();
    let mut last = use_signal(|| place_of(&shop.peek()));
    let mut keep = move || {
        let now = place_of(&shop.peek());
        let before = last.replace(now);
        keep_focus(landings_of(before, now));
    };
    let close_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        if is_escape {
            shop.write().close_detail();
            keep();
        }
    };
    rsx! {
        div {
            tabindex: "-1",
            onclick: move |_| keep(),
            onkeydown: close_on_escape,
            class: "outline-none bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden",
            div { class: "flex h-full",
                SideNavigation { shop }
                div { class: "flex min-w-0 flex-1 flex-col @3xl:py-2 @3xl:pe-2",
                    main { tabindex: "-1", class: "outline-none bg-background @3xl:hairline-ring @3xl:ring-border flex min-h-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl",
                        header { class: "hairline-b border-border flex h-12 shrink-0 items-center gap-2 px-4 @2xl:px-5",
                            h1 { class: "text-sm font-medium", "{page.label()}" }
                            Badge { variant: BadgeVariant::Secondary, "Illustrative data" }
                        }
                        match page {
                            Page::Orders => rsx! {
                                OrdersPage { shop }
                            },
                            Page::Products => rsx! {
                                ProductsPage { shop }
                            },
                            Page::Customers => rsx! {
                                CustomersPage { shop }
                            },
                        }
                    }
                    BottomNavigation { shop }
                }
                LiveRegion { message }
            }
        }
    }
}

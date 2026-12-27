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

use leptos::ev;
use leptos::prelude::*;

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
pub fn App14() -> impl IntoView {
    let shop = RwSignal::new(Shop::new());
    let page = Memo::new(move |_| shop.with(|shop| shop.page));
    let message = Signal::derive(move || shop.with(|shop| shop.spoken.clone()));
    let last = StoredValue::new(shop.with_untracked(place_of));
    let keep = move || {
        let now = shop.with_untracked(place_of);
        let before = last.get_value();
        last.set_value(now);
        keep_focus(landings_of(before, now));
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        if is_escape {
            shop.update(Shop::close_detail);
            keep();
        }
    };
    let content = move || match page.get() {
        Page::Orders => view! { <OrdersPage shop=shop /> }.into_any(),
        Page::Products => view! { <ProductsPage shop=shop /> }.into_any(),
        Page::Customers => view! { <CustomersPage shop=shop /> }.into_any(),
    };
    view! {
        <div
            tabindex="-1"
            on:click=move |_| keep()
            on:keydown=close_on_escape
            class="outline-none bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden"
        >
            <div class="flex h-full">
                <SideNavigation shop=shop />
                <div class="flex min-w-0 flex-1 flex-col @3xl:py-2 @3xl:pe-2">
                    <main tabindex="-1" class="outline-none bg-background @3xl:hairline-ring @3xl:ring-border flex min-h-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl">
                        <header class="hairline-b border-border flex h-12 shrink-0 items-center gap-2 px-4 @2xl:px-5">
                            <h1 class="text-sm font-medium">{move || page.get().label()}</h1>
                            <Badge variant=BadgeVariant::Secondary>"Illustrative data"</Badge>
                        </header>
                        {content}
                    </main>
                    <BottomNavigation shop=shop />
                </div>
                <LiveRegion message=message />
            </div>
        </div>
    }
}

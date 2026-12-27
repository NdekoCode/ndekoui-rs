use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

use super::model::{ProductRow, Shop, StockLevel};
use super::parts::{EmptyList, LevelBadge, ProductTile, SearchField};

const LOW_ONLY_ID: &str = "app-14-low-only";

const METER: &str = "block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none rtl:origin-right";

fn meter_look_of(level: StockLevel) -> &'static str {
    match level {
        StockLevel::Good => "bg-success",
        StockLevel::Low => "bg-warning",
        StockLevel::Out => "bg-destructive",
    }
}

fn meter_style_of(fill: f64) -> String {
    let share = fill / 100.0;
    format!("transform:scaleX({share:.3})")
}

#[component]
fn ProductItem(row: ProductRow, shop: RwSignal<Shop>) -> impl IntoView {
    let product = row.product;
    let is_full = row.count >= product.target;
    let is_out = row.count == 0;
    let less_label = format!("Remove one {}", product.name);
    let more_label = format!("Add one {}", product.name);
    let restock_label = format!("Restock to {}", product.target);
    let waiting = row.waiting.map(|waiting| {
        view! { <span class="text-muted-foreground truncate text-xs">{waiting}</span> }
    });
    view! {
        <li class="hairline-b border-border grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-3 px-3 py-3 last:border-b-0 @3xl:grid-cols-[auto_minmax(0,1.4fr)_5rem_minmax(8rem,1fr)_auto_8rem]">
            <ProductTile kind=product.kind />
            <div class="flex min-w-0 flex-col">
                <span class="truncate text-[13px] font-medium">{product.name}</span>
                <span class="text-muted-foreground truncate text-xs">
                    {product.sku} ", " {product.shelf}
                </span>
            </div>
            <span class="text-end text-[13px] tabular-nums">{row.price}</span>
            <div class="col-span-3 flex flex-col gap-1.5 @3xl:col-span-1">
                <div class="flex items-center justify-between gap-2">
                    <LevelBadge level=row.level />
                    {waiting}
                </div>
                <div aria-hidden="true" class="bg-foreground/10 h-1 overflow-hidden rounded-full">
                    <span
                        class=cn(&[METER, meter_look_of(row.level)])
                        style=meter_style_of(row.fill)
                    ></span>
                </div>
            </div>
            <div class="col-span-2 flex items-center gap-1 @3xl:col-span-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=less_label
                    disabled=is_out
                    on_click=move |_| shop.update(|shop| shop.adjust(product.id, -1))
                >
                    <MinusIcon />
                </Button>
                <span class="w-8 text-center text-[13px] font-medium tabular-nums">
                    {row.count}
                </span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=more_label
                    on_click=move |_| shop.update(|shop| shop.adjust(product.id, 1))
                >
                    <PlusIcon />
                </Button>
            </div>
            <div class="flex justify-end">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=is_full
                    on_click=move |_| shop.update(|shop| shop.restock(product.id))
                >
                    {restock_label}
                </Button>
            </div>
        </li>
    }
}

#[component]
pub fn ProductsPage(shop: RwSignal<Shop>) -> impl IntoView {
    let rows = Memo::new(move |_| shop.with(Shop::product_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let query = Signal::derive(move || shop.with(|shop| shop.product_query.clone()));
    let shows_low_only = Signal::derive(move || shop.with(|shop| shop.shows_low_only));
    let change_query = Callback::new(move |text: String| {
        shop.update(|shop| shop.product_query = text);
    });
    let clear = Callback::new(move |()| shop.update(Shop::clear_product_filters));
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <ProductItem row=row shop=shop /> })
            .collect_view()
    };
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyList
                    title="No product here"
                    line="Nothing matches these filters, which can be good news for the stock."
                    action="Show all products"
                    on_action=clear
                />
            }
            .into_any();
        }
        view! { <ul>{items}</ul> }.into_any()
    };
    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4 @2xl:p-5">
            <div class="flex flex-col gap-3 @2xl:flex-row @2xl:items-center @2xl:justify-between">
                <SearchField label="Search products" value=query on_change=change_query />
                <div class="flex items-center gap-2">
                    <Switch
                        id=LOW_ONLY_ID
                        checked=shows_low_only
                        on_checked_change=move |is_on: bool| {
                            shop.update(|shop| shop.shows_low_only = is_on);
                        }
                    />
                    <Label attr:r#for=LOW_ONLY_ID>"Low or out of stock only"</Label>
                </div>
            </div>
            <div class="bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                {list}
            </div>
        </div>
    }
}

use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronRightIcon;

use crate::components::ui::avatar::Avatar;

use super::model::{CustomerRow, Shop};
use super::parts::{EmptyList, SearchField};

const ROW: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[auto_minmax(0,1fr)_auto_auto] items-center gap-3 rounded-lg px-3 py-2.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] @3xl:grid-cols-[auto_minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_5rem_6rem_auto]";

#[component]
fn CustomerButton(row: CustomerRow, on_open: Callback<&'static str>) -> impl IntoView {
    let customer = row.customer;
    view! {
        <button type="button" on:click=move |_| on_open.run(customer.name) class=ROW>
            <Avatar seed=customer.name class="size-8" />
            <span class="flex min-w-0 flex-col">
                <span class="truncate font-medium">{customer.name}</span>
                <span class="text-muted-foreground truncate text-xs">{customer.email}</span>
            </span>
            <span class="text-muted-foreground hidden truncate @3xl:block">{customer.town}</span>
            <span class="text-muted-foreground hidden truncate tabular-nums @3xl:block">
                {row.last}
            </span>
            <span class="text-muted-foreground hidden tabular-nums @3xl:block">{row.orders}</span>
            <span class="text-end font-medium tabular-nums">{row.spent}</span>
            <ChevronRightIcon class="text-muted-foreground size-4" />
        </button>
    }
}

#[component]
pub fn CustomersPage(shop: RwSignal<Shop>) -> impl IntoView {
    let rows = Memo::new(move |_| shop.with(Shop::customer_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let query = Signal::derive(move || shop.with(|shop| shop.customer_query.clone()));
    let change_query = Callback::new(move |text: String| {
        shop.update(|shop| shop.customer_query = text);
    });
    let clear = Callback::new(move |()| shop.update(|shop| shop.customer_query.clear()));
    let open = Callback::new(move |name: &'static str| {
        shop.update(|shop| shop.show_orders_of(name));
    });
    let buttons = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <CustomerButton row=row on_open=open /> })
            .collect_view()
    };
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyList
                    title="Nobody by that name"
                    line="Check the spelling, or search for a town."
                    action="Show all customers"
                    on_action=clear
                />
            }
            .into_any();
        }
        view! { <div class="flex flex-col gap-px">{buttons}</div> }.into_any()
    };
    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4 @2xl:p-5">
            <div class="flex flex-col gap-2 @2xl:flex-row @2xl:items-center @2xl:justify-between">
                <SearchField label="Search name or town" value=query on_change=change_query />
                <p class="text-muted-foreground text-xs">"Pick a customer to see their orders"</p>
            </div>
            <div class="bg-card hairline-ring ring-border rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                {list}
            </div>
        </div>
    }
}

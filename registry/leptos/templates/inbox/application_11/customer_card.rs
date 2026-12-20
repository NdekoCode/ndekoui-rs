use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::{CUSTOMER_FIELDS, Customer, CustomerField, customer_value_of};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn field_row(
    customer: &'static Customer,
    field: &'static CustomerField,
    index: usize,
    looked_up_fields: Signal<usize>,
) -> impl IntoView {
    let is_filled = move || index < looked_up_fields.get();
    let value = customer_value_of(customer, field.key);

    view! {
        <div class="flex h-5 items-center gap-2">
            <dt class="text-muted-foreground w-24 shrink-0">{field.label}</dt>
            <dd class="min-w-0 flex-1 truncate">
                <Show
                    when=is_filled
                    fallback=|| {
                        view! {
                            <span class="bg-foreground/10 block h-2 w-20 rounded-full">
                                <span class="sr-only">"Not looked up yet"</span>
                            </span>
                        }
                    }
                >
                    <span class="transition-opacity duration-300 starting:opacity-0">{value}</span>
                </Show>
            </dd>
        </div>
    }
}

/// A field the copilot has not looked up yet shows a bar where its value
/// will be.
#[component]
pub fn CustomerCard(
    customer: &'static Customer,
    #[prop(into)] looked_up_fields: Signal<usize>,
) -> impl IntoView {
    let rows = move || {
        let fields = CUSTOMER_FIELDS.iter().enumerate();
        let rows = fields.map(|(index, field)| field_row(customer, field, index, looked_up_fields));
        rows.collect_view()
    };

    view! {
        <section aria-label="Customer" class=CARD>
            <div class="flex items-center gap-2.5">
                <Avatar seed=customer.name />
                <div class="flex min-w-0 flex-col leading-tight">
                    <h3 class="truncate text-[13px] font-medium">{customer.name}</h3>
                    <span class="text-muted-foreground truncate text-xs">{customer.email}</span>
                </div>
            </div>
            <dl class="flex flex-col gap-1.5 text-xs">{rows}</dl>
        </section>
    }
}

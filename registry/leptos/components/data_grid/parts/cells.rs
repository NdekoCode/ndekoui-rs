#![allow(dead_code, reason = "an item uses only some of the helpers")]

use leptos::prelude::*;

use super::orders::{Column, Order, Status, text_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

pub const GRID_CARD: &str = "bg-card hairline-ring ring-border w-full overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const HEAD: &str = "text-muted-foreground bg-card hairline-b border-border h-9 px-3 text-xs font-medium whitespace-nowrap";

pub const CELL: &str = "hairline-b border-border h-10 truncate px-3 text-[13px]";

pub const ROW: &str = "hover:bg-foreground/[0.025] data-[state=selected]:bg-primary/[0.06] transition-colors duration-150";

pub const HINT: &str = "text-muted-foreground text-xs";

pub const TOOLBAR: &str = "flex min-h-12 flex-wrap items-center gap-2 px-3 py-2";

pub fn status_variant_of(status: Status) -> BadgeVariant {
    match status {
        Status::Draft => BadgeVariant::Secondary,
        Status::Packed => BadgeVariant::Info,
        Status::Shipped => BadgeVariant::Success,
        Status::Late => BadgeVariant::Warning,
    }
}

pub fn owner_view(owner: &'static str) -> impl IntoView {
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Avatar seed=owner class="size-5" />
            <span class="truncate">{owner}</span>
        </span>
    }
}

pub fn cell_view(order: Order, column: Column) -> AnyView {
    match column {
        Column::Status => {
            let variant = status_variant_of(order.status);
            view! { <Badge variant=variant>{order.status.label()}</Badge> }.into_any()
        }
        Column::Owner => owner_view(order.owner).into_any(),
        Column::Customer => view! { <span class="font-medium">{order.customer}</span> }.into_any(),
        _ => text_of(&order, column).into_any(),
    }
}

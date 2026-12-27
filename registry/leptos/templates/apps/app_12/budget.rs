use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::format::money_of;
use super::model::{BudgetRow, Ledger};
use super::parts::{CARD, CategoryTile, Meter, PageTitle};
use super::top_bar::MonthSwitcher;

fn plan_title_of(unplanned: i64) -> String {
    let amount = money_of(unplanned.abs());
    if unplanned < 0 {
        return format!("{amount} planned beyond income");
    }
    format!("{amount} of income without a plan")
}

fn left_look_of(is_over: bool) -> &'static str {
    if is_over {
        return "text-destructive-ink text-xs tabular-nums";
    }
    "text-muted-foreground text-xs tabular-nums"
}

#[component]
fn BudgetItem(row: BudgetRow, on_step: Callback<(usize, i64)>) -> impl IntoView {
    let index = row.index;
    let label = row.category.label();
    let group_label = format!("Limit for {label}");
    view! {
        <li class="grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 py-3 text-[13px]">
            <CategoryTile category=row.category />
            <div class="flex min-w-0 flex-col">
                <span class="truncate font-medium">{label}</span>
                <span class=left_look_of(row.is_over)>{row.spent} " spent, " {row.left}</span>
            </div>
            <div role="group" aria-label=group_label class="flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Lower the limit by 25 dollars"
                    on_click=move |_| on_step.run((index, -1))
                >
                    <MinusIcon />
                </Button>
                <span class="w-20 text-center font-medium tabular-nums">{row.limit}</span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Raise the limit by 25 dollars"
                    on_click=move |_| on_step.run((index, 1))
                >
                    <PlusIcon />
                </Button>
            </div>
            <div class="col-span-3">
                <Meter share=row.share is_over=row.is_over />
            </div>
        </li>
    }
}

#[component]
pub fn BudgetPage(ledger: RwSignal<Ledger>) -> impl IntoView {
    let rows = Memo::new(move |_| ledger.with(Ledger::budget_rows));
    let title = Signal::derive(move || plan_title_of(ledger.with(Ledger::unplanned)));
    let line = Signal::derive(move || {
        let planned = money_of(ledger.with(Ledger::planned));
        format!("{planned} planned across seven categories")
    });
    let step = Callback::new(move |(index, step): (usize, i64)| {
        ledger.update(|ledger| ledger.change_limit(index, step));
    });
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <BudgetItem row=row on_step=step /> })
            .collect_view()
    };
    view! {
        <div class="flex flex-wrap items-end justify-between gap-3">
            <PageTitle title=title line=line />
            <MonthSwitcher ledger=ledger />
        </div>
        <section aria-label="Limits" class=cn(&[CARD, "px-4 py-1"])>
            <ul>{items}</ul>
        </section>
    }
}

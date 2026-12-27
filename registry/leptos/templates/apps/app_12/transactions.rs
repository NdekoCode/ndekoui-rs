use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::Trash2Icon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{CATEGORIES, DayGroup, Ledger, TransactionRow};
use super::parts::{CARD, CategoryTile, PageTitle};
use super::top_bar::MonthSwitcher;

const ALL: &str = "All categories";

fn amount_look_of(is_income: bool) -> &'static str {
    if is_income {
        return "text-success-foreground w-24 text-end font-medium tabular-nums";
    }
    "w-24 text-end font-medium tabular-nums"
}

pub fn category_choices() -> Vec<Choice> {
    let categories = CATEGORIES.into_iter();
    let choices = categories.map(|category| Choice::new(category.label(), category.label()));
    choices.collect()
}

fn filter_choices() -> Vec<Choice> {
    let mut choices = vec![Choice::new(ALL, ALL)];
    choices.extend(category_choices());
    choices
}

fn filter_value_of(ledger: &Ledger) -> String {
    let Some(category) = ledger.category_filter else {
        return ALL.to_string();
    };
    category.label().to_string()
}

#[component]
fn TransactionItem(row: TransactionRow, ledger: RwSignal<Ledger>) -> impl IntoView {
    let id = row.id;
    let category = row.category;
    let remove_label = format!("Remove {}", row.payee);
    let menu_label = format!("Category of {}", row.payee);
    let value = Signal::derive(move || category.label().to_string());
    let choices = Signal::derive(category_choices);
    let change_category = Callback::new(move |label: String| {
        ledger.update(|ledger| ledger.move_to_category(id, &label));
    });
    view! {
        <li class="flex flex-wrap items-center gap-x-3 gap-y-2 py-2 text-[13px]">
            <CategoryTile category=category />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate font-medium">{row.payee}</span>
                <span class="text-muted-foreground truncate text-xs">{row.account}</span>
            </span>
            <div class="order-last flex w-full justify-end gap-1 @2xl:order-none @2xl:w-auto">
                <ChoiceMenu
                    label=menu_label
                    value=value
                    choices=choices
                    on_change=change_category
                    class="w-40"
                />
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label=remove_label
                    on_click=move |_| ledger.update(|ledger| ledger.remove(id))
                >
                    <Trash2Icon />
                </Button>
            </div>
            <span class=amount_look_of(row.is_income)>{row.amount}</span>
        </li>
    }
}

#[component]
fn DaySection(group: DayGroup, ledger: RwSignal<Ledger>) -> impl IntoView {
    let label = group.label.clone();
    let rows = group
        .rows
        .into_iter()
        .map(|row| view! { <TransactionItem row=row ledger=ledger /> })
        .collect_view();
    view! {
        <section aria-label=label class=cn(&[CARD, "px-4 py-2.5"])>
            <div class="text-muted-foreground flex justify-between text-xs tabular-nums">
                <h2>{group.label}</h2>
                <span>{group.total}</span>
            </div>
            <ul>{rows}</ul>
        </section>
    }
}

#[component]
pub fn TransactionsPage(ledger: RwSignal<Ledger>) -> impl IntoView {
    let groups = Memo::new(move |_| ledger.with(Ledger::day_groups));
    let is_empty = Memo::new(move |_| groups.with(Vec::is_empty));
    let query = Signal::derive(move || ledger.with(|ledger| ledger.query.clone()));
    let filter = Signal::derive(move || ledger.with(filter_value_of));
    let line = Signal::derive(move || ledger.with(Ledger::shown_label));
    let choices = Signal::derive(filter_choices);
    let change_filter = Callback::new(move |label: String| {
        ledger.update(|ledger| ledger.filter_by(&label));
    });
    let list = move || {
        if is_empty.get() {
            return view! {
                <div class=cn(
                    &[CARD, "flex flex-col items-center gap-1 px-6 py-14 text-center"],
                )>
                    <p class="text-sm font-medium">"Nothing in this view"</p>
                    <p class="text-muted-foreground text-xs">
                        "No transaction of this month matches the filters."
                    </p>
                    <Button
                        variant=ButtonVariant::Outline
                        class="mt-3"
                        on_click=move |_| ledger.update(Ledger::clear_filters)
                    >
                        "Clear filters"
                    </Button>
                </div>
            }
            .into_any();
        }
        view! {
            <div class="flex flex-col gap-3">
                <For
                    each=move || groups.get()
                    key=|group| format!("{group:?}")
                    children=move |group| view! { <DaySection group=group ledger=ledger /> }
                />
            </div>
        }
        .into_any()
    };
    view! {
        <div class="flex flex-wrap items-end justify-between gap-3">
            <PageTitle title="Transactions" line=line />
            <MonthSwitcher ledger=ledger />
        </div>
        <div class="flex flex-col gap-2 @lg:flex-row">
            <Input
                attr:r#type="search"
                attr:aria-label="Search transactions"
                attr:placeholder="Search a shop or a person"
                value=query
                on_value_change=move |text: String| {
                    ledger.update(|ledger| ledger.query = text);
                }
                class="@lg:max-w-72"
            />
            <ChoiceMenu
                label="Category"
                value=filter
                choices=choices
                on_change=change_filter
                class="w-full @lg:w-44"
            />
        </div>
        {list}
    }
}

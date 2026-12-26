use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::FilterIcon;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::menubar::{
    Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
    MenubarSeparator,
};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-2xl flex-col gap-1 rounded-2xl p-1";

const SHEET: &str = "bg-card hairline-ring ring-border min-h-64 overflow-x-auto rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px]";

const CELL: &str = "h-10 px-3 text-left text-[13px] whitespace-nowrap";

const HEAD: &str = "text-muted-foreground h-9 px-3 text-left text-xs font-medium whitespace-nowrap";

const SORTS: [(&str, &str); 3] = [
    ("due", "Return date"),
    ("name", "Item name"),
    ("fee", "Highest fee"),
];

const STATES: [Lending; 3] = [Lending::Out, Lending::Late, Lending::Back];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lending {
    Out,
    Late,
    Back,
}

impl Lending {
    fn label(self) -> &'static str {
        match self {
            Self::Out => "Out",
            Self::Late => "Late",
            Self::Back => "Returned",
        }
    }

    fn tone(self) -> BadgeVariant {
        match self {
            Self::Out => BadgeVariant::Secondary,
            Self::Late => BadgeVariant::Destructive,
            Self::Back => BadgeVariant::Success,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Loan {
    item: &'static str,
    borrower: &'static str,
    day: u32,
    fee: u32,
    state: Lending,
}

const LOANS: [Loan; 6] = [
    Loan {
        item: "Tile cutter",
        borrower: "Marlo Venn",
        day: 14,
        fee: 18,
        state: Lending::Out,
    },
    Loan {
        item: "Ladder, 4 m",
        borrower: "Ines Okafor",
        day: 9,
        fee: 12,
        state: Lending::Late,
    },
    Loan {
        item: "Pressure washer",
        borrower: "Tova Brandt",
        day: 21,
        fee: 35,
        state: Lending::Out,
    },
    Loan {
        item: "Sander",
        borrower: "Reza Amini",
        day: 3,
        fee: 9,
        state: Lending::Back,
    },
    Loan {
        item: "Garden drill",
        borrower: "Ines Okafor",
        day: 17,
        fee: 28,
        state: Lending::Out,
    },
    Loan {
        item: "Paint sprayer",
        borrower: "Colm Reyes",
        day: 6,
        fee: 22,
        state: Lending::Late,
    },
];

fn rows_of(sort: &str, shown: &[Lending]) -> Vec<Loan> {
    let kept = LOANS.into_iter().filter(|loan| shown.contains(&loan.state));
    let mut rows: Vec<Loan> = kept.collect();
    match sort {
        "name" => rows.sort_by_key(|loan| loan.item),
        "fee" => rows.sort_by_key(|loan| std::cmp::Reverse(loan.fee)),
        _ => rows.sort_by_key(|loan| loan.day),
    }
    rows
}

fn toggled(mut shown: Vec<Lending>, state: Lending) -> Vec<Lending> {
    if shown.contains(&state) {
        shown.retain(|listed| *listed != state);
        return shown;
    }
    shown.push(state);
    shown
}

fn total_text_of(rows: &[Loan]) -> String {
    let count = rows.len();
    let fees: u32 = rows.iter().map(|loan| loan.fee).sum();
    match count {
        1 => format!("1 loan, ${fees} in fees"),
        _ => format!("{count} loans, ${fees} in fees"),
    }
}

#[component]
pub fn Menubar03() -> impl IntoView {
    let sort = RwSignal::new("due".to_string());
    let shown = RwSignal::new(STATES.to_vec());
    let has_borrower = RwSignal::new(true);
    let has_fee = RwSignal::new(true);
    let rows = Memo::new(move |_| rows_of(&sort.get(), &shown.get()));
    let is_empty = move || rows.with(Vec::is_empty);
    let total = move || rows.with(|rows| total_text_of(rows));
    let head = move |label: &'static str| view! { <th scope="col" class=HEAD>{label}</th> };
    let row = move |loan: Loan| {
        view! {
            <tr class="hover:bg-foreground/[0.03] transition-colors duration-150">
                <td class=CELL>{loan.item}</td>
                <Show when=move || has_borrower.get()>
                    <td class=CELL>{loan.borrower}</td>
                </Show>
                <td class=CELL>
                    <span class="tabular-nums">{format!("May {}", loan.day)}</span>
                </td>
                <Show when=move || has_fee.get()>
                    <td class=CELL>
                        <span class="tabular-nums">{format!("${}", loan.fee)}</span>
                    </td>
                </Show>
                <td class=CELL>
                    <Badge variant=loan.state.tone()>{loan.state.label()}</Badge>
                </td>
            </tr>
        }
    };
    let empty = move || {
        view! {
            <EmptyState
                title="No loan to show"
                description="Every state is hidden in the Show menu."
                icon=|| view! { <FilterIcon /> }
            >
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_: ev::MouseEvent| shown.set(STATES.to_vec())
                >
                    "Show every loan"
                </Button>
            </EmptyState>
        }
    };
    view! {
        <div class=FRAME>
            <Menubar label="Loans table" class="bg-transparent shadow-none ring-0">
                <MenubarMenu value="show" label="Show">
                    {STATES
                        .into_iter()
                        .map(|state| {
                            let is_shown = MaybeProp::derive(move || {
                                Some(shown.with(|shown| shown.contains(&state)))
                            });
                            view! {
                                <MenubarCheckboxItem
                                    checked=is_shown
                                    on_checked_change=move |_: bool| {
                                        let next = toggled(shown.get_untracked(), state);
                                        shown.set(next);
                                    }
                                >
                                    {state.label()}
                                </MenubarCheckboxItem>
                            }
                        })
                        .collect_view()}
                    <MenubarSeparator />
                    <MenubarItem on_click=move |_: ev::MouseEvent| {
                        shown.set(vec![Lending::Late])
                    }>"Only late loans"</MenubarItem>
                    <MenubarItem on_click=move |_: ev::MouseEvent| {
                        shown.set(STATES.to_vec())
                    }>"Every loan"</MenubarItem>
                </MenubarMenu>
                <MenubarMenu value="sort" label="Sort">
                    <MenubarRadioGroup
                        value=sort
                        on_value_change=move |next: String| sort.set(next)
                    >
                        {SORTS
                            .into_iter()
                            .map(|(value, label)| {
                                view! { <MenubarRadioItem value=value>{label}</MenubarRadioItem> }
                            })
                            .collect_view()}
                    </MenubarRadioGroup>
                </MenubarMenu>
                <MenubarMenu value="columns" label="Columns">
                    <MenubarCheckboxItem
                        checked=has_borrower
                        on_checked_change=move |next: bool| has_borrower.set(next)
                    >
                        "Borrower"
                    </MenubarCheckboxItem>
                    <MenubarCheckboxItem
                        checked=has_fee
                        on_checked_change=move |next: bool| has_fee.set(next)
                    >
                        "Fee"
                    </MenubarCheckboxItem>
                </MenubarMenu>
            </Menubar>
            <div role="group" tabindex="0" aria-label="Loans" class=SHEET>
                <Show when=move || !is_empty() fallback=empty>
                    <table class="w-full">
                        <thead>
                            <tr>
                                {head("Item")}
                                <Show when=move || has_borrower.get()>{head("Borrower")}</Show>
                                {head("Due")}
                                <Show when=move || has_fee.get()>{head("Fee")}</Show>
                                {head("State")}
                            </tr>
                        </thead>
                        <tbody>
                            <For each=move || rows.get() key=|loan| loan.item children=row />
                        </tbody>
                    </table>
                </Show>
            </div>
            <p
                aria-live="polite"
                class="text-muted-foreground px-3 py-1.5 text-xs tabular-nums"
            >
                {total}
            </p>
        </div>
    }
}

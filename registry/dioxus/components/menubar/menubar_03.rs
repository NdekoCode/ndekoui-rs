use dioxus::prelude::*;
use ndekoui_dioxus::icons::FilterIcon;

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
pub fn Menubar03() -> Element {
    let mut sort = use_signal(|| "due".to_string());
    let mut shown = use_signal(|| STATES.to_vec());
    let mut has_borrower = use_signal(|| true);
    let mut has_fee = use_signal(|| true);
    let rows = rows_of(&sort.read(), &shown.read());
    let is_empty = rows.is_empty();
    let total = total_text_of(&rows);
    rsx! {
        div { class: FRAME,
            Menubar { label: "Loans table", class: "bg-transparent shadow-none ring-0",
                MenubarMenu { value: "show", label: "Show",
                    for state in STATES {
                        MenubarCheckboxItem {
                            key: "{state.label()}",
                            checked: shown.read().contains(&state),
                            on_checked_change: move |_: bool| {
                                let next = toggled(shown.cloned(), state);
                                shown.set(next);
                            },
                            "{state.label()}"
                        }
                    }
                    MenubarSeparator {}
                    MenubarItem { onclick: move |_| shown.set(vec![Lending::Late]), "Only late loans" }
                    MenubarItem { onclick: move |_| shown.set(STATES.to_vec()), "Every loan" }
                }
                MenubarMenu { value: "sort", label: "Sort",
                    MenubarRadioGroup {
                        value: sort(),
                        on_value_change: move |next: String| sort.set(next),
                        for (value , label) in SORTS {
                            MenubarRadioItem { key: "{value}", value, "{label}" }
                        }
                    }
                }
                MenubarMenu { value: "columns", label: "Columns",
                    MenubarCheckboxItem {
                        checked: has_borrower(),
                        on_checked_change: move |next: bool| has_borrower.set(next),
                        "Borrower"
                    }
                    MenubarCheckboxItem {
                        checked: has_fee(),
                        on_checked_change: move |next: bool| has_fee.set(next),
                        "Fee"
                    }
                }
            }
            div { role: "group", tabindex: "0", aria_label: "Loans", class: SHEET,
                if is_empty {
                    EmptyState {
                        title: "No loan to show",
                        description: "Every state is hidden in the Show menu.",
                        icon: rsx! {
                            FilterIcon {}
                        },
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| shown.set(STATES.to_vec()),
                            "Show every loan"
                        }
                    }
                } else {
                    table { class: "w-full",
                        thead {
                            tr {
                                th { scope: "col", class: HEAD, "Item" }
                                if has_borrower() {
                                    th { scope: "col", class: HEAD, "Borrower" }
                                }
                                th { scope: "col", class: HEAD, "Due" }
                                if has_fee() {
                                    th { scope: "col", class: HEAD, "Fee" }
                                }
                                th { scope: "col", class: HEAD, "State" }
                            }
                        }
                        tbody {
                            for loan in rows {
                                tr { key: "{loan.item}", class: "hover:bg-foreground/[0.03] transition-colors duration-150",
                                    td { class: CELL, "{loan.item}" }
                                    if has_borrower() {
                                        td { class: CELL, "{loan.borrower}" }
                                    }
                                    td { class: CELL, span { class: "tabular-nums", "May {loan.day}" } }
                                    if has_fee() {
                                        td { class: CELL, span { class: "tabular-nums", "${loan.fee}" } }
                                    }
                                    td { class: CELL,
                                        Badge { variant: loan.state.tone(), "{loan.state.label()}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { "aria-live": "polite", class: "text-muted-foreground px-3 py-1.5 text-xs tabular-nums", "{total}" }
        }
    }
}

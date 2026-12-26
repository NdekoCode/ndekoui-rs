use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FilterIcon, SearchIcon, UndoIcon, XIcon};

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::panel::{ENTER, HINT, PanelCard, WELL};

const EXAMPLES: [&str; 3] = ["Unpaid over 200", "Paid in Oslo", "Largest first"];

struct Invoice {
    client: &'static str,
    city: &'static str,
    amount: u32,
    is_paid: bool,
}

static INVOICES: [Invoice; 8] = [
    Invoice {
        client: "Halden Prints",
        city: "Oslo",
        amount: 420,
        is_paid: false,
    },
    Invoice {
        client: "Oak and Pine",
        city: "Bergen",
        amount: 96,
        is_paid: false,
    },
    Invoice {
        client: "Studio Fjord",
        city: "Oslo",
        amount: 310,
        is_paid: true,
    },
    Invoice {
        client: "Nordlys Paper",
        city: "Tromso",
        amount: 184,
        is_paid: false,
    },
    Invoice {
        client: "Mill Street Cafe",
        city: "Bergen",
        amount: 75,
        is_paid: true,
    },
    Invoice {
        client: "Lind Ceramics",
        city: "Oslo",
        amount: 268,
        is_paid: false,
    },
    Invoice {
        client: "Berg Cycles",
        city: "Tromso",
        amount: 540,
        is_paid: true,
    },
    Invoice {
        client: "Holm Gardens",
        city: "Bergen",
        amount: 232,
        is_paid: false,
    },
];

const CITIES: [&str; 3] = ["Oslo", "Bergen", "Tromso"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Paid(bool),
    Over(u32),
    Under(u32),
    City(&'static str),
    LargestFirst,
}

fn label_of(part: Part) -> String {
    match part {
        Part::Paid(true) => "Paid".to_string(),
        Part::Paid(false) => "Unpaid".to_string(),
        Part::Over(amount) => format!("Over ${amount}"),
        Part::Under(amount) => format!("Under ${amount}"),
        Part::City(city) => format!("In {city}"),
        Part::LargestFirst => "Largest first".to_string(),
    }
}

fn number_after(words: &[String], marks: &[&str]) -> Option<u32> {
    let position = words
        .iter()
        .position(|word| marks.contains(&word.as_str()))?;
    let next = words.get(position + 1)?;
    next.trim_start_matches('$').parse::<u32>().ok()
}

fn parts_of(question: &str) -> Vec<Part> {
    let words = words_of(&question.to_lowercase());
    let has = |wanted: &str| words.iter().any(|word| word == wanted);
    let mut parts = Vec::new();
    let is_unpaid = has("unpaid") || has("open") || has("late");
    if is_unpaid {
        parts.push(Part::Paid(false));
    } else if has("paid") {
        parts.push(Part::Paid(true));
    }
    if let Some(amount) = number_after(&words, &["over", "above"]) {
        parts.push(Part::Over(amount));
    }
    if let Some(amount) = number_after(&words, &["under", "below"]) {
        parts.push(Part::Under(amount));
    }
    for city in CITIES {
        if has(&city.to_lowercase()) {
            parts.push(Part::City(city));
        }
    }
    let is_ordered = has("largest") || has("biggest");
    if is_ordered {
        parts.push(Part::LargestFirst);
    }
    parts
}

fn passes(invoice: &Invoice, part: Part) -> bool {
    match part {
        Part::Paid(is_paid) => invoice.is_paid == is_paid,
        Part::Over(amount) => invoice.amount > amount,
        Part::Under(amount) => invoice.amount < amount,
        Part::City(city) => invoice.city == city,
        Part::LargestFirst => true,
    }
}

fn is_city(part: &Part) -> bool {
    matches!(part, Part::City(_))
}

fn is_in_cities(invoice: &Invoice, parts: &[Part]) -> bool {
    let mut cities = parts.iter().filter(|part| is_city(part)).peekable();
    if cities.peek().is_none() {
        return true;
    }
    cities.any(|part| passes(invoice, *part))
}

fn rows_of(parts: &[Part]) -> Vec<usize> {
    let mut rows = Vec::new();
    for (index, invoice) in INVOICES.iter().enumerate() {
        let mut others = parts.iter().filter(|part| !is_city(part));
        let passes_others = others.all(|part| passes(invoice, *part));
        if passes_others && is_in_cities(invoice, parts) {
            rows.push(index);
        }
    }
    if parts.contains(&Part::LargestFirst) {
        rows.sort_by(|left, right| INVOICES[*right].amount.cmp(&INVOICES[*left].amount));
    }
    rows
}

fn total_of(rows: &[usize]) -> u32 {
    rows.iter().map(|row| INVOICES[*row].amount).sum()
}

fn money_of(amount: u32) -> String {
    let thousands = amount / 1000;
    let rest = amount % 1000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn summary_of(rows: &[usize]) -> String {
    let invoices = count_of(rows.len(), "invoice", None);
    let total = money_of(total_of(rows));
    format!("{invoices}, {total} in total")
}

fn state_label_of(is_paid: bool) -> &'static str {
    if is_paid {
        return "Paid";
    }
    "Unpaid"
}

fn state_variant_of(is_paid: bool) -> BadgeVariant {
    if is_paid {
        return BadgeVariant::Success;
    }
    BadgeVariant::Warning
}

const NOT_UNDERSTOOD: &str =
    "I did not find a filter in that. Try a city, paid or unpaid, or an amount like over 200.";

fn row_view(row: usize) -> impl IntoView {
    let invoice = &INVOICES[row];
    view! {
        <TableRow>
            <TableCell class="font-medium">{invoice.client}</TableCell>
            <TableCell class="max-sm:hidden">{invoice.city}</TableCell>
            <TableCell>
                <Badge variant=state_variant_of(invoice.is_paid)>
                    {state_label_of(invoice.is_paid)}
                </Badge>
            </TableCell>
            <TableCell class="text-right tabular-nums">{format!("${}", invoice.amount)}</TableCell>
        </TableRow>
    }
}

#[component]
pub fn Assistant06() -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let parts = RwSignal::new(Vec::<Part>::new());
    let past = RwSignal::new(Vec::<Vec<Part>>::new());
    let is_lost = RwSignal::new(false);
    let rows = Memo::new(move |_| parts.with(|current| rows_of(current)));
    let has_parts = move || parts.with(|current| !current.is_empty());
    let apply = move |next: Vec<Part>| {
        let before = parts.get_untracked();
        past.update(|states| states.push(before));
        parts.set(next);
        is_lost.set(false);
    };
    let ask = move |question: String| {
        let next = parts_of(&question);
        if next.is_empty() {
            is_lost.set(true);
            return;
        }
        apply(next);
        draft.set(String::new());
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        ask(draft.get_untracked());
    };
    let change_draft = move |next: String| {
        draft.set(next);
        is_lost.set(false);
    };
    let undo = move |_: ev::MouseEvent| {
        let before = past.try_update(Vec::pop).flatten();
        if let Some(before) = before {
            parts.set(before);
        }
    };
    let chip = move |part: Part| {
        let remove = move |_: ev::MouseEvent| {
            let mut next = parts.get_untracked();
            next.retain(|kept| *kept != part);
            apply(next);
        };
        view! {
            <Badge variant=BadgeVariant::Default class=cn(&["h-6 gap-1 pe-0.5", ENTER])>
                {label_of(part)}
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    class="size-5 [&_svg]:size-3"
                    attr:aria-label=format!("Remove {}", label_of(part))
                    on_click=remove
                >
                    <XIcon />
                </Button>
            </Badge>
        }
    };
    let examples = move || {
        let examples = EXAMPLES.into_iter().map(|example| {
            let choose = move |_: ev::MouseEvent| ask(example.to_string());
            view! {
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=choose>
                    {example}
                </Button>
            }
        });
        examples.collect_view()
    };

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Invoices"
            hint="Ask in your own words. The filter stays visible, so you can check it."
            note="Fictional invoices."
        >
            <form class="flex gap-2" on:submit=submit>
                <Input
                    value=draft
                    attr:aria-label="Ask the table"
                    attr:placeholder="Which ones are unpaid in Bergen?"
                    on_value_change=change_draft
                />
                <Button r#type="submit">
                    <SearchIcon />
                    "Ask"
                </Button>
            </form>
            <Show when=move || is_lost.get()>
                <p role="status" class=cn(&[WELL, ENTER, "px-3 py-2 text-[13px]"])>
                    {NOT_UNDERSTOOD}
                </p>
            </Show>
            <div class="flex min-h-8 flex-wrap items-center gap-1.5">
                <Show when=has_parts fallback=examples>
                    <FilterIcon class="text-muted-foreground size-3.5" />
                    <For
                        each=move || parts.get()
                        key=|part| label_of(*part)
                        children=chip
                    />
                </Show>
                <Show when=move || past.with(|states| !states.is_empty())>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        class="ms-auto"
                        on_click=undo
                    >
                        <UndoIcon />
                        "Undo"
                    </Button>
                </Show>
            </div>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Client"</TableHead>
                        <TableHead class="max-sm:hidden">"City"</TableHead>
                        <TableHead>"State"</TableHead>
                        <TableHead class="text-right">"Amount"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <For each=move || rows.get() key=|row| *row children=row_view />
                </TableBody>
            </Table>
            <Show when=move || rows.with(Vec::is_empty)>
                <p class="text-muted-foreground py-6 text-center text-[13px]">
                    "No invoice matches. Remove a filter or undo."
                </p>
            </Show>
            <p aria-live="polite" class=cn(&[HINT, "tabular-nums"])>
                {move || rows.with(|current| summary_of(current))}
            </p>
        </PanelCard>
    }
}

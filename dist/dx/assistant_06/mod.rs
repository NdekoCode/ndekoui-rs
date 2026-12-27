use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FilterIcon, SearchIcon, UndoIcon, XIcon};

use crate::components::words::{count_of, words_of};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use self::parts::panel::{ENTER, HINT, PanelCard, WELL};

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

#[component]
pub fn Assistant06() -> Element {
    let mut draft = use_signal(String::new);
    let mut parts = use_signal(Vec::<Part>::new);
    let mut past = use_signal(Vec::<Vec<Part>>::new);
    let mut is_lost = use_signal(|| false);
    let rows = rows_of(&parts.read());
    let has_past = !past.read().is_empty();
    let has_parts = !parts.read().is_empty();
    let mut apply = move |next: Vec<Part>| {
        let before = parts();
        past.write().push(before);
        parts.set(next);
        is_lost.set(false);
    };
    let mut ask = move |question: String| {
        let next = parts_of(&question);
        if next.is_empty() {
            is_lost.set(true);
            return;
        }
        apply(next);
        draft.set(String::new());
    };
    let undo = move |_| {
        let before = past.write().pop();
        if let Some(before) = before {
            parts.set(before);
        }
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Invoices",
            hint: "Ask in your own words. The filter stays visible, so you can check it.",
            note: "Fictional invoices.",
            form {
                class: "flex gap-2",
                onsubmit: move |event: FormEvent| {
                    event.prevent_default();
                    ask(draft());
                },
                Input {
                    value: draft(),
                    aria_label: "Ask the table",
                    placeholder: "Which ones are unpaid in Bergen?",
                    on_value_change: move |next: String| {
                        draft.set(next);
                        is_lost.set(false);
                    },
                }
                Button { r#type: "submit",
                    SearchIcon {}
                    "Ask"
                }
            }
            if is_lost() {
                p { role: "status", class: cn(&[WELL, ENTER, "px-3 py-2 text-[13px]"]), {NOT_UNDERSTOOD} }
            }
            div { class: "flex min-h-8 flex-wrap items-center gap-1.5",
                if has_parts {
                    FilterIcon { class: "text-muted-foreground size-3.5" }
                    for part in parts() {
                        Badge { key: "{label_of(part)}", variant: BadgeVariant::Default, class: cn(&["h-6 gap-1 pe-0.5", ENTER]),
                            {label_of(part)}
                            Button {
                                size: ButtonSize::IconSm,
                                variant: ButtonVariant::Ghost,
                                class: "size-5 [&_svg]:size-3",
                                aria_label: "Remove {label_of(part)}",
                                onclick: move |_| {
                                    let mut next = parts();
                                    next.retain(|kept| *kept != part);
                                    apply(next);
                                },
                                XIcon {}
                            }
                        }
                    }
                } else {
                    for example in EXAMPLES {
                        Button {
                            key: "{example}",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| ask(example.to_string()),
                            "{example}"
                        }
                    }
                }
                if has_past {
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, class: "ms-auto", onclick: undo,
                        UndoIcon {}
                        "Undo"
                    }
                }
            }
            Table {
                TableHeader {
                    TableRow {
                        TableHead { "Client" }
                        TableHead { class: "max-sm:hidden", "City" }
                        TableHead { "State" }
                        TableHead { class: "text-right", "Amount" }
                    }
                }
                TableBody {
                    for row in rows.iter().copied() {
                        TableRow { key: "{row}",
                            TableCell { class: "font-medium", "{INVOICES[row].client}" }
                            TableCell { class: "max-sm:hidden", "{INVOICES[row].city}" }
                            TableCell {
                                Badge { variant: state_variant_of(INVOICES[row].is_paid), {state_label_of(INVOICES[row].is_paid)} }
                            }
                            TableCell { class: "text-right tabular-nums", "${INVOICES[row].amount}" }
                        }
                    }
                }
            }
            if rows.is_empty() {
                p { class: "text-muted-foreground py-6 text-center text-[13px]", "No invoice matches. Remove a filter or undo." }
            }
            p { "aria-live": "polite", class: cn(&[HINT, "tabular-nums"]), {summary_of(&rows)} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

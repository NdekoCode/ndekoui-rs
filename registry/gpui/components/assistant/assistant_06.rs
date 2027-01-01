use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{FilterIcon, SearchIcon, UndoIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::panel::{PanelCard, enter_look, hint_look, well_look};

const EXAMPLES: [&str; 3] = ["Unpaid over 200", "Paid in Oslo", "Largest first"];

#[derive(Clone)]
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

pub struct Assistant06 {
    key: Key,
}

component!(Assistant06);
ndekoui_gpui::default_new!(Assistant06);

#[allow(dead_code)]
impl Assistant06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, String::new);
        let parts = use_signal(window, cx, Vec::<Part>::new);
        let past = use_signal(window, cx, Vec::<Vec<Part>>::new);
        let is_lost = use_signal(window, cx, || false);
        let rows = rows_of(&parts.read());
        let has_past = !past.read().is_empty();
        let has_parts = !parts.read().is_empty();
        let apply = {
            let is_lost = is_lost.clone();
            let parts = parts.clone();
            let past = past.clone();
            move |next: Vec<Part>| {
                let before = parts();
                past.write().push(before);
                parts.set(next);
                is_lost.set(false);
            }
        };
        let ask = {
            let apply = apply.clone();
            let draft = draft.clone();
            let is_lost = is_lost.clone();
            move |question: String| {
                let next = parts_of(&question);
                if next.is_empty() {
                    is_lost.set(true);
                    return;
                }
                apply(next);
                draft.set(String::new());
            }
        };
        let undo = {
            let parts = parts.clone();
            move |_| {
                let before = past.write().pop();
                if let Some(before) = before {
                    parts.set(before);
                }
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Invoices")
            .hint("Ask in your own words. The filter stays visible, so you can check it.")
            .note("Fictional invoices.")
            .child(control::form(
                {
                    let ask = ask.clone();
                    let draft = draft.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        ask(draft());
                    }
                },
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Input::new()
                            .value(draft())
                            .aria_label("Ask the table")
                            .placeholder("Which ones are unpaid in Bergen?")
                            .on_value_change({
                                let is_lost = is_lost.clone();
                                move |next: String| {
                                    draft.set(next);
                                    is_lost.set(false);
                                }
                            }),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .child(SearchIcon::new())
                            .child("Ask"),
                    ),
            ))
            .when(is_lost(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            well_look(),
                            enter_look(),
                            Look::new().px_3().py_2().text_size(px(13.0)),
                        ]))
                        .role(Role::Status)
                        .child(NOT_UNDERSTOOD),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_8()
                            .flex_wrap()
                            .items_center()
                            .gap_1p5(),
                    )
                    .map(|parent| {
                        if has_parts {
                            return parent
                                .child(FilterIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ))
                                .children(parts().into_iter().map(|part| {
                                    Badge::new()
                                        .key(label_of(part))
                                        .look(cn([
                                            Look::new().h_6().gap_1().pr_0p5(),
                                            enter_look(),
                                        ]))
                                        .variant(BadgeVariant::Default)
                                        .child(label_of(part))
                                        .child(
                                            Button::new()
                                                .look(Look::new().size_5())
                                                .size(ButtonSize::IconSm)
                                                .variant(ButtonVariant::Ghost)
                                                .aria_label(format!("Remove {}", label_of(part)))
                                                .on_click({
                                                    let apply = apply.clone();
                                                    let parts = parts.clone();
                                                    move |_| {
                                                        let mut next = parts();
                                                        next.retain(|kept| *kept != part);
                                                        apply(next);
                                                    }
                                                })
                                                .child(XIcon::new()),
                                        )
                                }));
                        }
                        parent.children(EXAMPLES.into_iter().map(|example| {
                            Button::new()
                                .key(example)
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let ask = ask.clone();
                                    let example = example;
                                    move |_| ask(example.to_string())
                                })
                                .child(example)
                        }))
                    })
                    .when(has_past, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().ml_auto())
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_click(undo)
                                .child(UndoIcon::new())
                                .child("Undo"),
                        )
                    }),
            )
            .child(
                Table::new()
                    .child(
                        TableHeader::new().child(
                            TableRow::new()
                                .child(TableHead::new().child("Client"))
                                .child(
                                    TableHead::new()
                                        .look(Look::new().max_sm(|look| look.hidden()))
                                        .child("City"),
                                )
                                .child(TableHead::new().child("State"))
                                .child(
                                    TableHead::new()
                                        .look(Look::new().text_right())
                                        .child("Amount"),
                                ),
                        ),
                    )
                    .child(TableBody::new().children(rows.iter().copied().map(|row| {
                        TableRow::new()
                            .key(row)
                            .child(
                                TableCell::new()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(INVOICES[row].client),
                            )
                            .child(
                                TableCell::new()
                                    .look(Look::new().max_sm(|look| look.hidden()))
                                    .child(INVOICES[row].city),
                            )
                            .child(
                                TableCell::new().child(
                                    Badge::new()
                                        .variant(state_variant_of(INVOICES[row].is_paid))
                                        .child(state_label_of(INVOICES[row].is_paid)),
                                ),
                            )
                            .child(
                                TableCell::new()
                                    .look(Look::new().text_right().tabular())
                                    .child(format!("${}", INVOICES[row].amount)),
                            )
                    }))),
            )
            .when(rows.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_6()
                                .text_center()
                                .text_size(px(13.0)),
                        )
                        .child("No invoice matches. Remove a filter or undo."),
                )
            })
            .child(
                div()
                    .look(cn([hint_look(), Look::new().tabular()]))
                    .child(summary_of(&rows)),
            )
    }
}

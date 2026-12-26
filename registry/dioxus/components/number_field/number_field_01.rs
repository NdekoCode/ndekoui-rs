use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, ReceiptIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::number_field::{
    Currency, NumberField, NumberFormatOptions, NumberStyle,
};

const CARD: &str =
    "bg-background hairline-ring ring-border w-full min-w-0 max-w-2xl rounded-2xl p-1";

const SHEET: &str = "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LINE: &str = "grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] items-end gap-2 sm:grid-cols-[1fr_7.5rem_8.5rem_5.5rem_auto]";

const TAX: f64 = 0.2;

#[derive(Clone, Debug, PartialEq)]
struct Line {
    id: u32,
    label: String,
    hours: f64,
    rate: f64,
}

fn line_of(id: u32, label: &str, hours: f64, rate: f64) -> Line {
    Line {
        id,
        label: label.to_string(),
        hours,
        rate,
    }
}

fn first_lines() -> Vec<Line> {
    vec![
        line_of(1, "Survey of the roof", 3.5, 80.0),
        line_of(2, "Gutter repair", 6.0, 65.0),
    ]
}

fn next_line_of(lines: &[Line]) -> Line {
    let highest = lines.iter().map(|line| line.id).max();
    let id = highest.unwrap_or_default() + 1;
    line_of(id, "", 1.0, 65.0)
}

fn price_format() -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    }
}

fn money_of(amount: f64) -> String {
    format!("${amount:.2}")
}

fn subtotal_of(lines: &[Line]) -> f64 {
    lines
        .iter()
        .map(|line| line.hours * line.rate)
        .fold(0.0, |total, amount| total + amount)
}

fn edit(lines: &mut [Line], id: u32, change: impl FnOnce(&mut Line)) {
    let found = lines.iter_mut().find(|line| line.id == id);
    if let Some(line) = found {
        change(line);
    }
}

#[component]
pub fn NumberField01() -> Element {
    let mut lines = use_signal(first_lines);
    let subtotal = subtotal_of(&lines.read());
    let tax = subtotal * TAX;
    let is_empty = lines.read().is_empty();
    let add = move |_: MouseEvent| {
        let line = next_line_of(&lines.read());
        lines.write().push(line);
    };
    rsx! {
        section { aria_label: "Quote", class: CARD,
            div { class: SHEET,
                h3 { class: "text-sm font-medium", "Quote for 12 Harrow Lane" }
                if is_empty {
                    EmptyState {
                        title: "This quote has no line",
                        description: "Add the first task to see a total.",
                        icon: rsx! {
                            ReceiptIcon {}
                        },
                    }
                }
                for line in lines.cloned() {
                    div { key: "{line.id}", class: LINE,
                        Input {
                            class: "max-sm:col-span-2",
                            aria_label: "Task",
                            placeholder: "Name the task",
                            value: line.label.clone(),
                            on_value_change: move |next: String| {
                                edit(&mut lines.write(), line.id, |line| line.label = next);
                            },
                        }
                        NumberField {
                            label: "Hours",
                            value: line.hours,
                            min: 0.0,
                            max: 200.0,
                            step: 0.5,
                            on_value_change: move |next: Option<f64>| {
                                let hours = next.unwrap_or_default();
                                edit(&mut lines.write(), line.id, |line| line.hours = hours);
                            },
                        }
                        NumberField {
                            label: "Rate",
                            value: line.rate,
                            min: 0.0,
                            max: 500.0,
                            step: 5.0,
                            format: price_format(),
                            on_value_change: move |next: Option<f64>| {
                                let rate = next.unwrap_or_default();
                                edit(&mut lines.write(), line.id, |line| line.rate = rate);
                            },
                        }
                        p { class: "flex h-8 items-center text-[13px] sm:justify-end tabular-nums", "{money_of(line.hours * line.rate)}" }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            class: "justify-self-end",
                            aria_label: "Remove the line {line.label}",
                            onclick: move |_| lines.write().retain(|listed| listed.id != line.id),
                            XIcon {}
                        }
                    }
                }
                Button { variant: ButtonVariant::Outline, class: "w-fit", onclick: add,
                    PlusIcon {}
                    "Add a line"
                }
            }
            dl { class: "ms-auto grid w-full min-w-0 max-w-60 grid-cols-2 gap-y-1 px-4 py-3 text-[13px] tabular-nums",
                dt { class: "text-muted-foreground", "Subtotal" }
                dd { class: "text-right", "{money_of(subtotal)}" }
                dt { class: "text-muted-foreground", "Tax, 20%" }
                dd { class: "text-right", "{money_of(tax)}" }
                dt { class: "font-medium", "Total" }
                dd { "aria-live": "polite", class: "text-right font-medium", "{money_of(subtotal + tax)}" }
            }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{InboxIcon, PencilIcon, UndoIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use self::parts::panel::{Panel, SIMULATED};
use self::parts::ticket::{OrderKind, Side, price_from, quantity_from};
use crate::components::animated_size::AnimatedSize;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;
use crate::components::sparkline::figure_of;

const ROW: &str = "rounded-lg px-3 py-3 transition-[background-color,opacity] duration-200 data-editing:bg-foreground/[0.03]";

const FILL_TRACK: &str =
    "bg-foreground/[0.07] relative block h-1 w-full overflow-hidden rounded-full";

const FILL: &str = "bg-primary absolute inset-0 origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const PROBLEM: &str = "text-destructive-ink mt-1.5 text-xs text-pretty transition-opacity duration-150 starting:opacity-0";

const EMPTY: &str = "flex h-56 flex-col items-center justify-center gap-3 px-6 text-center transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq)]
struct OpenOrder {
    id: u32,
    symbol: &'static str,
    side: Side,
    kind: OrderKind,
    quantity: u32,
    filled: u32,
    price: f64,
    is_cancelled: bool,
}

const ORDERS: [OpenOrder; 4] = [
    OpenOrder {
        id: 1,
        symbol: "HLDN",
        side: Side::Buy,
        kind: OrderKind::Limit,
        quantity: 60,
        filled: 24,
        price: 182.5,
        is_cancelled: false,
    },
    OpenOrder {
        id: 2,
        symbol: "KAIO",
        side: Side::Sell,
        kind: OrderKind::Stop,
        quantity: 120,
        filled: 0,
        price: 84.0,
        is_cancelled: false,
    },
    OpenOrder {
        id: 3,
        symbol: "SLTA",
        side: Side::Sell,
        kind: OrderKind::Limit,
        quantity: 28,
        filled: 7,
        price: 134.2,
        is_cancelled: false,
    },
    OpenOrder {
        id: 4,
        symbol: "NVRA",
        side: Side::Buy,
        kind: OrderKind::Limit,
        quantity: 150,
        filled: 0,
        price: 55.8,
        is_cancelled: false,
    },
];

#[derive(Clone, Debug, PartialEq)]
struct Draft {
    id: u32,
    quantity: String,
    price: String,
}

fn first_orders() -> Vec<OpenOrder> {
    ORDERS.to_vec()
}

fn draft_of(order: &OpenOrder) -> Draft {
    Draft {
        id: order.id,
        quantity: order.quantity.to_string(),
        price: format!("{:.2}", order.price),
    }
}

fn problem_of(draft: &Draft, order: &OpenOrder) -> Option<String> {
    let Some(quantity) = quantity_from(&draft.quantity) else {
        return Some("Enter a whole number of shares".to_string());
    };
    if quantity <= order.filled {
        let filled = order.filled;
        return Some(format!(
            "{filled} shares are already filled, enter more than that"
        ));
    }
    if price_from(&draft.price).is_none() {
        return Some("Enter a price above zero".to_string());
    }
    None
}

fn changed_by(order: OpenOrder, draft: &Draft) -> OpenOrder {
    let quantity = quantity_from(&draft.quantity).unwrap_or(order.quantity);
    let price = price_from(&draft.price).unwrap_or(order.price);
    OpenOrder {
        quantity,
        price,
        ..order
    }
}

fn working_count_of(orders: &[OpenOrder]) -> usize {
    orders.iter().filter(|order| !order.is_cancelled).count()
}

fn count_words_of(count: usize) -> String {
    if count == 1 {
        return "1 order working".to_string();
    }
    format!("{count} orders working")
}

fn order_title_of(order: &OpenOrder) -> String {
    let side = order.side.word();
    let quantity = order.quantity;
    let symbol = order.symbol;
    format!("{side} {quantity} {symbol}")
}

fn order_terms_of(order: &OpenOrder) -> String {
    let kind = order.kind.word();
    let price = figure_of(order.price, 2);
    format!("{kind} at {price}")
}

fn filled_words_of(order: &OpenOrder) -> String {
    if order.is_cancelled {
        return "Cancelled".to_string();
    }
    if order.filled == 0 {
        return "Waiting".to_string();
    }
    let filled = order.filled;
    let quantity = order.quantity;
    format!("{filled} of {quantity} filled")
}

fn fill_style_of(order: &OpenOrder) -> String {
    let share = f64::from(order.filled) / f64::from(order.quantity.max(1));
    format!("transform:scaleX({share:.3})")
}

fn title_class_of(order: &OpenOrder) -> String {
    let base = "text-[13px] font-medium tabular-nums transition-colors duration-150";
    if order.is_cancelled {
        return cn(&[base, "text-muted-foreground line-through"]);
    }
    cn(&[base, order.side.ink()])
}

fn focus_by_id(id: &str) {
    let script = format!("document.getElementById({id:?})?.focus()");
    document::eval(&script);
}

#[component]
fn OrderRow(
    order: OpenOrder,
    draft: Signal<Option<Draft>>,
    on_change: EventHandler<OpenOrder>,
) -> Element {
    let mut draft = draft;
    let mut error = use_signal(|| None::<String>);
    let title = order_title_of(&order);
    let shown_draft = draft().filter(|draft| draft.id == order.id);
    let is_editing = shown_draft.is_some();
    let has_error = error.read().is_some();
    let edit_id = use_id();
    let saved_id = edit_id.clone();
    let closed_id = edit_id.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let Some(current) = draft() else {
            return;
        };
        let problem = problem_of(&current, &order);
        let is_ready = problem.is_none();
        error.set(problem);
        if is_ready {
            on_change.call(changed_by(order, &current));
            draft.set(None);
            focus_by_id(&saved_id);
        }
    };
    let stop_on_escape = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            error.set(None);
            draft.set(None);
            focus_by_id(&closed_id);
        }
    };
    rsx! {
        li { class: ROW, "data-editing": is_editing.then_some("true"),
            div { class: "flex items-center gap-3",
                div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
                    div { class: "flex items-baseline justify-between gap-2",
                        span { class: title_class_of(&order), "{title}" }
                        span { class: "text-muted-foreground text-xs tabular-nums", {order_terms_of(&order)} }
                    }
                    div { class: "flex items-center gap-3",
                        span { "aria-hidden": "true", class: FILL_TRACK,
                            span { class: FILL, style: fill_style_of(&order) }
                        }
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", {filled_words_of(&order)} }
                    }
                }
                div { class: "flex shrink-0 items-center gap-0.5",
                    if order.is_cancelled {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_change.call(OpenOrder { is_cancelled: false, ..order }),
                            UndoIcon { class: "size-3.5" }
                            "Undo"
                        }
                    } else {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            id: "{edit_id}",
                            aria_label: "Edit: {title}",
                            aria_expanded: is_editing,
                            onclick: move |_| {
                                error.set(None);
                                if is_editing {
                                    draft.set(None);
                                } else {
                                    draft.set(Some(draft_of(&order)));
                                }
                            },
                            PencilIcon { class: "size-3.5" }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Cancel: {title}",
                            onclick: move |_| {
                                draft.set(None);
                                on_change.call(OpenOrder { is_cancelled: true, ..order });
                            },
                            XIcon { class: "size-3.5" }
                        }
                    }
                }
            }
            AnimatedSize {
                if let Some(shown) = shown_draft {
                    form {
                        novalidate: true,
                        onsubmit: save,
                        onkeydown: stop_on_escape,
                        class: "p-0.5 pt-3",
                        div {
                            div { class: "flex items-end gap-2",
                                Field { invalid: has_error, class: "min-w-0 flex-1 gap-0",
                                    FieldLabel { class: "mb-1.5", "Shares" }
                                    Input {
                                        inputmode: "numeric",
                                        class: "tabular-nums",
                                        value: shown.quantity.clone(),
                                        on_value_change: move |quantity: String| {
                                            let current = draft();
                                            draft.set(current.map(|draft| Draft { quantity, ..draft }));
                                        },
                                    }
                                }
                                Field { invalid: has_error, class: "min-w-0 flex-1 gap-0",
                                    FieldLabel { class: "mb-1.5", "Price" }
                                    Input {
                                        inputmode: "decimal",
                                        class: "tabular-nums",
                                        value: shown.price.clone(),
                                        on_value_change: move |price: String| {
                                            let current = draft();
                                            draft.set(current.map(|draft| Draft { price, ..draft }));
                                        },
                                    }
                                }
                                Button { r#type: "submit", "Save order" }
                            }
                            if let Some(problem) = error() {
                                p { role: "alert", class: PROBLEM, "{problem}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Trading07() -> Element {
    let mut orders = use_signal(first_orders);
    let mut draft = use_signal(|| None::<Draft>);
    let mut spoken = use_signal(String::new);
    let working = working_count_of(&orders.read());
    let has_cancelled = working < orders.read().len();
    let change = move |next: OpenOrder| {
        let mut rows = orders.write();
        for order in rows.iter_mut() {
            if order.id == next.id {
                *order = next;
            }
        }
        let title = order_title_of(&next);
        let words = filled_words_of(&next);
        spoken.set(format!("{title}: {words}"));
    };
    rsx! {
        Panel {
            title: "Open orders",
            note: SIMULATED,
            class: "max-w-md",
            actions: rsx! {
                Badge { variant: BadgeVariant::Outline, class: "tabular-nums", {count_words_of(working)} }
            },
            if orders.read().is_empty() {
                div { class: EMPTY,
                    span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                        InboxIcon { class: "size-4" }
                    }
                    p { class: "text-[13px] font-medium", "No orders are waiting" }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| orders.set(first_orders()),
                        "Bring the orders back"
                    }
                }
            } else {
                ul { class: "flex flex-col px-1 pb-2",
                    for order in orders() {
                        OrderRow { key: "{order.id}", order, draft, on_change: change }
                    }
                }
            }
            AnimatedSize {
                if has_cancelled {
                    div { class: "px-4 pb-4",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "w-full",
                            onclick: move |_| {
                                draft.set(None);
                                orders.write().retain(|order| !order.is_cancelled);
                            },
                            "Clear cancelled orders"
                        }
                    }
                }
            }
            LiveRegion { message: spoken() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

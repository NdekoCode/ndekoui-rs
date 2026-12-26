use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{InboxIcon, PencilIcon, UndoIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use super::parts::panel::{Panel, SIMULATED};
use super::parts::ticket::{OrderKind, Side, price_from, quantity_from};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sparkline::figure_of;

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
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let Ok(element) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = element.focus();
}

#[component]
fn OrderRow(
    #[prop(into)] order: Signal<OpenOrder>,
    draft: RwSignal<Option<Draft>>,
    on_change: Callback<OpenOrder>,
) -> impl IntoView {
    let error = RwSignal::new(None::<String>);
    let edit_id = StoredValue::new(use_id());
    let focus_edit = move || edit_id.with_value(|id| focus_by_id(id));
    let id = order.get_untracked().id;
    let title = Signal::derive(move || order.with(order_title_of));
    let is_editing =
        Memo::new(move |_| draft.with(|draft| draft.as_ref().is_some_and(|draft| draft.id == id)));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let quantity = Signal::derive(move || {
        let current = draft.get();
        current.map(|draft| draft.quantity).unwrap_or_default()
    });
    let price = Signal::derive(move || {
        let current = draft.get();
        current.map(|draft| draft.price).unwrap_or_default()
    });
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let Some(current) = draft.get_untracked() else {
            return;
        };
        let order = order.get_untracked();
        let problem = problem_of(&current, &order);
        let is_ready = problem.is_none();
        error.set(problem);
        if is_ready {
            on_change.run(changed_by(order, &current));
            draft.set(None);
            focus_edit();
        }
    };
    let stop_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            error.set(None);
            draft.set(None);
            focus_edit();
        }
    };
    let toggle_edit = move |_: ev::MouseEvent| {
        error.set(None);
        if is_editing.get_untracked() {
            draft.set(None);
        } else {
            draft.set(Some(order.with_untracked(draft_of)));
        }
    };
    let cancel = move |_: ev::MouseEvent| {
        draft.set(None);
        let order = order.get_untracked();
        on_change.run(OpenOrder {
            is_cancelled: true,
            ..order
        });
    };
    let undo = move |_: ev::MouseEvent| {
        let order = order.get_untracked();
        on_change.run(OpenOrder {
            is_cancelled: false,
            ..order
        });
    };
    let change_quantity = move |quantity: String| {
        draft.update(|draft| {
            if let Some(draft) = draft {
                draft.quantity = quantity;
            }
        });
    };
    let change_price = move |price: String| {
        draft.update(|draft| {
            if let Some(draft) = draft {
                draft.price = price;
            }
        });
    };
    let edit_label = move || format!("Edit: {}", title.get());
    let cancel_label = move || format!("Cancel: {}", title.get());
    let expanded = move || is_editing.get().to_string();
    let actions = move || {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                on_click=toggle_edit
                attr:id=edit_id.get_value()
                attr:aria-label=edit_label
                attr:aria-expanded=expanded
            >
                <PencilIcon class="size-3.5" />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                on_click=cancel
                attr:aria-label=cancel_label
            >
                <XIcon class="size-3.5" />
            </Button>
        }
    };
    view! {
        <li class=ROW data-editing=move || is_editing.get().then_some("true")>
            <div class="flex items-center gap-3">
                <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                    <div class="flex items-baseline justify-between gap-2">
                        <span class=move || order.with(title_class_of)>{title}</span>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {move || order.with(order_terms_of)}
                        </span>
                    </div>
                    <div class="flex items-center gap-3">
                        <span aria-hidden="true" class=FILL_TRACK>
                            <span class=FILL style=move || order.with(fill_style_of)></span>
                        </span>
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {move || order.with(filled_words_of)}
                        </span>
                    </div>
                </div>
                <div class="flex shrink-0 items-center gap-0.5">
                    <Show when=move || order.get().is_cancelled fallback=actions>
                        <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=undo>
                            <UndoIcon class="size-3.5" />
                            "Undo"
                        </Button>
                    </Show>
                </div>
            </div>
            <AnimatedSize>
                <Show when=move || is_editing.get()>
                    <form
                        novalidate=true
                        on:submit=save
                        on:keydown=stop_on_escape
                        class="p-0.5 pt-3"
                    >
                        <div>
                            <div class="flex items-end gap-2">
                                <Field invalid=has_error class="min-w-0 flex-1 gap-0">
                                    <FieldLabel class="mb-1.5">"Shares"</FieldLabel>
                                    <Input
                                        attr:inputmode="numeric"
                                        class="tabular-nums"
                                        value=quantity
                                        on_value_change=change_quantity
                                    />
                                </Field>
                                <Field invalid=has_error class="min-w-0 flex-1 gap-0">
                                    <FieldLabel class="mb-1.5">"Price"</FieldLabel>
                                    <Input
                                        attr:inputmode="decimal"
                                        class="tabular-nums"
                                        value=price
                                        on_value_change=change_price
                                    />
                                </Field>
                                <Button r#type="submit">"Save order"</Button>
                            </div>
                            {move || {
                                error.get().map(|problem| {
                                    view! {
                                        <p role="alert" class=PROBLEM>
                                            {problem}
                                        </p>
                                    }
                                })
                            }}
                        </div>
                    </form>
                </Show>
            </AnimatedSize>
        </li>
    }
}

#[component]
pub fn Trading07() -> impl IntoView {
    let orders = RwSignal::new(first_orders());
    let draft = RwSignal::new(None::<Draft>);
    let spoken = RwSignal::new(String::new());
    let working = Memo::new(move |_| orders.with(|orders| working_count_of(orders)));
    let has_orders = move || orders.with(|orders| !orders.is_empty());
    let has_cancelled = move || working.get() < orders.with(Vec::len);
    let change = Callback::new(move |next: OpenOrder| {
        orders.update(|orders| {
            for order in orders.iter_mut() {
                if order.id == next.id {
                    *order = next;
                }
            }
        });
        let title = order_title_of(&next);
        let words = filled_words_of(&next);
        spoken.set(format!("{title}: {words}"));
    });
    let restore = move |_: ev::MouseEvent| orders.set(first_orders());
    let clear = move |_: ev::MouseEvent| {
        draft.set(None);
        orders.update(|orders| orders.retain(|order| !order.is_cancelled));
    };
    let order_of = move |first: OpenOrder| {
        Memo::new(move |last: Option<&OpenOrder>| {
            let kept = last.copied().unwrap_or(first);
            orders.with(|orders| {
                let found = orders.iter().find(|order| order.id == first.id);
                found.copied().unwrap_or(kept)
            })
        })
    };
    let empty = move || {
        view! {
            <div class=EMPTY>
                <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                    <InboxIcon class="size-4" />
                </span>
                <p class="text-[13px] font-medium">"No orders are waiting"</p>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=restore>
                    "Bring the orders back"
                </Button>
            </div>
        }
    };

    view! {
        <Panel
            title="Open orders"
            note=SIMULATED
            class="max-w-md"
            actions=move || {
                view! {
                    <Badge variant=BadgeVariant::Outline class="tabular-nums">
                        {move || count_words_of(working.get())}
                    </Badge>
                }
            }
        >
            <Show when=has_orders fallback=empty>
                <ul class="flex flex-col px-1 pb-2">
                    <For each=move || orders.get() key=|order| order.id let:order>
                        <OrderRow order=order_of(order) draft=draft on_change=change />
                    </For>
                </ul>
            </Show>
            <AnimatedSize>
                <Show when=has_cancelled>
                    <div class="px-4 pb-4">
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            class="w-full"
                            on_click=clear
                        >
                            "Clear cancelled orders"
                        </Button>
                    </div>
                </Show>
            </AnimatedSize>
            <LiveRegion message=spoken />
        </Panel>
    }
}

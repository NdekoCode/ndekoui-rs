use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, TagIcon, Trash2Icon, UndoIcon, UserRoundIcon, XIcon};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::checkbox::Checkbox;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::empty_state::EmptyState;

use self::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use self::parts::orders::{COLUMNS, ORDERS, OWNERS, Order, STATUSES, amount_text, total_of};

const BAR: &str = "surface-raised absolute inset-x-3 bottom-3 z-20 mx-auto flex w-fit max-w-[calc(100%-1.5rem)] flex-wrap items-center justify-center gap-1 rounded-xl p-1.5 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:transition-opacity";

const PICK: &str = "flex size-full cursor-pointer items-center justify-center";

#[derive(Clone, Debug, PartialEq)]
struct Notice {
    text: String,
    before: Vec<Order>,
}

#[derive(Clone, Debug, PartialEq)]
struct Board {
    orders: Vec<Order>,
    selected: Vec<u32>,
    anchor: Option<u32>,
    is_shift_held: bool,
    notice: Option<Notice>,
}

impl Board {
    fn new() -> Self {
        Self {
            orders: ORDERS[..8].to_vec(),
            selected: Vec::new(),
            anchor: None,
            is_shift_held: false,
            notice: None,
        }
    }

    fn is_selected(&self, id: u32) -> bool {
        self.selected.contains(&id)
    }

    fn is_all(&self) -> bool {
        let has_rows = !self.orders.is_empty();
        has_rows && self.selected.len() == self.orders.len()
    }

    fn is_some(&self) -> bool {
        let has_choice = !self.selected.is_empty();
        has_choice && !self.is_all()
    }

    fn place_of(&self, id: u32) -> Option<usize> {
        self.orders.iter().position(|order| order.id == id)
    }

    fn range_to(&self, id: u32) -> Vec<u32> {
        let from = self.anchor.and_then(|anchor| self.place_of(anchor));
        let Some((from, to)) = from.zip(self.place_of(id)) else {
            return vec![id];
        };
        let first = from.min(to);
        let last = from.max(to);
        let rows = self.orders[first..=last].iter();
        rows.map(|order| order.id).collect()
    }

    fn pick(&mut self, id: u32) {
        let is_selected = self.is_selected(id);
        let mut touched = vec![id];
        if self.is_shift_held {
            touched = self.range_to(id);
        }
        self.selected.retain(|kept| !touched.contains(kept));
        if !is_selected {
            self.selected.extend(touched);
        }
        self.anchor = Some(id);
    }

    fn pick_all(&mut self) {
        let is_all = self.is_all();
        self.selected.clear();
        if !is_all {
            let ids = self.orders.iter().map(|order| order.id);
            self.selected.extend(ids);
        }
    }

    fn clear(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }

    fn chosen(&self) -> Vec<Order> {
        let chosen = self
            .orders
            .iter()
            .filter(|order| self.is_selected(order.id));
        chosen.copied().collect()
    }

    fn change(&mut self, what: &str, edit: impl Fn(&mut Order)) {
        let before = self.orders.clone();
        let selected = self.selected.clone();
        for order in &mut self.orders {
            if selected.contains(&order.id) {
                edit(order);
            }
        }
        let count = count_of(selected.len(), "order", None);
        self.notice = Some(Notice {
            text: format!("{count} {what}"),
            before,
        });
    }

    fn delete(&mut self) {
        let before = self.orders.clone();
        let selected = std::mem::take(&mut self.selected);
        self.orders.retain(|order| !selected.contains(&order.id));
        let count = count_of(selected.len(), "order", None);
        self.notice = Some(Notice {
            text: format!("{count} deleted"),
            before,
        });
    }

    fn undo(&mut self) {
        if let Some(notice) = self.notice.take() {
            self.orders = notice.before;
        }
    }

    fn summary(&self) -> String {
        let chosen = self.chosen();
        if chosen.is_empty() {
            return count_of(self.orders.len(), "order", None);
        }
        let total = amount_text(total_of(&chosen));
        format!("{} selected, {total}", chosen.len())
    }
}

fn state_of(is_selected: bool) -> Option<&'static str> {
    is_selected.then_some("selected")
}

fn menu_class() -> String {
    button_variants(ButtonVariant::Ghost, ButtonSize::Sm)
}

fn row_view(order: Order, mut board: Signal<Board>) -> Element {
    let is_selected = board.read().is_selected(order.id);
    rsx! {
        tr {
            key: "{order.id}",
            "data-state": state_of(is_selected),
            aria_selected: "{is_selected}",
            class: cn(&[ROW, "select-none"]),
            onpointerdown: move |event: PointerEvent| {
                board.write().is_shift_held = event.modifiers().shift();
            },
            onclick: move |_| board.write().pick(order.id),
            td { class: cn(&[CELL, "w-10 pr-0"]),
                span { class: PICK, onclick: move |event: MouseEvent| event.stop_propagation(),
                    Checkbox {
                        checked: is_selected,
                        aria_label: "Select {order.customer}",
                        on_checked_change: move |_| board.write().pick(order.id),
                    }
                }
            }
            for column in COLUMNS {
                td { key: "{column.label()}", class: cn(&[CELL, column.align_class()]), {cell_view(order, column)} }
            }
        }
    }
}

#[component]
fn BulkBar(mut board: Signal<Board>) -> Element {
    let count = board.read().selected.len();
    rsx! {
        div { role: "toolbar", aria_label: "Actions on the selection", class: BAR,
            span { class: "px-2 text-xs font-medium tabular-nums", "{count} selected" }
            DropdownMenu {
                DropdownMenuTrigger { class: menu_class(),
                    TagIcon {}
                    "Status"
                    ChevronDownIcon {}
                }
                DropdownMenuContent {
                    for status in STATUSES {
                        DropdownMenuItem {
                            key: "{status.label()}",
                            onclick: move |_| {
                                let what = format!("set to {}", status.label().to_lowercase());
                                board.write().change(&what, |order| order.status = status);
                            },
                            "{status.label()}"
                        }
                    }
                }
            }
            DropdownMenu {
                DropdownMenuTrigger { class: menu_class(),
                    UserRoundIcon {}
                    "Owner"
                    ChevronDownIcon {}
                }
                DropdownMenuContent {
                    for owner in OWNERS {
                        DropdownMenuItem {
                            key: "{owner}",
                            onclick: move |_| {
                                let what = format!("given to {owner}");
                                board.write().change(&what, |order| order.owner = owner);
                            },
                            "{owner}"
                        }
                    }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                class: "text-destructive-ink",
                onclick: move |_| board.write().delete(),
                Trash2Icon {}
                "Delete"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Clear the selection",
                onclick: move |_| board.write().clear(),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn DataGrid03() -> Element {
    let mut board = use_signal(Board::new);
    let orders = board.read().orders.clone();
    let has_choice = !board.read().selected.is_empty();
    let notice = board.read().notice.clone();
    let press_key = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            board.write().clear();
        }
    };
    rsx! {
        section {
            aria_label: "Orders with bulk actions",
            class: cn(&[GRID_CARD, "relative max-w-4xl"]),
            onkeydown: press_key,
            div { class: TOOLBAR,
                h3 { class: "text-sm font-medium", "Orders" }
                p { role: "status", class: cn(&[HINT, "tabular-nums"]), {board.read().summary()} }
                if let Some(notice) = notice {
                    div { class: "ml-auto flex items-center gap-1",
                        span { role: "status", class: HINT, "{notice.text}" }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| board.write().undo(),
                            UndoIcon {}
                            "Undo"
                        }
                    }
                }
            }
            div { role: "group", tabindex: "0", aria_label: "Orders", class: "hairline-t border-border overflow-x-auto pb-14 focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
                table { class: "w-full min-w-3xl border-separate border-spacing-0",
                    thead {
                        tr {
                            th { scope: "col", class: cn(&[HEAD, "w-10 pr-0"]),
                                span { class: PICK,
                                    Checkbox {
                                        checked: board.read().is_all(),
                                        indeterminate: board.read().is_some(),
                                        disabled: orders.is_empty(),
                                        aria_label: "Select every order",
                                        on_checked_change: move |_| board.write().pick_all(),
                                    }
                                }
                            }
                            for column in COLUMNS {
                                th { key: "{column.label()}", scope: "col", class: cn(&[HEAD, column.align_class()]), "{column.label()}" }
                            }
                        }
                    }
                    tbody { {orders.iter().map(|order| row_view(*order, board))} }
                }
                if orders.is_empty() {
                    EmptyState {
                        title: "No orders left",
                        description: "Undo the last change to bring them back.",
                    }
                }
            }
            if has_choice {
                BulkBar { board }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

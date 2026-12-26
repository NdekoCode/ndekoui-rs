use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, TagIcon, Trash2Icon, UndoIcon, UserRoundIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::empty_state::EmptyState;

use super::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use super::parts::orders::{
    COLUMNS, Column, ORDERS, OWNERS, Order, STATUSES, amount_text, total_of,
};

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

fn data_cell(id: u32, column: Column, board: RwSignal<Board>) -> impl IntoView {
    let order = Memo::new(move |_| {
        board.with(|board| {
            let place = board.place_of(id)?;
            Some(board.orders[place])
        })
    });
    let content = move || order.get().map(|order| cell_view(order, column));
    view! { <td class=cn(&[CELL, column.align_class()])>{content}</td> }
}

fn row_view(order: Order, board: RwSignal<Board>) -> impl IntoView {
    let id = order.id;
    let is_selected = Signal::derive(move || board.with(|board| board.is_selected(id)));
    let hold_shift = move |event: ev::PointerEvent| {
        let is_held = event.shift_key();
        board.update(|board| board.is_shift_held = is_held);
    };
    let pick = move || board.update(|board| board.pick(id));
    let cells = COLUMNS
        .into_iter()
        .map(move |column| data_cell(id, column, board));
    view! {
        <tr
            data-state=move || state_of(is_selected.get())
            aria-selected=move || is_selected.get().to_string()
            class=cn(&[ROW, "select-none"])
            on:pointerdown=hold_shift
            on:click=move |_| pick()
        >
            <td class=cn(&[CELL, "w-10 pr-0"])>
                <span class=PICK on:click=move |event| event.stop_propagation()>
                    <Checkbox
                        checked=is_selected
                        attr:aria-label=format!("Select {}", order.customer)
                        on_checked_change=move |_: bool| pick()
                    />
                </span>
            </td>
            {cells.collect_view()}
        </tr>
    }
}

#[component]
fn BulkBar(board: RwSignal<Board>) -> impl IntoView {
    let count = move || board.with(|board| board.selected.len());
    let delete = move |_: ev::MouseEvent| board.update(Board::delete);
    let clear = move |_: ev::MouseEvent| board.update(Board::clear);
    let status_items = move || {
        let items = STATUSES.into_iter().map(move |status| {
            let set = move |_: ev::MouseEvent| {
                let what = format!("set to {}", status.label().to_lowercase());
                board.update(|board| board.change(&what, |order| order.status = status));
            };
            view! { <DropdownMenuItem on_click=set>{status.label()}</DropdownMenuItem> }
        });
        items.collect_view()
    };
    let owner_items = move || {
        let items = OWNERS.into_iter().map(move |owner| {
            let set = move |_: ev::MouseEvent| {
                let what = format!("given to {owner}");
                board.update(|board| board.change(&what, |order| order.owner = owner));
            };
            view! { <DropdownMenuItem on_click=set>{owner}</DropdownMenuItem> }
        });
        items.collect_view()
    };
    view! {
        <div role="toolbar" aria-label="Actions on the selection" class=BAR>
            <span class="px-2 text-xs font-medium tabular-nums">{count} " selected"</span>
            <DropdownMenu>
                <DropdownMenuTrigger class=menu_class()>
                    <TagIcon />
                    "Status"
                    <ChevronDownIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent>{status_items()}</DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger class=menu_class()>
                    <UserRoundIcon />
                    "Owner"
                    <ChevronDownIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent>{owner_items()}</DropdownMenuContent>
            </DropdownMenu>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                class="text-destructive-ink"
                on_click=delete
            >
                <Trash2Icon />
                "Delete"
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Clear the selection"
                on_click=clear
            >
                <XIcon />
            </Button>
        </div>
    }
}

#[component]
pub fn DataGrid03() -> impl IntoView {
    let board = RwSignal::new(Board::new());
    let orders = move || board.with(|board| board.orders.clone());
    let is_empty = Signal::derive(move || board.with(|board| board.orders.is_empty()));
    let is_all = Signal::derive(move || board.with(Board::is_all));
    let is_some = Signal::derive(move || board.with(Board::is_some));
    let has_choice = Memo::new(move |_| board.with(|board| !board.selected.is_empty()));
    let notice = Memo::new(move |_| {
        board.with(|board| board.notice.as_ref().map(|notice| notice.text.clone()))
    });
    let press_key = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            board.update(Board::clear);
        }
    };
    let undo = move |_: ev::MouseEvent| board.update(Board::undo);
    let heads = COLUMNS.into_iter().map(|column| {
        let classes = cn(&[HEAD, column.align_class()]);
        view! { <th scope="col" class=classes>{column.label()}</th> }
    });
    view! {
        <section
            aria-label="Orders with bulk actions"
            class=cn(&[GRID_CARD, "relative max-w-4xl"])
            on:keydown=press_key
        >
            <div class=TOOLBAR>
                <h3 class="text-sm font-medium">"Orders"</h3>
                <p role="status" class=cn(&[HINT, "tabular-nums"])>
                    {move || board.with(Board::summary)}
                </p>
                <Show when=move || notice.with(Option::is_some)>
                    <div class="ml-auto flex items-center gap-1">
                        <span role="status" class=HINT>
                            {move || notice.get()}
                        </span>
                        <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=undo>
                            <UndoIcon />
                            "Undo"
                        </Button>
                    </div>
                </Show>
            </div>
            <div role="group" tabindex="0" aria-label="Orders" class="hairline-t border-border overflow-x-auto pb-14 focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset">
                <table class="w-full min-w-3xl border-separate border-spacing-0">
                    <thead>
                        <tr>
                            <th scope="col" class=cn(&[HEAD, "w-10 pr-0"])>
                                <span class=PICK>
                                    <Checkbox
                                        checked=is_all
                                        indeterminate=is_some
                                        disabled=is_empty
                                        attr:aria-label="Select every order"
                                        on_checked_change=move |_: bool| {
                                            board.update(Board::pick_all);
                                        }
                                    />
                                </span>
                            </th>
                            {heads.collect_view()}
                        </tr>
                    </thead>
                    <tbody>
                        <For each=orders key=|order| order.id let:order>
                            {row_view(order, board)}
                        </For>
                    </tbody>
                </table>
                <Show when=move || is_empty.get()>
                    <EmptyState
                        title="No orders left"
                        description="Undo the last change to bring them back."
                    />
                </Show>
            </div>
            <Show when=move || has_choice.get()>
                <BulkBar board=board />
            </Show>
        </section>
    }
}

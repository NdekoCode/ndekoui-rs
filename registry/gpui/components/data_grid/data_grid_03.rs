use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::icons::{ChevronDownIcon, TagIcon, Trash2Icon, UndoIcon, UserRoundIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::empty_state::EmptyState;

use super::parts::cells::{
    cell_look, cell_view, grid_card_look, head_look, hint_look, row_look, toolbar_look,
};
use super::parts::orders::{COLUMNS, ORDERS, OWNERS, Order, STATUSES, amount_text, total_of};

fn bar_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_3()
        .right_3()
        .bottom_3()
        .z(20)
        .mx_auto()
        .flex()
        .w_fit()
        .max_w_calc(1.0, px(-24.0))
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(theme().radius_xl)
        .p_1p5()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(0.5)).opacity(0.0))
}

fn pick_look() -> Look {
    Look::new()
        .flex()
        .size_full()
        .cursor_pointer()
        .items_center()
        .justify_center()
}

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

fn menu_look() -> Look {
    button_variants(ButtonVariant::Ghost, ButtonSize::Sm)
}

fn row_view(order: Order, board: Signal<Board>) -> AnyElement {
    let is_selected = board.read().is_selected(order.id);
    html::table_row()
        .key(order.id.to_string())
        .look(cn([row_look(), Look::new().select_none()]))
        .aria_selected(is_selected)
        .on_pointer_down({
            let board = board.clone();
            move |event: PointerEvent| {
                board.write().is_shift_held = event.modifiers().shift;
            }
        })
        .on_click({
            let board = board.clone();
            let order = order.clone();
            move |_| board.write().pick(order.id)
        })
        .child(
            html::table_cell()
                .look(cn([cell_look(), Look::new().w_10().pr_0()]))
                .child(
                    html::tag()
                        .look(pick_look())
                        .on_click(move |_: ClickEvent| stop_propagation())
                        .child(
                            Checkbox::new()
                                .checked(is_selected)
                                .aria_label(format!("Select {}", order.customer))
                                .on_checked_change({
                                    let order = order.clone();
                                    move |_| board.write().pick(order.id)
                                }),
                        ),
                ),
        )
        .children(COLUMNS.into_iter().map(|column| {
            html::table_cell()
                .key(column.label())
                .look(cn([cell_look(), column.align_look()]))
                .child(cell_view(order, column))
        }))
        .into_any_element()
}

struct BulkBar {
    key: Key,
    board: Signal<Board>,
}

component!(BulkBar);

impl BulkBar {
    #[track_caller]
    pub fn new(board: Signal<Board>) -> Self {
        Self {
            key: Key::here(),
            board,
        }
    }
}

impl RenderOnce for BulkBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { board, .. } = self;

        let count = board.read().selected.len();
        div()
            .look(bar_look())
            .role(Role::Toolbar)
            .aria_label("Actions on the selection")
            .child(
                div()
                    .look(
                        Look::new()
                            .px_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(format!("{count} selected")),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(menu_look())
                            .child(TagIcon::new())
                            .child("Status")
                            .child(ChevronDownIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new().children(STATUSES.into_iter().map(|status| {
                            DropdownMenuItem::new()
                                .key(status.label())
                                .on_click({
                                    let board = board.clone();
                                    let status = status.clone();
                                    move |_| {
                                        let what =
                                            format!("set to {}", status.label().to_lowercase());
                                        board.write().change(&what, |order| order.status = status);
                                    }
                                })
                                .child(status.label())
                        })),
                    ),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(menu_look())
                            .child(UserRoundIcon::new())
                            .child("Owner")
                            .child(ChevronDownIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new().children(OWNERS.into_iter().map(|owner| {
                            DropdownMenuItem::new()
                                .key(owner)
                                .on_click({
                                    let board = board.clone();
                                    let owner = owner;
                                    move |_| {
                                        let what = format!("given to {owner}");
                                        board.write().change(&what, |order| order.owner = owner);
                                    }
                                })
                                .child(owner)
                        })),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().destructive_ink))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let board = board.clone();
                        move |_| board.write().delete()
                    })
                    .child(Trash2Icon::new())
                    .child("Delete"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Clear the selection")
                    .on_click(move |_| board.write().clear())
                    .child(XIcon::new()),
            )
    }
}

pub struct DataGrid03 {
    key: Key,
}

component!(DataGrid03);
ndekoui_gpui::default_new!(DataGrid03);

#[allow(dead_code)]
impl DataGrid03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let board = use_signal(window, cx, Board::new);
        let orders = board.read().orders.clone();
        let has_choice = !board.read().selected.is_empty();
        let notice = board.read().notice.clone();
        let press_key = {
            let board = board.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    board.write().clear();
                }
            }
        };
        html::tag()
            .look(cn([
                grid_card_look(),
                Look::new().relative().max_w(rems(56.0)),
            ]))
            .role(Role::Region)
            .aria_label("Orders with bulk actions")
            .on_key_down(press_key)
            .child(
                div()
                    .look(toolbar_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Orders"),
                    )
                    .child(
                        div()
                            .look(cn([hint_look(), Look::new().tabular()]))
                            .role(Role::Status)
                            .child(board.read().summary()),
                    )
                    .when_some(notice, |parent, notice| {
                        parent.child(
                            div()
                                .look(Look::new().ml_auto().flex().items_center().gap_1())
                                .child(
                                    div()
                                        .look(hint_look())
                                        .role(Role::Status)
                                        .child(notice.text.clone()),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let board = board.clone();
                                            move |_| board.write().undo()
                                        })
                                        .child(UndoIcon::new())
                                        .child("Undo"),
                                ),
                        )
                    }),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .overflow_x_scroll()
                            .pb(rems(3.5))
                            .focus_visible(|look| {
                                look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                            }),
                    )
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label("Orders")
                    .child(
                        html::table()
                            .look(Look::new().w_full().min_w(rems(48.0)))
                            .child(
                                html::table_part().child(
                                    html::table_row()
                                        .child(
                                            html::table_cell()
                                                .look(cn([head_look(), Look::new().w_10().pr_0()]))
                                                .child(
                                                    div().look(pick_look()).child(
                                                        Checkbox::new()
                                                            .checked(board.read().is_all())
                                                            .indeterminate(board.read().is_some())
                                                            .disabled(orders.is_empty())
                                                            .aria_label("Select every order")
                                                            .on_checked_change({
                                                                let board = board.clone();
                                                                move |_| board.write().pick_all()
                                                            }),
                                                    ),
                                                ),
                                        )
                                        .children(COLUMNS.into_iter().map(|column| {
                                            html::table_cell()
                                                .key(column.label())
                                                .look(cn([head_look(), column.align_look()]))
                                                .child(column.label())
                                        })),
                                ),
                            )
                            .child(
                                html::table_part()
                                    .children(orders.iter().map(|order| row_view(*order, board))),
                            ),
                    )
                    .when(orders.is_empty(), |parent| {
                        parent.child(
                            EmptyState::new()
                                .title("No orders left")
                                .description("Undo the last change to bring them back."),
                        )
                    }),
            )
            .when(has_choice, |parent| parent.child(BulkBar::new(board)))
    }
}

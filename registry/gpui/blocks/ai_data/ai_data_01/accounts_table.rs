use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowUpIcon, TextQuoteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::data::{Account, Health, OwnerId, owner_of, renewal_label_of, summary_of};
use super::session::{AccountsAction, AccountsState, Sort, SortColumn, SortDirection, owner_id_of};

const COLUMN_COUNT: &str = "9";

const WORD_MS: u32 = 45;

fn sort_button_look() -> Look {
    Look::new()
        .group("sort")
        .mx_neg_1p5()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn arrow_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
}

fn frame_wide_look() -> Look {
    Look::new()
        .sticky()
        .left_0()
        .using(|look, vars| look.w(vars.cqw(100.0)))
}

fn empty_frame_look() -> Look {
    Look::new()
        .sticky()
        .left_0()
        .using(|look, vars| look.w(vars.cqw(100.0)))
        .flex()
        .flex_col()
        .items_start()
        .gap_3()
        .p_4()
}

fn summary_note_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .my_1()
        .flex()
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_3()
        .py_2p5()
        .at_container(px(768.0), |look| look.pl(rems(3.25)))
}

fn health_variant_of(health: Health) -> BadgeVariant {
    match health {
        Health::Healthy => BadgeVariant::Success,
        Health::Watch => BadgeVariant::Warning,
        Health::Risk => BadgeVariant::Destructive,
    }
}

fn arrow_look_of(is_sorted: bool, direction: SortDirection) -> Look {
    if !is_sorted {
        return Look::new()
            .opacity(0.0)
            .group_hover("sort", |look| look.opacity(0.4))
            .group_focus_visible("sort", |look| look.opacity(0.4));
    }
    if direction == SortDirection::Asc {
        return Look::new().opacity(1.0);
    }
    Look::new().rotate(180.0).opacity(1.0)
}

fn head_look_of(is_figure: bool) -> Look {
    if is_figure {
        return Look::new().text_right();
    }
    Look::new()
}

fn order_look_of(is_figure: bool) -> Look {
    if is_figure {
        return Look::new().flex_row_reverse();
    }
    Look::new()
}

struct SortHead {
    key: Key,
    column: SortColumn,
    sort: Sort,
    pressed: Option<&'static str>,
    is_figure: bool,
    on_action: EventHandler<AccountsAction>,
}

component!(SortHead);

impl SortHead {
    #[track_caller]
    pub fn new(column: SortColumn, sort: Sort) -> Self {
        Self {
            key: Key::here(),
            column,
            sort,
            pressed: None,
            is_figure: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_figure(mut self, is_figure: bool) -> Self {
        self.is_figure = is_figure;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(AccountsAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for SortHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            column,
            sort,
            pressed,
            is_figure,
            on_action,
            ..
        } = self;

        let is_sorted = sort.column == column;
        let press_key = format!("sort-{}", column.key());
        let is_pressed = pressed == Some(press_key.as_str());
        let order_look = order_look_of(is_figure);
        let button_look = cn([sort_button_look(), order_look, pressed_quiet_of(is_pressed)]);
        let arrow_state = arrow_look_of(is_sorted, sort.direction);
        let own_arrow_look = cn([arrow_look(), arrow_state]);
        TableHead::new().look(head_look_of(is_figure)).child(
            html::button()
                .look(button_look)
                .on_click({
                    let column = column.clone();
                    move |_| on_action.call(AccountsAction::Sorted(column))
                })
                .child(column.label())
                .child(ArrowUpIcon::new().look(own_arrow_look)),
        )
    }
}

fn arrival_of(has_changed: bool) -> Look {
    if has_changed {
        return Look::new()
            .transition(Moves::COLORS | Moves::OPACITY, 300, Curve::Default)
            .starting(|look| look.opacity(0.0));
    }
    Look::new()
}

fn last_line_of(ends_the_list: bool) -> Look {
    if ends_the_list {
        return Look::new().border_0();
    }
    Look::new()
}

fn summary_line_of(has_line_under_summary: bool) -> Look {
    if has_line_under_summary {
        return Look::new().hairline_b().border_color(theme().border);
    }
    Look::new()
}

struct OwnerCell {
    key: Key,
    owner_id: OwnerId,
}

component!(OwnerCell);

impl OwnerCell {
    #[track_caller]
    pub fn new(owner_id: OwnerId) -> Self {
        Self {
            key: Key::here(),
            owner_id,
        }
    }
}

impl RenderOnce for OwnerCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { owner_id, .. } = self;

        let owner = owner_of(owner_id);
        Swap::new().swap_key(owner.key).content({
            let owner = owner.clone();
            move || {
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .whitespace_nowrap(),
                    )
                    .child(Avatar::new().look(Look::new().size_5()).seed(owner.name))
                    .child(
                        div()
                            .look(Look::new().at_container(px(1024.0), |look| look.hidden()))
                            .child(owner.first_name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(1024.0), |look| look.block()),
                            )
                            .child(owner.name),
                    )
            }
        })
    }
}

fn streaming_id_of(
    streaming_summary: Option<&'static str>,
    should_reduce_motion: bool,
) -> Option<&'static str> {
    if should_reduce_motion {
        return None;
    }
    streaming_summary
}

struct AccountRow {
    key: Key,
    account: &'static Account,
    owner_id: OwnerId,
    is_selected: bool,
    is_summary_open: bool,
    is_summary_written: bool,
    is_summary_streaming: bool,
    is_last: bool,
    has_changed: bool,
    pressed: Option<&'static str>,
    on_action: EventHandler<AccountsAction>,
}

roots!(AccountRow);

impl AccountRow {
    #[track_caller]
    pub fn new(account: &'static Account, owner_id: OwnerId) -> Self {
        Self {
            key: Key::here(),
            account,
            owner_id,
            is_selected: false,
            is_summary_open: false,
            is_summary_written: false,
            is_summary_streaming: false,
            is_last: false,
            has_changed: false,
            pressed: None,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_summary_open(mut self, is_summary_open: bool) -> Self {
        self.is_summary_open = is_summary_open;
        self
    }

    pub fn is_summary_written(mut self, is_summary_written: bool) -> Self {
        self.is_summary_written = is_summary_written;
        self
    }

    pub fn is_summary_streaming(mut self, is_summary_streaming: bool) -> Self {
        self.is_summary_streaming = is_summary_streaming;
        self
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }

    pub fn has_changed(mut self, has_changed: bool) -> Self {
        self.has_changed = has_changed;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(AccountsAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderRoots for AccountRow {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            account,
            owner_id,
            is_selected,
            is_summary_open,
            is_summary_written,
            is_summary_streaming,
            is_last,
            has_changed,
            pressed,
            on_action,
            ..
        } = self;

        let id = account.id;
        let summary_id = use_id(window, cx);
        let select_key = format!("select-{id}");
        let is_select_pressed = pressed == Some(select_key.as_str());
        let summarize_key = format!("summarize-{id}");
        let is_summarize_pressed = pressed == Some(summarize_key.as_str());
        let ends_the_list = is_last && !is_summary_open;
        let has_line_under_summary = is_summary_open && !is_last;
        let row_look = cn([
            Look::new().h_12(),
            arrival_of(has_changed),
            last_line_of(ends_the_list),
        ]);
        let summary_row_look = summary_line_of(has_line_under_summary);
        let select_look = cn([
            Look::new().transition(
                Moves::COLORS | Moves::SHADOW | Moves::MOVE,
                150,
                Curve::Default,
            ),
            pressed_quiet_of(is_select_pressed),
        ]);
        let summarize_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_summarize_pressed),
        ]);
        let summary_frame_look = cn([frame_wide_look(), Look::new().px_1()]);
        let summary_text = summary_of(account);
        let renewal = renewal_label_of(account.renewal);
        Roots::new()
            .child(
                TableRow::new()
                    .look(row_look)
                    .child(
                        TableCell::new().look(Look::new().py_0()).child(
                            Checkbox::new()
                                .look(select_look)
                                .checked(is_selected)
                                .aria_label(format!("Select {}", account.name))
                                .on_checked_change({
                                    let id = id;
                                    let on_action = on_action.clone();
                                    move |_: bool| on_action.call(AccountsAction::RowToggled(id))
                                }),
                        ),
                    )
                    .child(
                        TableCell::new()
                            .look(Look::new().w_full().max_w_0().py_0())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_2p5())
                                    .child(CompanyMark::new().seed(account.name))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(account.name),
                                    ),
                            ),
                    )
                    .child(
                        TableCell::new()
                            .look(Look::new().py_0().whitespace_nowrap())
                            .child(account.plan.label()),
                    )
                    .child(
                        TableCell::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .py_0()
                                    .whitespace_nowrap()
                                    .at_container(px(896.0), |look| look.block()),
                            )
                            .child(account.region.label()),
                    )
                    .child(
                        TableCell::new()
                            .look(Look::new().py_0().text_right().tabular())
                            .child(account.seats.to_string()),
                    )
                    .child(
                        TableCell::new()
                            .look(Look::new().py_0().whitespace_nowrap().tabular())
                            .child(renewal),
                    )
                    .child(
                        TableCell::new().look(Look::new().py_0()).child(
                            Badge::new()
                                .variant(health_variant_of(account.health))
                                .child(account.health.label()),
                        ),
                    )
                    .child(
                        TableCell::new()
                            .look(Look::new().py_0())
                            .child(OwnerCell::new(owner_id)),
                    )
                    .child(
                        TableCell::new().look(Look::new().py_0().pl_0()).child(
                            Button::new()
                                .look(summarize_look)
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .aria_label(format!("Summarize {}", account.name))
                                .aria_expanded(is_summary_open)
                                .on_click(move |_| {
                                    on_action.call(AccountsAction::SummaryToggled(id))
                                })
                                .child(TextQuoteIcon::new())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .at_container(px(768.0), |look| look.block()),
                                        )
                                        .child("Summarize"),
                                ),
                        ),
                    ),
            )
            .child(
                html::table_row().look(summary_row_look).child(
                    html::table_cell()
                        .look(Look::new().p_0())
                        .colspan(COLUMN_COUNT)
                        .child(div().look(summary_frame_look).child(
                            Fold::new().open(is_summary_open).id(summary_id).when(
                                is_summary_written,
                                |parent| {
                                    parent.child(
                                        div()
                                            .look(summary_note_look())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .max_w(rems(35.0))
                                                            .text_size(px(13.0))
                                                            .line_height(relative(1.625)),
                                                    )
                                                    .child(
                                                        StreamedInk::new()
                                                            .text(summary_text)
                                                            .is_streaming(is_summary_streaming)
                                                            .word_ms(WORD_MS),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Written from this row"),
                                            ),
                                    )
                                },
                            ),
                        )),
                ),
            )
    }
}

fn selected_on_page_of(rows: &[&'static Account], selected: &[&'static str]) -> usize {
    let on_page = rows.iter().filter(|account| selected.contains(&account.id));
    on_page.count()
}

fn is_page_selected_of(row_count: usize, selected_on_page: usize) -> bool {
    let has_rows = row_count > 0;
    let is_every_row = selected_on_page == row_count;
    has_rows && is_every_row
}

struct SelectPageBox {
    key: Key,
    rows: Vec<&'static Account>,
    selected: Vec<&'static str>,
    on_action: EventHandler<AccountsAction>,
}

component!(SelectPageBox);

impl SelectPageBox {
    #[track_caller]
    pub fn new(rows: Vec<&'static Account>, selected: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            rows,
            selected,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn on_action(mut self, on_action: impl Fn(AccountsAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for SelectPageBox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            rows,
            selected,
            on_action,
            ..
        } = self;

        let row_count = rows.len();
        let selected_on_page = selected_on_page_of(&rows, &selected);
        let is_page_selected = is_page_selected_of(row_count, selected_on_page);
        let has_some = selected_on_page > 0;
        let is_partly_selected = has_some && !is_page_selected;
        let is_disabled = row_count == 0;
        Checkbox::new()
            .data("select-page", true)
            .checked(is_page_selected)
            .indeterminate(is_partly_selected)
            .disabled(is_disabled)
            .aria_label("Select the accounts of this page")
            .on_checked_change(move |_: bool| on_action.call(AccountsAction::PageToggled))
    }
}

pub struct AccountsTable {
    key: Key,
    rows: Vec<&'static Account>,
    state: AccountsState,
    pressed: Option<&'static str>,
    on_action: EventHandler<AccountsAction>,
}

component!(AccountsTable);

#[allow(dead_code)]
impl AccountsTable {
    #[track_caller]
    pub fn new(rows: Vec<&'static Account>, state: AccountsState) -> Self {
        Self {
            key: Key::here(),
            rows,
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(AccountsAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for AccountsTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rows,
            state,
            pressed,
            on_action,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let streaming_id = streaming_id_of(state.streaming_summary, should_reduce_motion());
        let last_index = rows.len().checked_sub(1);
        let is_empty = rows.is_empty();
        let has_changed = state.revision > 0;
        let sort = state.sort;
        Table::new()
            .look(Look::new().min_w(rems(44.0)))
            .child(
                html::caption()
                    .look(Look::new().sr_only())
                    .child("Customer accounts"),
            )
            .child(
                TableHeader::new().child(
                    TableRow::new()
                        .look(Look::new().hover(|look| look.bg(transparent_black())))
                        .child(TableHead::new().child(
                            SelectPageBox::new(rows.clone(), state.selected.clone()).on_action({
                                let on_action = on_action.clone();
                                move |event| on_action.call(event)
                            }),
                        ))
                        .child(
                            SortHead::new(SortColumn::Name, sort)
                                .pressed(pressed)
                                .on_action({
                                    let on_action = on_action.clone();
                                    move |event| on_action.call(event)
                                }),
                        )
                        .child(
                            SortHead::new(SortColumn::Plan, sort)
                                .pressed(pressed)
                                .on_action({
                                    let on_action = on_action.clone();
                                    move |event| on_action.call(event)
                                }),
                        )
                        .child(
                            TableHead::new()
                                .look(
                                    Look::new()
                                        .hidden()
                                        .at_container(px(896.0), |look| look.block()),
                                )
                                .child("Region"),
                        )
                        .child(
                            SortHead::new(SortColumn::Seats, sort)
                                .pressed(pressed)
                                .is_figure(true)
                                .on_action({
                                    let on_action = on_action.clone();
                                    move |event| on_action.call(event)
                                }),
                        )
                        .child(
                            SortHead::new(SortColumn::Renewal, sort)
                                .pressed(pressed)
                                .on_action({
                                    let on_action = on_action.clone();
                                    move |event| on_action.call(event)
                                }),
                        )
                        .child(TableHead::new().child("Health"))
                        .child(TableHead::new().child("Owner"))
                        .child(
                            TableHead::new()
                                .look(Look::new().pl_0())
                                .child(div().look(Look::new().sr_only()).child("Summary")),
                        ),
                ),
            )
            .child(
                TableBody::new()
                    .children(rows.iter().enumerate().flat_map(|(index, account)| {
                        AccountRow::new(*account, owner_id_of(&state.owners, account))
                            .key(account.id)
                            .is_selected(state.selected.contains(&account.id))
                            .is_summary_open(state.open_summaries.contains(&account.id))
                            .is_summary_written(state.written_summaries.contains(&account.id))
                            .is_summary_streaming(streaming_id == Some(account.id))
                            .is_last(last_index == Some(index))
                            .has_changed(has_changed)
                            .pressed(pressed)
                            .on_action({
                                let on_action = on_action.clone();
                                move |event| on_action.call(event)
                            })
                            .roots(window, cx)
                    }))
                    .when(is_empty, |parent| {
                        parent.child(
                            TableRow::new()
                                .look(Look::new().hover(|look| look.bg(transparent_black())))
                                .child(
                                    TableCell::new()
                                        .look(Look::new().p_0())
                                        .colspan(COLUMN_COUNT)
                                        .child(
                                            div()
                                                .look(empty_frame_look())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child("No account matches these filters"),
                                                )
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Outline)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move |_| {
                                                            on_action.call(
                                                                AccountsAction::FiltersCleared,
                                                            )
                                                        })
                                                        .child("Remove the filters"),
                                                ),
                                        ),
                                ),
                        )
                    }),
            )
    }
}

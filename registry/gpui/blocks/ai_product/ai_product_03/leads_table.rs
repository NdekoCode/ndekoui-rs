use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowUpIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::cell_states::{LandedValue, ShimmerBar};
use super::data::{Lead, LeadStatus, owner_of};
use super::session::{
    Cell, Field, LeadsAction, LeadsState, Sort, SortColumn, SortDirection, is_landed,
};

const COLUMN_COUNT: u32 = 8;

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

fn status_variant_of(status: LeadStatus) -> BadgeVariant {
    match status {
        LeadStatus::New => BadgeVariant::Secondary,
        LeadStatus::Contacted => BadgeVariant::Info,
        LeadStatus::Qualified => BadgeVariant::Success,
    }
}

fn sort_label_of(column: SortColumn) -> &'static str {
    match column {
        SortColumn::Name => "Lead",
        SortColumn::Company => "Company",
        SortColumn::Status => "Status",
        SortColumn::Size => "Employees",
    }
}

fn sorted_direction_of(sort: Option<Sort>, column: SortColumn) -> Option<SortDirection> {
    let sort = sort?;
    if sort.column != column {
        return None;
    }
    Some(sort.direction)
}

fn arrow_look_of(direction: Option<SortDirection>) -> Look {
    match direction {
        None => Look::new()
            .opacity(0.0)
            .group_hover("sort", |look| look.opacity(0.4))
            .group_focus_visible("sort", |look| look.opacity(0.4)),
        Some(SortDirection::Asc) => Look::new().opacity(1.0),
        Some(SortDirection::Desc) => Look::new().rotate(180.0).opacity(1.0),
    }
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
    sort: Option<Sort>,
    is_figure: bool,
    on_sort: EventHandler<SortColumn>,
}

component!(SortHead);

impl SortHead {
    #[track_caller]
    pub fn new(column: SortColumn) -> Self {
        Self {
            key: Key::here(),
            column,
            sort: None,
            is_figure: false,
            on_sort: Callback::new(|_| {}),
        }
    }

    pub fn sort(mut self, sort: Option<Sort>) -> Self {
        self.sort = sort;
        self
    }

    pub fn is_figure(mut self, is_figure: bool) -> Self {
        self.is_figure = is_figure;
        self
    }

    pub fn on_sort(mut self, on_sort: impl Fn(SortColumn) + 'static) -> Self {
        self.on_sort = Callback::new(on_sort);
        self
    }
}

impl RenderOnce for SortHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            column,
            sort,
            is_figure,
            on_sort,
            ..
        } = self;

        let direction = sorted_direction_of(sort, column);
        let state_look = arrow_look_of(direction);
        let own_arrow_look = cn([arrow_look(), state_look]);
        let order_look = order_look_of(is_figure);
        let button_look = cn([sort_button_look(), order_look]);
        let label = sort_label_of(column);
        TableHead::new().look(head_look_of(is_figure)).child(
            html::button()
                .look(button_look)
                .on_click(move |_| on_sort.call(column))
                .child(label)
                .child(ArrowUpIcon::new().look(own_arrow_look)),
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellPhase {
    Empty,
    Fetching,
    Landed,
}

fn phase_of(state: &LeadsState, cell: Cell) -> CellPhase {
    if is_landed(state, cell) {
        return CellPhase::Landed;
    }
    if state.filling == Some(cell) {
        return CellPhase::Fetching;
    }
    CellPhase::Empty
}

struct EnrichedCell {
    key: Key,
    phase: CellPhase,
    is_landing: bool,
    is_active: bool,
    shimmer_look: Look,
    label: &'static str,
    look: Look,
    children: Vec<AnyElement>,
}

component!(EnrichedCell);

impl EnrichedCell {
    #[track_caller]
    pub fn new(phase: CellPhase) -> Self {
        Self {
            key: Key::here(),
            phase,
            is_landing: false,
            is_active: false,
            shimmer_look: Look::new(),
            label: "",
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn is_landing(mut self, is_landing: bool) -> Self {
        self.is_landing = is_landing;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn shimmer_look(mut self, shimmer_look: Look) -> Self {
        self.shimmer_look = shimmer_look;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for EnrichedCell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for EnrichedCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            phase,
            is_landing,
            is_active,
            shimmer_look,
            label,
            look,
            children,
            ..
        } = self;

        let looks = cn([Look::new().py_0(), look]);
        TableCell::new()
            .look(looks)
            .when(phase == CellPhase::Landed, |parent| {
                parent.child(LandedValue::new().is_landing(is_landing).children(children))
            })
            .when(phase == CellPhase::Fetching, |parent| {
                parent
                    .child(ShimmerBar::new().look(shimmer_look).is_active(is_active))
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("Fetching {label}")),
                    )
            })
            .when(phase == CellPhase::Empty, |parent| {
                parent
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground.opacity(0.6)))
                            .data("aria-hidden", true)
                            .child("-"),
                    )
                    .child(div().look(Look::new().sr_only()).child("Not enriched yet"))
            })
    }
}

fn flag_of(is_on: bool) -> &'static str {
    if is_on {
        return "true";
    }
    "false"
}

struct LeadRow {
    key: Key,
    lead: &'static Lead,
    state: LeadsState,
    is_active: bool,
    on_action: EventHandler<LeadsAction>,
}

component!(LeadRow);

impl LeadRow {
    #[track_caller]
    pub fn new(lead: &'static Lead, state: LeadsState) -> Self {
        Self {
            key: Key::here(),
            lead,
            state,
            is_active: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(LeadsAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for LeadRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lead,
            state,
            is_active,
            on_action,
            ..
        } = self;

        let owner = owner_of(lead.owner);
        let is_selected = state.selected.contains(&lead.id);
        let is_lit = state.lit_id == Some(lead.id);
        let email = Cell {
            id: lead.id,
            field: Field::Email,
        };
        let size = Cell {
            id: lead.id,
            field: Field::Size,
        };
        let email_phase = phase_of(&state, email);
        let size_phase = phase_of(&state, size);
        let is_email_landing = state.settling == Some(email);
        let is_size_landing = state.settling == Some(size);
        let status_variant = status_variant_of(lead.status);
        TableRow::new()
            .look(
                Look::new()
                    .h_12()
                    .when_data("lit=true", |look| look.bg(theme().info.opacity(0.1))),
            )
            .data("state=selected", is_selected)
            .data(format!("lit={}", flag_of(is_lit)), true)
            .child(
                TableCell::new().look(Look::new().py_0()).child(
                    Checkbox::new()
                        .look(Look::new().transition(
                            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
                            150,
                            Curve::Default,
                        ))
                        .checked(is_selected)
                        .aria_label(format!("Select {}", lead.name))
                        .on_checked_change({
                            let lead = lead.clone();
                            move |_: bool| on_action.call(LeadsAction::RowToggled(lead.id))
                        }),
                ),
            )
            .child(
                TableCell::new().look(Look::new().py_0()).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .whitespace_nowrap(),
                        )
                        .child(Avatar::new().look(Look::new().size_6()).seed(lead.name))
                        .child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child(lead.name),
                        ),
                ),
            )
            .child(
                TableCell::new().look(Look::new().py_0()).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .gap_2()
                                .whitespace_nowrap(),
                        )
                        .child(CompanyMark::new().seed(lead.company))
                        .child(lead.company),
                ),
            )
            .child(
                TableCell::new().look(Look::new().py_0()).child(
                    Badge::new()
                        .variant(status_variant)
                        .child(lead.status.label()),
                ),
            )
            .child(
                TableCell::new().look(Look::new().py_0()).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .gap_2()
                                .whitespace_nowrap(),
                        )
                        .child(Avatar::new().look(Look::new().size_5()).seed(owner.name))
                        .child(owner.first_name),
                ),
            )
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .py_0()
                            .whitespace_nowrap(),
                    )
                    .child(lead.city),
            )
            .child(
                EnrichedCell::new(email_phase)
                    .look(Look::new().min_w_56())
                    .is_landing(is_email_landing)
                    .is_active(is_active)
                    .shimmer_look(Look::new().w_40())
                    .label("the work email")
                    .child(
                        div()
                            .look(Look::new().whitespace_nowrap())
                            .child(lead.email),
                    ),
            )
            .child(
                EnrichedCell::new(size_phase)
                    .look(Look::new().text_right().tabular())
                    .is_landing(is_size_landing)
                    .is_active(is_active)
                    .shimmer_look(Look::new().ml_auto().w_8())
                    .label("the number of employees")
                    .child(lead.employees.to_string()),
            )
    }
}

fn selected_on_page_of(rows: &[&'static Lead], selected: &[&'static str]) -> usize {
    let on_page = rows.iter().filter(|lead| selected.contains(&lead.id));
    on_page.count()
}

fn is_page_selected_of(row_count: usize, selected_on_page: usize) -> bool {
    let has_rows = row_count > 0;
    let is_every_row = selected_on_page == row_count;
    has_rows && is_every_row
}

struct SelectPageBox {
    key: Key,
    rows: Vec<&'static Lead>,
    selected: Vec<&'static str>,
    on_action: EventHandler<LeadsAction>,
}

component!(SelectPageBox);

impl SelectPageBox {
    #[track_caller]
    pub fn new(rows: Vec<&'static Lead>, selected: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            rows,
            selected,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn on_action(mut self, on_action: impl Fn(LeadsAction) + 'static) -> Self {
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
            .aria_label("Select the leads of this page")
            .on_checked_change(move |_: bool| on_action.call(LeadsAction::PageToggled))
    }
}

pub struct LeadsTable {
    key: Key,
    rows: Vec<&'static Lead>,
    state: LeadsState,
    is_active: bool,
    on_action: EventHandler<LeadsAction>,
}

component!(LeadsTable);

#[allow(dead_code)]
impl LeadsTable {
    #[track_caller]
    pub fn new(rows: Vec<&'static Lead>, state: LeadsState) -> Self {
        Self {
            key: Key::here(),
            rows,
            state,
            is_active: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(LeadsAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for LeadsTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            rows,
            state,
            is_active,
            on_action,
            ..
        } = self;

        let is_empty = rows.is_empty();
        let sort = state.sort;
        let sort_by = {
            let on_action = on_action.clone();
            move |column: SortColumn| on_action.call(LeadsAction::Sorted(column))
        };
        Table::new()
            .look(Look::new().min_w(rems(56.0)))
            .child(html::caption().look(Look::new().sr_only()).child("Leads"))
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
                            SortHead::new(SortColumn::Name)
                                .sort(sort)
                                .on_sort(sort_by.clone()),
                        )
                        .child(
                            SortHead::new(SortColumn::Company)
                                .sort(sort)
                                .on_sort(sort_by.clone()),
                        )
                        .child(
                            SortHead::new(SortColumn::Status)
                                .sort(sort)
                                .on_sort(sort_by.clone()),
                        )
                        .child(TableHead::new().child("Owner"))
                        .child(TableHead::new().child("City"))
                        .child(TableHead::new().child("Work email"))
                        .child(
                            SortHead::new(SortColumn::Size)
                                .sort(sort)
                                .is_figure(true)
                                .on_sort(sort_by),
                        ),
                ),
            )
            .child(
                TableBody::new()
                    .children(rows.iter().map(|lead| {
                        LeadRow::new(*lead, state.clone())
                            .key(lead.id)
                            .is_active(is_active)
                            .on_action({
                                let on_action = on_action.clone();
                                move |event| on_action.call(event)
                            })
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
                                                        .child("No lead matches these filters"),
                                                )
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Outline)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move |_| {
                                                            on_action
                                                                .call(LeadsAction::FiltersCleared)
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

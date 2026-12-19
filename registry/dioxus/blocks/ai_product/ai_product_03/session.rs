use std::cmp::Ordering;

use crate::components::hooks::use_session::SessionStep;

use super::data::{AGENT, LEADS, Lead, LeadStatus, PASS_IDS, lead_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Email,
    Size,
}

/// One cell the agent fills: a lead's email or size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub id: &'static str,
    pub field: Field,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Company,
    Status,
    Size,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: SortColumn,
    pub direction: SortDirection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusFilter {
    All,
    Only(LeadStatus),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerFilter {
    All,
    Only(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeadsState {
    pub query: String,
    pub status: StatusFilter,
    pub owner: OwnerFilter,
    /// None keeps the order of the list.
    pub sort: Option<Sort>,
    pub page: usize,
    pub selected: Vec<&'static str>,
    pub lit_id: Option<&'static str>,
    pub filling: Option<Cell>,
    /// Cells that hold a value.
    pub landed: Vec<Cell>,
    pub settling: Option<Cell>,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LeadsAction {
    QueryTyped(String),
    StatusPicked(StatusFilter),
    OwnerPicked(OwnerFilter),
    Sorted(SortColumn),
    PageTurned(usize),
    RowToggled(&'static str),
    PageToggled,
    SelectionCleared,
    FiltersCleared,
    LeadStarted(&'static str),
    Fetching(Cell),
    Landed(Cell),
    LeadFinished(&'static str),
}

type Step = SessionStep<LeadsState, LeadsAction>;

pub const PAGE_SIZE: usize = 8;

pub const TOTAL: usize = LEADS.len();

pub fn initial() -> LeadsState {
    LeadsState {
        query: String::new(),
        status: StatusFilter::All,
        owner: OwnerFilter::All,
        sort: None,
        page: 0,
        selected: Vec::new(),
        lit_id: None,
        filling: None,
        landed: Vec::new(),
        settling: None,
        spoken: String::new(),
    }
}

pub fn is_landed(state: &LeadsState, cell: Cell) -> bool {
    state.landed.contains(&cell)
}

fn is_enriched(state: &LeadsState, lead: &Lead) -> bool {
    let email = Cell {
        id: lead.id,
        field: Field::Email,
    };
    let size = Cell {
        id: lead.id,
        field: Field::Size,
    };
    let has_email = is_landed(state, email);
    let has_size = is_landed(state, size);
    has_email && has_size
}

pub fn enriched_count_of(state: &LeadsState) -> usize {
    let enriched = LEADS.iter().filter(|lead| is_enriched(state, lead));
    enriched.count()
}

fn matches_query(lead: &Lead, query: &str) -> bool {
    let trimmed = query.trim();
    let wanted = trimmed.to_lowercase();
    if wanted.is_empty() {
        return true;
    }
    let text = format!("{} {} {}", lead.name, lead.company, lead.city);
    let haystack = text.to_lowercase();
    haystack.contains(&wanted)
}

fn matches_status(lead: &Lead, status: StatusFilter) -> bool {
    let StatusFilter::Only(wanted) = status else {
        return true;
    };
    lead.status == wanted
}

fn matches_owner(lead: &Lead, owner: OwnerFilter) -> bool {
    let OwnerFilter::Only(wanted) = owner else {
        return true;
    };
    lead.owner == wanted
}

fn fits(state: &LeadsState, lead: &Lead) -> bool {
    let fits_query = matches_query(lead, &state.query);
    let fits_status = matches_status(lead, state.status);
    let fits_owner = matches_owner(lead, state.owner);
    fits_query && fits_status && fits_owner
}

fn found_size_of(state: &LeadsState, lead: &Lead) -> Option<u32> {
    let cell = Cell {
        id: lead.id,
        field: Field::Size,
    };
    if is_landed(state, cell) {
        return Some(lead.employees);
    }
    None
}

fn directed(order: Ordering, direction: SortDirection) -> Ordering {
    if direction == SortDirection::Asc {
        return order;
    }
    order.reverse()
}

/// A size the agent has not found yet sorts after every size, in both
/// directions.
fn compare_sizes(direction: SortDirection, first: Option<u32>, second: Option<u32>) -> Ordering {
    match (first, second) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(first), Some(second)) => directed(first.cmp(&second), direction),
    }
}

fn text_order_of(column: SortColumn, first: &Lead, second: &Lead) -> Ordering {
    if column == SortColumn::Name {
        return first.name.cmp(second.name);
    }
    if column == SortColumn::Company {
        return first.company.cmp(second.company);
    }
    let first_order = first.status.order();
    let second_order = second.status.order();
    first_order.cmp(&second_order)
}

fn compare_leads(state: &LeadsState, sort: Sort, first: &Lead, second: &Lead) -> Ordering {
    if sort.column == SortColumn::Size {
        let first_size = found_size_of(state, first);
        let second_size = found_size_of(state, second);
        return compare_sizes(sort.direction, first_size, second_size);
    }
    let order = text_order_of(sort.column, first, second);
    directed(order, sort.direction)
}

/// The leads the filters keep, in the order of the sort. The sort is
/// stable, as the page's own sort is.
pub fn result_of(state: &LeadsState) -> Vec<&'static Lead> {
    let kept = LEADS.iter().filter(|lead| fits(state, lead));
    let mut kept: Vec<&'static Lead> = kept.collect();
    let Some(sort) = state.sort else {
        return kept;
    };
    kept.sort_by(|first, second| compare_leads(state, sort, first, second));
    kept
}

pub fn page_count_of(total: usize) -> usize {
    let pages = total.div_ceil(PAGE_SIZE);
    pages.max(1)
}

pub fn page_rows_of(rows: &[&'static Lead], page: usize) -> Vec<&'static Lead> {
    let start = page * PAGE_SIZE;
    let on_page = rows.iter().skip(start).take(PAGE_SIZE);
    on_page.copied().collect()
}

fn with_filters(
    state: &LeadsState,
    query: String,
    status: StatusFilter,
    owner: OwnerFilter,
) -> LeadsState {
    LeadsState {
        query,
        status,
        owner,
        page: 0,
        ..state.clone()
    }
}

fn next_sort_of(current: Option<Sort>, column: SortColumn) -> Option<Sort> {
    let ascending = Sort {
        column,
        direction: SortDirection::Asc,
    };
    let Some(current) = current else {
        return Some(ascending);
    };
    if current.column != column {
        return Some(ascending);
    }
    if current.direction == SortDirection::Asc {
        let descending = Sort {
            column,
            direction: SortDirection::Desc,
        };
        return Some(descending);
    }
    None
}

fn sorted(state: &LeadsState, column: SortColumn) -> LeadsState {
    let sort = next_sort_of(state.sort, column);
    LeadsState {
        sort,
        page: 0,
        ..state.clone()
    }
}

fn row_toggled(state: &LeadsState, id: &'static str) -> LeadsState {
    let is_selected = state.selected.contains(&id);
    let mut selected = state.selected.clone();
    if is_selected {
        selected.retain(|selected_id| *selected_id != id);
    } else {
        selected.push(id);
    }
    LeadsState {
        selected,
        ..state.clone()
    }
}

fn page_toggled(state: &LeadsState) -> LeadsState {
    let result = result_of(state);
    let rows = page_rows_of(&result, state.page);
    let ids: Vec<&'static str> = rows.iter().map(|lead| lead.id).collect();
    let is_all_selected = ids.iter().all(|id| state.selected.contains(id));
    let mut selected = state.selected.clone();
    if is_all_selected {
        selected.retain(|id| !ids.contains(id));
    } else {
        let added = ids.iter().filter(|id| !state.selected.contains(*id));
        selected.extend(added);
    }
    LeadsState {
        selected,
        ..state.clone()
    }
}

fn landed(state: &LeadsState, cell: Cell) -> LeadsState {
    let mut landed = state.landed.clone();
    landed.push(cell);
    LeadsState {
        filling: None,
        landed,
        settling: Some(cell),
        ..state.clone()
    }
}

fn lead_finished(state: &LeadsState, id: &'static str) -> LeadsState {
    let lead = lead_of(id);
    let name = lead.map_or(id, |lead| lead.name);
    let count = enriched_count_of(state);
    let spoken = format!("{} enriched {name}: {count} of {TOTAL} leads", AGENT.name);
    LeadsState {
        lit_id: None,
        spoken,
        ..state.clone()
    }
}

fn query_typed(state: &LeadsState, text: &str) -> LeadsState {
    let query = text.to_string();
    with_filters(state, query, state.status, state.owner)
}

fn status_picked(state: &LeadsState, status: StatusFilter) -> LeadsState {
    let query = state.query.clone();
    with_filters(state, query, status, state.owner)
}

fn owner_picked(state: &LeadsState, owner: OwnerFilter) -> LeadsState {
    let query = state.query.clone();
    with_filters(state, query, state.status, owner)
}

fn filters_cleared(state: &LeadsState) -> LeadsState {
    let query = String::new();
    with_filters(state, query, StatusFilter::All, OwnerFilter::All)
}

fn page_turned(state: &LeadsState, page: usize) -> LeadsState {
    LeadsState {
        page,
        ..state.clone()
    }
}

fn selection_cleared(state: &LeadsState) -> LeadsState {
    LeadsState {
        selected: Vec::new(),
        ..state.clone()
    }
}

fn lead_started(state: &LeadsState, id: &'static str) -> LeadsState {
    LeadsState {
        lit_id: Some(id),
        settling: None,
        ..state.clone()
    }
}

fn fetching(state: &LeadsState, cell: Cell) -> LeadsState {
    LeadsState {
        filling: Some(cell),
        ..state.clone()
    }
}

pub fn reducer(state: &LeadsState, action: &LeadsAction) -> LeadsState {
    match action {
        LeadsAction::QueryTyped(text) => query_typed(state, text),
        LeadsAction::StatusPicked(status) => status_picked(state, *status),
        LeadsAction::OwnerPicked(owner) => owner_picked(state, *owner),
        LeadsAction::Sorted(column) => sorted(state, *column),
        LeadsAction::PageTurned(page) => page_turned(state, *page),
        LeadsAction::RowToggled(id) => row_toggled(state, id),
        LeadsAction::PageToggled => page_toggled(state),
        LeadsAction::SelectionCleared => selection_cleared(state),
        LeadsAction::FiltersCleared => filters_cleared(state),
        LeadsAction::LeadStarted(id) => lead_started(state, id),
        LeadsAction::Fetching(cell) => fetching(state, *cell),
        LeadsAction::Landed(cell) => landed(state, *cell),
        LeadsAction::LeadFinished(id) => lead_finished(state, id),
    }
}

fn lead_steps(id: &'static str) -> Vec<Step> {
    let email = Cell {
        id,
        field: Field::Email,
    };
    let size = Cell {
        id,
        field: Field::Size,
    };
    vec![
        SessionStep::new(400.0, LeadsAction::LeadStarted(id)),
        SessionStep::new(250.0, LeadsAction::Fetching(email)),
        SessionStep::new(850.0, LeadsAction::Landed(email)),
        SessionStep::new(200.0, LeadsAction::Fetching(size)),
        SessionStep::new(700.0, LeadsAction::Landed(size)),
        SessionStep::new(350.0, LeadsAction::LeadFinished(id)),
    ]
}

/// The agent works on its own, so the pass goes on after a person takes
/// over the table.
pub fn script() -> Vec<Step> {
    let ids = PASS_IDS.into_iter();
    ids.flat_map(lead_steps).collect()
}

pub fn resting() -> LeadsState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    LeadsState {
        settling: None,
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 4800.0;

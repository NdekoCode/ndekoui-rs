use std::cmp::Ordering;

use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::ask::{
    ASK_EXAMPLE, ASK_FAILED_LINE, Filter, FilterKind, filters_of_question, matches_filter,
    merged_filters,
};
use super::data::{
    ACCOUNTS, Account, Health, OwnerId, account_of, owner_of, renews_this_quarter, summary_of,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewId {
    All,
    Risk,
    Renewing,
}

impl ViewId {
    /// The value of the view's tab.
    pub fn value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Risk => "risk",
            Self::Renewing => "renewing",
        }
    }
}

pub struct View {
    pub id: ViewId,
    pub label: &'static str,
}

pub static VIEWS: [View; 3] = [
    View {
        id: ViewId::All,
        label: "All",
    },
    View {
        id: ViewId::Risk,
        label: "At risk",
    },
    View {
        id: ViewId::Renewing,
        label: "Renewing",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Plan,
    Seats,
    Renewal,
}

impl SortColumn {
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Account",
            Self::Plan => "Plan",
            Self::Seats => "Seats",
            Self::Renewal => "Renewal",
        }
    }

    /// What the demonstration's presses call the column.
    pub fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Plan => "plan",
            Self::Seats => "seats",
            Self::Renewal => "renewal",
        }
    }

    /// A column of figures starts from the largest; names and dates start
    /// from the first.
    fn first_direction(self) -> SortDirection {
        match self {
            Self::Name => SortDirection::Asc,
            Self::Plan => SortDirection::Desc,
            Self::Seats => SortDirection::Desc,
            Self::Renewal => SortDirection::Asc,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

impl SortDirection {
    fn word(self) -> &'static str {
        match self {
            Self::Asc => "ascending",
            Self::Desc => "descending",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: SortColumn,
    pub direction: SortDirection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulkMode {
    Actions,
    Owners,
}

/// The owners a person assigned, by account. The others keep the owner of
/// the data.
pub type Owners = Vec<(&'static str, OwnerId)>;

pub const PAGE_SIZE: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct AccountsState {
    pub question: String,
    pub has_ask_failed: bool,
    pub filters: Vec<Filter>,
    pub view: ViewId,
    pub sort: Sort,
    pub page: usize,
    pub selected: Vec<&'static str>,
    pub bulk_mode: BulkMode,
    pub owners: Owners,
    pub open_summaries: Vec<&'static str>,
    /// A summary is written once: opened again, it is there at once.
    pub written_summaries: Vec<&'static str>,
    /// The summary whose words are arriving.
    pub streaming_summary: Option<&'static str>,
    /// Counts the changes of the rows on screen. Rows only fade in after
    /// the first one, never on load.
    pub revision: u32,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AccountsAction {
    QuestionTyped(String),
    Asked,
    FilterRemoved(FilterKind),
    FiltersCleared,
    ViewPicked(ViewId),
    Sorted(SortColumn),
    PageTurned(usize),
    RowToggled(&'static str),
    PageToggled,
    SelectionCleared,
    BulkModeSet(BulkMode),
    OwnerAssigned(OwnerId),
    Exported,
    SummaryToggled(&'static str),
}

type Step = SessionStep<AccountsState, AccountsAction>;

pub fn initial() -> AccountsState {
    AccountsState {
        question: String::new(),
        has_ask_failed: false,
        filters: Vec::new(),
        view: ViewId::All,
        sort: Sort {
            column: SortColumn::Name,
            direction: SortDirection::Asc,
        },
        page: 0,
        selected: Vec::new(),
        bulk_mode: BulkMode::Actions,
        owners: Vec::new(),
        open_summaries: Vec::new(),
        written_summaries: Vec::new(),
        streaming_summary: None,
        revision: 0,
        spoken: String::new(),
    }
}

pub fn owner_id_of(owners: &Owners, account: &Account) -> OwnerId {
    let assigned = owners.iter().find(|(id, _)| *id == account.id);
    assigned.map_or(account.owner, |(_, owner)| *owner)
}

fn is_in_view(account: &Account, view: ViewId) -> bool {
    match view {
        ViewId::Risk => account.health == Health::Risk,
        ViewId::Renewing => renews_this_quarter(account),
        ViewId::All => true,
    }
}

fn matches_every(account: &Account, filters: &[Filter]) -> bool {
    filters.iter().all(|filter| matches_filter(account, filter))
}

/// The accounts the filters keep, whatever the view. The tabs count from
/// them.
pub fn matching_of(filters: &[Filter]) -> Vec<&'static Account> {
    let accounts = ACCOUNTS.iter();
    accounts
        .filter(|account| matches_every(account, filters))
        .collect()
}

pub fn view_count_of(matching: &[&'static Account], view: ViewId) -> usize {
    let in_view = matching.iter().filter(|account| is_in_view(account, view));
    in_view.count()
}

fn order_of(first: &Account, second: &Account, column: SortColumn) -> Ordering {
    match column {
        SortColumn::Seats => first.seats.cmp(&second.seats),
        SortColumn::Plan => first.plan.rank().cmp(&second.plan.rank()),
        SortColumn::Renewal => first.renewal.cmp(second.renewal),
        SortColumn::Name => first.name.cmp(second.name),
    }
}

/// Two accounts level on the sorted column keep the order of their names,
/// whatever the direction.
fn compare_of(first: &Account, second: &Account, sort: Sort) -> Ordering {
    let order = order_of(first, second, sort.column);
    if order == Ordering::Equal {
        return first.name.cmp(second.name);
    }
    if sort.direction == SortDirection::Desc {
        return order.reverse();
    }
    order
}

pub fn result_of(filters: &[Filter], view: ViewId, sort: Sort) -> Vec<&'static Account> {
    let matching = matching_of(filters);
    let mut in_view: Vec<&'static Account> = matching
        .into_iter()
        .filter(|account| is_in_view(account, view))
        .collect();
    in_view.sort_by(|first, second| compare_of(first, second, sort));
    in_view
}

pub fn page_count_of(total: usize) -> usize {
    let pages = total.div_ceil(PAGE_SIZE);
    pages.max(1)
}

pub fn page_rows_of(result: &[&'static Account], page: usize) -> Vec<&'static Account> {
    let start = page * PAGE_SIZE;
    let rows = result.iter().skip(start).take(PAGE_SIZE);
    rows.copied().collect()
}

pub fn accounts_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "account";
    }
    "accounts"
}

fn count_line_of(count: usize) -> String {
    let word = accounts_word_of(count);
    format!("{count} {word}")
}

fn result_of_state(state: &AccountsState) -> Vec<&'static Account> {
    result_of(&state.filters, state.view, state.sort)
}

/// The bar shows its actions again once nothing is selected.
fn bulk_mode_for(selected: &[&'static str], mode: BulkMode) -> BulkMode {
    if selected.is_empty() {
        return BulkMode::Actions;
    }
    mode
}

/// The rows changed: the list starts again at its first page, and a
/// selected account that left the list leaves the selection, so a bulk
/// action never touches a row nobody can see.
fn with_new_result(state: AccountsState, spoken_of: impl Fn(usize) -> String) -> AccountsState {
    let result = result_of_state(&state);
    let visible_ids: Vec<&'static str> = result.iter().map(|account| account.id).collect();
    let kept = state.selected.iter().filter(|id| visible_ids.contains(id));
    let selected: Vec<&'static str> = kept.copied().collect();
    let bulk_mode = bulk_mode_for(&selected, state.bulk_mode);
    let revision = state.revision + 1;
    let spoken = spoken_of(result.len());
    AccountsState {
        page: 0,
        selected,
        bulk_mode,
        streaming_summary: None,
        revision,
        spoken,
        ..state
    }
}

fn match_line_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 account matches");
    }
    format!("{count} accounts match")
}

fn asked(state: &AccountsState) -> AccountsState {
    let Some(asked_filters) = filters_of_question(&state.question) else {
        return AccountsState {
            has_ask_failed: true,
            spoken: String::from(ASK_FAILED_LINE),
            ..state.clone()
        };
    };
    let filters = merged_filters(&state.filters, &asked_filters);
    let next = AccountsState {
        filters,
        question: String::new(),
        has_ask_failed: false,
        ..state.clone()
    };
    with_new_result(next, match_line_of)
}

fn filter_removed(state: &AccountsState, kind: FilterKind) -> AccountsState {
    let kept = state.filters.iter().filter(|filter| filter.kind() != kind);
    let filters = kept.cloned().collect();
    let next = AccountsState {
        filters,
        ..state.clone()
    };
    with_new_result(next, |count| {
        let line = count_line_of(count);
        format!("Filter removed, {line}")
    })
}

fn filters_cleared(state: &AccountsState) -> AccountsState {
    let next = AccountsState {
        filters: Vec::new(),
        has_ask_failed: false,
        ..state.clone()
    };
    with_new_result(next, |count| {
        let line = count_line_of(count);
        format!("No filter, {line}")
    })
}

fn view_label_of(id: ViewId) -> &'static str {
    let view = VIEWS.iter().find(|candidate| candidate.id == id);
    view.map_or("", |view| view.label)
}

fn view_picked(state: &AccountsState, view: ViewId) -> AccountsState {
    if state.view == view {
        return state.clone();
    }
    let label = view_label_of(view);
    let next = AccountsState {
        view,
        ..state.clone()
    };
    with_new_result(next, |count| {
        let line = count_line_of(count);
        format!("{label}, {line}")
    })
}

fn direction_after(sort: Sort, column: SortColumn) -> SortDirection {
    if sort.column != column {
        return column.first_direction();
    }
    if sort.direction == SortDirection::Asc {
        return SortDirection::Desc;
    }
    SortDirection::Asc
}

fn sorted(state: &AccountsState, column: SortColumn) -> AccountsState {
    let direction = direction_after(state.sort, column);
    let spoken = format!("Sorted by {}, {}", column.label(), direction.word());
    AccountsState {
        sort: Sort { column, direction },
        page: 0,
        streaming_summary: None,
        revision: state.revision + 1,
        spoken,
        ..state.clone()
    }
}

fn page_turned(state: &AccountsState, target: usize) -> AccountsState {
    let result = result_of_state(state);
    let page_count = page_count_of(result.len());
    let last_page = page_count - 1;
    let page = target.min(last_page);
    if page == state.page {
        return state.clone();
    }
    let page_number = page + 1;
    AccountsState {
        page,
        streaming_summary: None,
        revision: state.revision + 1,
        spoken: format!("Page {page_number} of {page_count}"),
        ..state.clone()
    }
}

fn selected_line_of(count: usize) -> String {
    if count == 0 {
        return String::from("Nothing selected");
    }
    format!("{count} selected")
}

fn with_selection(state: &AccountsState, selected: Vec<&'static str>) -> AccountsState {
    let bulk_mode = bulk_mode_for(&selected, state.bulk_mode);
    let spoken = selected_line_of(selected.len());
    AccountsState {
        selected,
        bulk_mode,
        spoken,
        ..state.clone()
    }
}

fn row_toggled(state: &AccountsState, id: &'static str) -> AccountsState {
    let is_selected = state.selected.contains(&id);
    if is_selected {
        let kept = state.selected.iter().filter(|candidate| **candidate != id);
        let selected = kept.copied().collect();
        return with_selection(state, selected);
    }
    let mut selected = state.selected.clone();
    selected.push(id);
    with_selection(state, selected)
}

/// The box of the header selects the rows of the page, or lets go of them
/// when they all are.
fn page_toggled(state: &AccountsState) -> AccountsState {
    let result = result_of_state(state);
    let rows = page_rows_of(&result, state.page);
    let page_ids: Vec<&'static str> = rows.iter().map(|account| account.id).collect();
    if page_ids.is_empty() {
        return state.clone();
    }
    let is_page_selected = page_ids.iter().all(|id| state.selected.contains(id));
    if is_page_selected {
        let kept = state.selected.iter().filter(|id| !page_ids.contains(id));
        let selected = kept.copied().collect();
        return with_selection(state, selected);
    }
    let missing = page_ids.iter().filter(|id| !state.selected.contains(id));
    let mut selected = state.selected.clone();
    selected.extend(missing);
    with_selection(state, selected)
}

fn owner_assigned(state: &AccountsState, owner: OwnerId) -> AccountsState {
    let count = state.selected.len();
    if count == 0 {
        return state.clone();
    }
    let mut owners = state.owners.clone();
    for id in &state.selected {
        owners.retain(|(assigned, _)| assigned != id);
        owners.push((*id, owner));
    }
    let line = count_line_of(count);
    let name = owner_of(owner).name;
    let spoken = format!("{line} assigned to {name}");
    AccountsState {
        owners,
        selected: Vec::new(),
        bulk_mode: BulkMode::Actions,
        spoken,
        ..state.clone()
    }
}

fn exported(state: &AccountsState) -> AccountsState {
    let line = count_line_of(state.selected.len());
    AccountsState {
        spoken: format!("{line} exported"),
        ..state.clone()
    }
}

fn summary_toggled(state: &AccountsState, id: &'static str) -> AccountsState {
    let is_open = state.open_summaries.contains(&id);
    if is_open {
        let kept = state
            .open_summaries
            .iter()
            .filter(|candidate| **candidate != id);
        let open_summaries = kept.copied().collect();
        return AccountsState {
            open_summaries,
            streaming_summary: None,
            spoken: String::new(),
            ..state.clone()
        };
    }
    let account = account_of(id);
    let mut open_summaries = state.open_summaries.clone();
    open_summaries.push(id);
    let summary = summary_of(account);
    let spoken = format!("{}: {summary}", account.name);
    let is_written = state.written_summaries.contains(&id);
    if is_written {
        return AccountsState {
            open_summaries,
            streaming_summary: None,
            spoken,
            ..state.clone()
        };
    }
    let mut written_summaries = state.written_summaries.clone();
    written_summaries.push(id);
    AccountsState {
        open_summaries,
        written_summaries,
        streaming_summary: Some(id),
        spoken,
        ..state.clone()
    }
}

fn question_typed(state: &AccountsState, text: &str) -> AccountsState {
    AccountsState {
        question: text.to_string(),
        has_ask_failed: false,
        ..state.clone()
    }
}

fn bulk_mode_set(state: &AccountsState, mode: BulkMode) -> AccountsState {
    let bulk_mode = bulk_mode_for(&state.selected, mode);
    AccountsState {
        bulk_mode,
        ..state.clone()
    }
}

pub fn reducer(state: &AccountsState, action: &AccountsAction) -> AccountsState {
    match action {
        AccountsAction::QuestionTyped(text) => question_typed(state, text),
        AccountsAction::Asked => asked(state),
        AccountsAction::FilterRemoved(kind) => filter_removed(state, *kind),
        AccountsAction::FiltersCleared => filters_cleared(state),
        AccountsAction::ViewPicked(view) => view_picked(state, *view),
        AccountsAction::Sorted(column) => sorted(state, *column),
        AccountsAction::PageTurned(page) => page_turned(state, *page),
        AccountsAction::RowToggled(id) => row_toggled(state, id),
        AccountsAction::PageToggled => page_toggled(state),
        AccountsAction::SelectionCleared => with_selection(state, Vec::new()),
        AccountsAction::BulkModeSet(mode) => bulk_mode_set(state, *mode),
        AccountsAction::OwnerAssigned(owner) => owner_assigned(state, *owner),
        AccountsAction::Exported => exported(state),
        AccountsAction::SummaryToggled(id) => summary_toggled(state, id),
    }
}

const KEY_MS: u64 = 45;

fn typing_step(index: usize, typed: String, start_after: u64) -> Step {
    let after = key_delay_of(index, start_after, KEY_MS) as f64;
    SessionStep::new(after, AccountsAction::QuestionTyped(typed)).by(StepBy::Demo)
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let numbered = prefixes.into_iter().enumerate();
    numbered
        .map(|(index, typed)| typing_step(index, typed, start_after))
        .collect()
}

/// The two enterprise accounts of Europe that renew this quarter, and the
/// one summarised at the end.
const FIRST_ROW: &str = "greyfriars-bank";

const SECOND_ROW: &str = "halden-works";

fn demo_step(after: f64, press: &'static str, action: AccountsAction) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(press)
}

/// A person does everything here, so every step is the demonstration's: a
/// question becomes three chips, one is taken off, the two accounts that
/// renew this quarter get a new owner, then the largest one is summarised.
pub fn script() -> Vec<Step> {
    let steps = vec![
        demo_step(500.0, "ask", AccountsAction::Asked),
        demo_step(
            1900.0,
            "chip-seatsOver",
            AccountsAction::FilterRemoved(FilterKind::SeatsOver),
        ),
        demo_step(
            1700.0,
            "view-renewing",
            AccountsAction::ViewPicked(ViewId::Renewing),
        ),
        demo_step(
            1400.0,
            "select-greyfriars-bank",
            AccountsAction::RowToggled(FIRST_ROW),
        ),
        demo_step(
            650.0,
            "select-halden-works",
            AccountsAction::RowToggled(SECOND_ROW),
        ),
        demo_step(
            1300.0,
            "assign",
            AccountsAction::BulkModeSet(BulkMode::Owners),
        ),
        demo_step(
            1100.0,
            "owner-priya",
            AccountsAction::OwnerAssigned(OwnerId::Priya),
        ),
        demo_step(1600.0, "view-all", AccountsAction::ViewPicked(ViewId::All)),
        demo_step(
            1400.0,
            "sort-seats",
            AccountsAction::Sorted(SortColumn::Seats),
        ),
        demo_step(
            1500.0,
            "summarize-greyfriars-bank",
            AccountsAction::SummaryToggled(FIRST_ROW),
        ),
    ];
    [typing_steps(ASK_EXAMPLE, 1200), steps].concat()
}

/// Under reduced motion the table rests where the script ends: two chips,
/// the five accounts sorted by seats, two of them with their new owner, and
/// the summary of the first one written out.
pub fn resting() -> AccountsState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    AccountsState {
        streaming_summary: None,
        spoken: String::new(),
        ..state
    }
}

/// The summary takes about two seconds to arrive, then the table is left
/// to read.
pub const LOOP_AFTER_MS: f64 = 5600.0;

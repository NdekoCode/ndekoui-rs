use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon, CircleAlertIcon,
    CircleXIcon, Columns3Icon, EllipsisIcon, FilterIcon, ListFilterIcon, PlusIcon, TrashIcon,
};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::checkbox::Checkbox;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuLabel, DropdownMenuSeparator,
    DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::label::Label;
use crate::components::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use self::parts::account_table::{AccountHead, CARD, SelectHead, field_of, head_class_of};
use self::parts::accounts::{
    ACCOUNT_COLUMNS, Account, AccountColumn, INITIAL_SORTING, Status, TEXT_CELL, all_accounts,
    next_sorting, page_count_of, page_of, range_of, resized_page_index, row_state_of,
    sorted_accounts, status_text, toggled,
};

const FIRST_PAGE_SIZE: usize = 10;

struct PageSize {
    value: usize,
    label: &'static str,
}

const PAGE_SIZES: [PageSize; 4] = [
    PageSize {
        value: 5,
        label: "5",
    },
    PageSize {
        value: 10,
        label: "10",
    },
    PageSize {
        value: 25,
        label: "25",
    },
    PageSize {
        value: 50,
        label: "50",
    },
];

const STATUSES: [Status; 3] = [Status::Active, Status::Inactive, Status::Pending];

/// The columns the view menu shows or hides; the name, the selection and
/// the actions always show.
const HIDEABLE_COLUMNS: [AccountColumn; 4] = [
    AccountColumn::Email,
    AccountColumn::Location,
    AccountColumn::Status,
    AccountColumn::Balance,
];

/// The columns outside `ACCOUNT_COLUMNS`: the selection and the actions.
const EDGE_COLUMN_COUNT: usize = 2;

/// The width of the actions column.
const ACTIONS_WIDTH: &str = "width:56px";

/// The cells sit closer on the last column, whose button fills them.
const LAST_CELL: &str = "last:py-0";

const COUNT_BADGE: &str = "keycap-3d text-muted-foreground -me-1 inline-flex h-5 min-w-5 items-center justify-center overflow-hidden rounded-[5px] px-1 text-[11px] font-medium tabular-nums";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

/// Motion's ease for a transition that gives only a duration.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const PRESENCE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.9),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.9),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: Transition::tween(0.18, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.12, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

const PRESENCE_FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: Transition::tween(0.18, EASE_OUT),
    delay: 0.0,
    exit_transition: Transition::tween(0.12, EASE_OUT),
    exit_delay: 0.0,
};

/// Deletes the account with the given id, for the row menus.
#[derive(Clone, Copy)]
struct DeleteAccount(Callback<&'static str>);

fn presence_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PRESENCE_FADE_VARIANTS;
    }
    PRESENCE_VARIANTS
}

fn account_count_label(count: usize) -> String {
    if count == 1 {
        return "1 account".to_string();
    }
    format!("{count} accounts")
}

/// The count the delete button keeps while it leaves, once nothing is
/// selected any more.
fn kept_count(previous: usize, count: usize) -> usize {
    if count > 0 {
        return count;
    }
    previous
}

fn matches_name_or_email(account: &Account, term: &str) -> bool {
    let content = format!("{} {}", account.name, account.email);
    let searchable_content = content.to_lowercase();
    let search_term = term.to_lowercase();
    searchable_content.contains(&search_term)
}

fn matches_statuses(account: &Account, statuses: &[Status]) -> bool {
    if statuses.is_empty() {
        return true;
    }
    statuses.contains(&account.status)
}

fn matches_filters(account: &Account, term: &str, statuses: &[Status]) -> bool {
    let matches_term = matches_name_or_email(account, term);
    let matches_status = matches_statuses(account, statuses);
    matches_term && matches_status
}

fn filtered_accounts(
    accounts: &[&'static Account],
    term: &str,
    statuses: &[Status],
) -> Vec<&'static Account> {
    let matching = accounts
        .iter()
        .filter(|account| matches_filters(account, term, statuses));
    matching.copied().collect()
}

/// How many accounts have `status`, whatever the filters.
fn status_count_of(accounts: &[&'static Account], status: Status) -> usize {
    let with_status = accounts.iter().filter(|account| account.status == status);
    with_status.count()
}

/// Adds `status` to the chosen ones, or takes it out.
fn toggled_status(statuses: &[Status], status: Status, is_in: bool) -> Vec<Status> {
    let others = statuses.iter().copied().filter(|entry| *entry != status);
    let mut next = others.collect::<Vec<Status>>();
    if is_in {
        next.push(status);
    }
    next
}

/// Hides `column`, or shows it again.
fn with_visibility(
    hidden: &[AccountColumn],
    column: AccountColumn,
    is_visible: bool,
) -> Vec<AccountColumn> {
    let others = hidden.iter().copied().filter(|entry| *entry != column);
    let mut next = others.collect::<Vec<AccountColumn>>();
    if !is_visible {
        next.push(column);
    }
    next
}

fn shown_columns(hidden: &[AccountColumn]) -> Vec<AccountColumn> {
    let shown = ACCOUNT_COLUMNS
        .iter()
        .filter(|column| !hidden.contains(column));
    shown.copied().collect()
}

fn cell_class_of(align: &str) -> String {
    cn(&[LAST_CELL, align])
}

/// The label the trigger shows for one row's value.
fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `PAGE_SIZES`.
fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
}

/// The keys of a menu item's shortcut.
#[component]
fn Shortcut(keys: &'static [&'static str]) -> Element {
    rsx! {
        DropdownMenuShortcut {
            KbdGroup {
                for key in keys.iter().copied() {
                    Kbd { key: "{key}", "{key}" }
                }
            }
        }
    }
}

/// The menu of one row's actions; its last item deletes the account.
#[component]
fn RowActions(account: &'static Account) -> Element {
    let delete_account = try_use_context::<DeleteAccount>();
    let delete = move |_| {
        let Some(DeleteAccount(delete_account)) = delete_account else {
            return;
        };
        delete_account.call(account.id);
    };
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "text-muted-foreground hover:text-foreground",
    ]);
    let edit_keys = &["⌘", "E"];
    let duplicate_keys = &["⌘", "D"];
    let archive_keys = &["⌘", "A"];
    let delete_keys = &["⌘", "⌫"];
    rsx! {
        div { class: "flex justify-end",
            DropdownMenu {
                DropdownMenuTrigger {
                    class: trigger_class,
                    aria_label: "Actions for {account.name}",
                    EllipsisIcon {}
                }
                DropdownMenuContent { align: Align::End,
                    DropdownMenuGroup {
                        DropdownMenuItem {
                            "Edit"
                            Shortcut { keys: edit_keys }
                        }
                        DropdownMenuItem {
                            "Duplicate"
                            Shortcut { keys: duplicate_keys }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup {
                        DropdownMenuItem {
                            "Archive"
                            Shortcut { keys: archive_keys }
                        }
                        DropdownMenuSub {
                            DropdownMenuSubTrigger { "More" }
                            DropdownMenuSubContent {
                                DropdownMenuItem { "Move to project" }
                                DropdownMenuItem { "Move to folder" }
                                DropdownMenuSeparator {}
                                DropdownMenuItem { "Advanced options" }
                            }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup {
                        DropdownMenuItem { "Share" }
                        DropdownMenuItem { "Add to favorites" }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        onclick: delete,
                        "Delete"
                        Shortcut { keys: delete_keys }
                    }
                }
            }
        }
    }
}

/// The field that filters the rows by name or email, with a clear button
/// while it holds text.
#[component]
fn NameFilter(value: String, on_change: EventHandler<String>) -> Element {
    let id = use_id();
    let mut input_ref = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = presence_variants_of(should_reduce_motion());
    let has_value = !value.is_empty();
    let presence = use_presence(has_value, variants);
    let clear = move |_| {
        on_change.call(String::new());
        if let Some(element) = input_ref() {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    };
    rsx! {
        div { class: "relative",
            Input {
                id: "{id}",
                onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
                r#type: "search",
                class: "peer min-w-60 ps-8 pe-8",
                value,
                on_value_change: move |text: String| on_change.call(text),
                placeholder: "Filter by name or email",
                aria_label: "Filter by name or email",
            }
            span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 peer-disabled:opacity-50",
                ListFilterIcon { class: "size-4" }
            }
            if presence.is_mounted() {
                span {
                    class: "absolute inset-y-0 end-0.5 flex items-center",
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        onclick: clear,
                        aria_label: "Clear filter",
                        class: "text-muted-foreground hover:text-foreground",
                        CircleXIcon {}
                    }
                }
            }
        }
    }
}

/// The popover that filters the rows by status, the number of chosen
/// statuses on its trigger.
#[component]
fn StatusFilter(
    chosen: Vec<Status>,
    accounts: Vec<&'static Account>,
    on_change: EventHandler<Vec<Status>>,
) -> Element {
    let id = use_id();
    let chosen_count = chosen.len();
    let has_selection = chosen_count > 0;
    let count_value = chosen_count as f64;
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        Popover {
            PopoverTrigger { class: trigger_class,
                FilterIcon { class: "-ms-1 opacity-60" }
                "Status"
                if has_selection {
                    span { class: COUNT_BADGE,
                        MotionNumber { value: count_value, class: "text-foreground" }
                    }
                }
            }
            PopoverContent { align: Align::Start, class: "w-auto min-w-40 p-3",
                div { class: "flex flex-col gap-3",
                    span { class: "text-muted-foreground text-xs font-medium", "Filter by status" }
                    for status in STATUSES {
                        StatusOption {
                            key: "{status_text(status)}",
                            base_id: id.clone(),
                            status,
                            is_checked: chosen.contains(&status),
                            count: status_count_of(&accounts, status),
                            chosen: chosen.clone(),
                            on_change,
                        }
                    }
                }
            }
        }
    }
}

/// One status of the status filter, with how many accounts have it.
#[component]
fn StatusOption(
    base_id: String,
    status: Status,
    is_checked: bool,
    count: usize,
    chosen: Vec<Status>,
    on_change: EventHandler<Vec<Status>>,
) -> Element {
    let text = status_text(status);
    let checkbox_id = format!("{base_id}-{text}");
    let change = move |checked: bool| {
        let next = toggled_status(&chosen, status, checked);
        on_change.call(next);
    };
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox {
                id: checkbox_id.clone(),
                checked: is_checked,
                on_checked_change: change,
            }
            Label {
                r#for: "{checkbox_id}",
                class: "flex grow justify-between gap-4 font-normal",
                "{text}"
                span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
            }
        }
    }
}

/// The menu that shows or hides the columns.
#[component]
fn ColumnToggles(mut hidden: Signal<Vec<AccountColumn>>) -> Element {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let hidden_now = hidden();
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class,
                Columns3Icon { class: "-ms-1 opacity-60" }
                "View"
            }
            DropdownMenuContent { align: Align::End,
                DropdownMenuLabel { "Columns" }
                for column in HIDEABLE_COLUMNS {
                    DropdownMenuCheckboxItem {
                        key: "{column.label()}",
                        checked: !hidden_now.contains(&column),
                        on_checked_change: move |checked: bool| {
                            hidden.with_mut(|hidden| *hidden = with_visibility(hidden, column, checked));
                        },
                        {column.label()}
                    }
                }
            }
        }
    }
}

/// The button that deletes the selected accounts once its dialog confirms.
#[component]
fn DeleteSelected(count: usize, on_confirm: EventHandler<()>) -> Element {
    let accounts = account_count_label(count);
    let count_value = count as f64;
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        AlertDialog {
            AlertDialogTrigger { class: trigger_class,
                TrashIcon { class: "-ms-1 opacity-60" }
                "Delete"
                span { class: COUNT_BADGE,
                    MotionNumber { value: count_value, class: "text-foreground" }
                }
            }
            AlertDialogContent {
                div { class: "flex flex-col gap-3 max-sm:items-center sm:flex-row sm:gap-4",
                    span {
                        aria_hidden: "true",
                        class: "keycap-3d text-destructive-ink flex size-10 shrink-0 items-center justify-center rounded-full",
                        CircleAlertIcon { class: "size-4" }
                    }
                    AlertDialogHeader {
                        AlertDialogTitle { "Delete {accounts}?" }
                        AlertDialogDescription {
                            "The selected {accounts} and their history are removed for the whole team. This cannot be undone."
                        }
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Cancel" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        onclick: move |_| on_confirm.call(()),
                        "Delete {accounts}"
                    }
                }
            }
        }
    }
}

/// One account of the page, with its selection checkbox and its menu.
#[component]
fn AccountRow(
    account: &'static Account,
    mut selected: Signal<Vec<&'static str>>,
    shown: Vec<AccountColumn>,
) -> Element {
    let is_selected = selected().contains(&account.id);
    let toggle = move |checked: bool| {
        selected.with_mut(|ids| *ids = toggled(ids, account.id, checked));
    };
    let text_cell = cell_class_of(TEXT_CELL);
    rsx! {
        TableRow { "data-state": row_state_of(is_selected),
            TableCell { class: text_cell.clone(),
                Checkbox {
                    checked: is_selected,
                    on_checked_change: toggle,
                    aria_label: "Select {account.name}",
                }
            }
            for column in shown {
                TableCell {
                    key: "{column.label()}",
                    class: cell_class_of(column.align_class()),
                    {field_of(account, column)}
                }
            }
            TableCell { class: text_cell,
                RowActions { account }
            }
        }
    }
}

/// A complete accounts table: a name and email search, a status filter,
/// column toggles, row menus, a bulk delete behind a confirmation, and
/// pages with a rows per page select.
#[component]
pub fn Table20() -> Element {
    let page_size_id = use_id();
    let mut accounts = use_signal(all_accounts);
    let mut sorting = use_signal(|| INITIAL_SORTING);
    let mut name_filter = use_signal(String::new);
    let mut status_filter: Signal<Vec<Status>> = use_signal(Vec::new);
    let hidden_columns: Signal<Vec<AccountColumn>> = use_signal(Vec::new);
    let mut page_index = use_signal(|| 0_usize);
    let mut page_size = use_signal(|| FIRST_PAGE_SIZE);
    let mut selected: Signal<Vec<&'static str>> = use_signal(Vec::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_variants = presence_variants_of(should_reduce_motion());
    // A change to the rows, their filters or their sorting goes back to the
    // first page.
    let delete_account = use_callback(move |id: &'static str| {
        accounts.with_mut(|current| current.retain(|account| account.id != id));
        selected.with_mut(|ids| ids.retain(|entry| *entry != id));
        page_index.set(0);
    });
    use_context_provider(|| DeleteAccount(delete_account));
    let all = accounts();
    let term = name_filter();
    let statuses = status_filter();
    let hidden = hidden_columns();
    let filtered = filtered_accounts(&all, &term, &statuses);
    let sorted = sorted_accounts(&filtered, sorting());
    let index = page_index();
    let size = page_size();
    let page = page_of(&sorted, index, size);
    let has_rows = !page.is_empty();
    let row_count = filtered.len();
    let page_count = page_count_of(row_count, size);
    let range = range_of(index, size, row_count);
    let first_row = range.first_row;
    let last_row = range.last_row;
    let first_value = first_row as f64;
    let last_value = last_row as f64;
    let cannot_go_back = index == 0;
    let cannot_go_forward = index + 1 >= page_count;
    let last_index = page_count.saturating_sub(1);
    let selected_count = selected().len();
    let has_selection = selected_count > 0;
    let mut delete_count = use_hook(|| CopyValue::new(0_usize));
    let kept = kept_count(*delete_count.read(), selected_count);
    // The count follows the selection while the component renders, so the
    // leaving button keeps the last one.
    *delete_count.write() = kept;
    let delete_presence = use_presence(has_selection, presence_variants);
    let shown = shown_columns(&hidden);
    let visible_column_count = shown.len() + EDGE_COLUMN_COUNT;
    let delete_selected = move |()| {
        let ids = selected();
        accounts.with_mut(|current| current.retain(|account| !ids.contains(&account.id)));
        selected.set(Vec::new());
        page_index.set(0);
    };
    let change_name = move |text: String| {
        name_filter.set(text);
        page_index.set(0);
    };
    let change_statuses = move |next: Vec<Status>| {
        status_filter.set(next);
        page_index.set(0);
    };
    let clear_filters = move |_| {
        name_filter.set(String::new());
        status_filter.set(Vec::new());
        page_index.set(0);
    };
    let sort = move |column: AccountColumn| {
        sorting.with_mut(|current| *current = next_sorting(*current, column));
        page_index.set(0);
    };
    // A new page size keeps the top row of the page in view.
    let change_page_size = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Ok(new_size) = value.parse::<usize>() else {
            return;
        };
        let new_size = new_size.max(1);
        page_index.set(resized_page_index(index, size, new_size));
        page_size.set(new_size);
    };
    let items = page_sizes_item_labels();
    let size_value = Some(size.to_string());
    let actions_head_class = head_class_of(TEXT_CELL);
    rsx! {
        div { class: "flex w-full flex-col gap-4",
            div { class: "flex flex-wrap items-center justify-between gap-3",
                div { class: "flex flex-wrap items-center gap-3",
                    NameFilter { value: term, on_change: change_name }
                    StatusFilter {
                        chosen: statuses,
                        accounts: all,
                        on_change: change_statuses,
                    }
                    ColumnToggles { hidden: hidden_columns }
                }
                div { class: "flex items-center gap-3",
                    if delete_presence.is_mounted() {
                        div {
                            style: delete_presence.style(),
                            "data-ndekoui-presence": delete_presence.mark(),
                            onmounted: move |event| delete_presence.on_mounted(event),
                            DeleteSelected { count: kept, on_confirm: delete_selected }
                        }
                    }
                    Button { variant: ButtonVariant::Outline,
                        PlusIcon { class: "-ms-1 opacity-60" }
                        "Add user"
                    }
                }
            }
            div { class: CARD,
                Table { class: "table-fixed",
                    TableHeader {
                        TableRow { class: "hover:bg-transparent",
                            SelectHead { selected, page: page.clone() }
                            for column in shown.iter().copied() {
                                AccountHead {
                                    key: "{column.label()}",
                                    column,
                                    sorting: sorting(),
                                    on_sort: sort,
                                }
                            }
                            TableHead {
                                style: ACTIONS_WIDTH,
                                class: actions_head_class,
                                span { class: "sr-only", "Actions" }
                            }
                        }
                    }
                    TableBody {
                        for account in page {
                            AccountRow {
                                key: "{account.id}",
                                account,
                                selected,
                                shown: shown.clone(),
                            }
                        }
                        if !has_rows {
                            TableRow { class: "hover:bg-transparent",
                                TableCell {
                                    colspan: "{visible_column_count}",
                                    class: "h-24 text-center",
                                    div { class: "flex flex-col items-center gap-1",
                                        span { class: "text-muted-foreground",
                                            "No accounts match these filters."
                                        }
                                        Button {
                                            variant: ButtonVariant::Link,
                                            size: ButtonSize::Sm,
                                            onclick: clear_filters,
                                            "Clear filters"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-8 gap-y-3",
                div { class: "flex items-center gap-3",
                    Label { r#for: "{page_size_id}", class: "max-sm:sr-only", "Rows per page" }
                    Select {
                        items,
                        value: size_value,
                        on_value_change: change_page_size,
                        SelectTrigger { id: "{page_size_id}", class: "w-fit tabular-nums", SelectValue {} }
                        SelectContent {
                            for option in PAGE_SIZES.iter() {
                                SelectItem {
                                    key: "{option.value}",
                                    value: option.value.to_string(),
                                    "{option.label}"
                                }
                            }
                        }
                    }
                }
                p {
                    aria_live: "polite",
                    class: "text-muted-foreground flex grow justify-end text-[13px] whitespace-nowrap tabular-nums",
                    span { class: "sr-only", "Showing rows {first_row} to {last_row} of {row_count}" }
                    span {
                        aria_hidden: "true",
                        class: "inline-flex items-baseline",
                        span { class: "text-foreground inline-flex items-baseline",
                            MotionNumber { value: first_value }
                            "–"
                            MotionNumber { value: last_value }
                        }
                        "\u{a0}of\u{a0}"
                        span { class: "text-foreground", "{row_count}" }
                    }
                }
                Pagination { class: "mx-0 w-auto",
                    PaginationContent {
                        PaginationItem {
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(0),
                                disabled: cannot_go_back,
                                aria_label: "Go to first page",
                                ChevronFirstIcon {}
                            }
                        }
                        PaginationItem {
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(index.saturating_sub(1)),
                                disabled: cannot_go_back,
                                aria_label: "Go to previous page",
                                ChevronLeftIcon {}
                            }
                        }
                        PaginationItem {
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(index + 1),
                                disabled: cannot_go_forward,
                                aria_label: "Go to next page",
                                ChevronRightIcon {}
                            }
                        }
                        PaginationItem {
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(last_index),
                                disabled: cannot_go_forward,
                                aria_label: "Go to last page",
                                ChevronLastIcon {}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

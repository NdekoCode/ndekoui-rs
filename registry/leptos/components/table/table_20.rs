use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon, CircleAlertIcon,
    CircleXIcon, Columns3Icon, EllipsisIcon, FilterIcon, ListFilterIcon, PlusIcon, TrashIcon,
};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuLabel, DropdownMenuSeparator,
    DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::label::Label;
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::account_table::{AccountHead, CARD, SelectHead, field_of, head_class_of};
use super::parts::accounts::{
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
fn kept_count(previous: Option<&usize>, count: usize) -> usize {
    if count > 0 {
        return count;
    }
    let Some(previous) = previous else {
        return count;
    };
    *previous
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

fn page_size_of(size: &'static PageSize) -> impl IntoView {
    let value = size.value.to_string();
    let text = size.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

fn key_of(key: &'static str) -> impl IntoView {
    view! { <Kbd>{key}</Kbd> }
}

/// The keys of a menu item's shortcut.
#[component]
fn Shortcut(keys: &'static [&'static str]) -> impl IntoView {
    let keys = keys.iter().copied().map(key_of);
    let keys = keys.collect_view();
    view! {
        <DropdownMenuShortcut>
            <KbdGroup>{keys}</KbdGroup>
        </DropdownMenuShortcut>
    }
}

/// The menu of one row's actions; its last item deletes the account.
#[component]
fn RowActions(account: &'static Account) -> impl IntoView {
    let delete_account = use_context::<DeleteAccount>();
    let delete = move |_| {
        let Some(DeleteAccount(delete_account)) = delete_account else {
            return;
        };
        delete_account.run(account.id);
    };
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "text-muted-foreground hover:text-foreground",
    ]);
    let aria_label = format!("Actions for {}", account.name);
    let edit_keys = &["⌘", "E"];
    let duplicate_keys = &["⌘", "D"];
    let archive_keys = &["⌘", "A"];
    let delete_keys = &["⌘", "⌫"];
    view! {
        <div class="flex justify-end">
            <DropdownMenu>
                <DropdownMenuTrigger class=trigger_class attr:aria-label=aria_label>
                    <EllipsisIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            "Edit"
                            <Shortcut keys=edit_keys />
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            "Duplicate"
                            <Shortcut keys=duplicate_keys />
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            "Archive"
                            <Shortcut keys=archive_keys />
                        </DropdownMenuItem>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>"More"</DropdownMenuSubTrigger>
                            <DropdownMenuSubContent>
                                <DropdownMenuItem>"Move to project"</DropdownMenuItem>
                                <DropdownMenuItem>"Move to folder"</DropdownMenuItem>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem>"Advanced options"</DropdownMenuItem>
                            </DropdownMenuSubContent>
                        </DropdownMenuSub>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Share"</DropdownMenuItem>
                        <DropdownMenuItem>"Add to favorites"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive on_click=delete>
                        "Delete"
                        <Shortcut keys=delete_keys />
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

/// The field that filters the rows by name or email, with a clear button
/// while it holds text.
#[component]
fn NameFilter(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    let id = use_id();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = move || presence_variants_of(should_reduce_motion.get());
    let has_value = move || value.with(|value| !value.is_empty());
    let presence = use_presence(Signal::derive(has_value), Signal::derive(variants));
    let change = move |text: String| on_change.run(text);
    let clear = move |_| {
        on_change.run(String::new());
        if let Some(element) = input_ref.get_untracked() {
            let _ = element.focus();
        }
    };
    view! {
        <div class="relative">
            <Input
                id=id
                node_ref=input_ref
                attr:r#type="search"
                class="peer min-w-60 ps-8 pe-8"
                value=value
                on_value_change=change
                attr:placeholder="Filter by name or email"
                attr:aria-label="Filter by name or email"
            />
            <span class="text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 peer-disabled:opacity-50">
                <ListFilterIcon class="size-4" />
            </span>
            <Show when=move || presence.is_mounted()>
                <span
                    class="absolute inset-y-0 end-0.5 flex items-center"
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        on_click=clear
                        attr:aria-label="Clear filter"
                        class="text-muted-foreground hover:text-foreground"
                    >
                        <CircleXIcon />
                    </Button>
                </span>
            </Show>
        </div>
    }
}

/// One status of the status filter, with how many accounts have it.
fn status_option(
    base_id: &str,
    status: Status,
    chosen: Signal<Vec<Status>>,
    accounts: Signal<Vec<&'static Account>>,
    on_change: Callback<Vec<Status>>,
) -> impl IntoView + use<> {
    let text = status_text(status);
    let checkbox_id = format!("{base_id}-{text}");
    let is_checked = move || chosen.with(|chosen| chosen.contains(&status));
    let count = move || accounts.with(|accounts| status_count_of(accounts, status));
    let change = move |checked: bool| {
        let current = chosen.get_untracked();
        let next = toggled_status(&current, status, checked);
        on_change.run(next);
    };
    view! {
        <div class="flex items-center gap-2">
            <Checkbox
                id=checkbox_id.clone()
                checked=Signal::derive(is_checked)
                on_checked_change=change
            />
            <Label attr:r#for=checkbox_id class="flex grow justify-between gap-4 font-normal">
                {text}
                <span class="text-muted-foreground text-xs tabular-nums">{count}</span>
            </Label>
        </div>
    }
}

/// The popover that filters the rows by status, the number of chosen
/// statuses on its trigger.
#[component]
fn StatusFilter(
    #[prop(into)] chosen: Signal<Vec<Status>>,
    #[prop(into)] accounts: Signal<Vec<&'static Account>>,
    #[prop(into)] on_change: Callback<Vec<Status>>,
) -> impl IntoView {
    let id = StoredValue::new(use_id());
    let chosen_count = move || chosen.with(Vec::len);
    let has_selection = move || chosen_count() > 0;
    let count_value = Signal::derive(move || chosen_count() as f64);
    let badge = move || {
        has_selection().then(|| {
            view! {
                <span class=COUNT_BADGE>
                    <MotionNumber value=count_value class="text-foreground" />
                </span>
            }
        })
    };
    let options = move || {
        let base_id = id.get_value();
        let options = STATUSES
            .iter()
            .map(|status| status_option(&base_id, *status, chosen, accounts, on_change));
        options.collect_view()
    };
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <Popover>
            <PopoverTrigger class=trigger_class>
                <FilterIcon class="-ms-1 opacity-60" />
                "Status"
                {badge}
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto min-w-40 p-3">
                <div class="flex flex-col gap-3">
                    <span class="text-muted-foreground text-xs font-medium">"Filter by status"</span>
                    {options}
                </div>
            </PopoverContent>
        </Popover>
    }
}

fn column_toggle(column: AccountColumn, hidden: RwSignal<Vec<AccountColumn>>) -> impl IntoView {
    let is_visible = move || hidden.with(|hidden| !hidden.contains(&column));
    let toggle = move |checked: bool| {
        hidden.update(|hidden| *hidden = with_visibility(hidden, column, checked));
    };
    view! {
        <DropdownMenuCheckboxItem checked=Signal::derive(is_visible) on_checked_change=toggle>
            {column.label()}
        </DropdownMenuCheckboxItem>
    }
}

/// The menu that shows or hides the columns.
#[component]
fn ColumnToggles(hidden: RwSignal<Vec<AccountColumn>>) -> impl IntoView {
    let toggles = move || {
        let toggles = HIDEABLE_COLUMNS
            .iter()
            .map(|column| column_toggle(*column, hidden));
        toggles.collect_view()
    };
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class>
                <Columns3Icon class="-ms-1 opacity-60" />
                "View"
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End>
                <DropdownMenuLabel>"Columns"</DropdownMenuLabel>
                {toggles}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// The button that deletes the selected accounts once its dialog confirms.
#[component]
fn DeleteSelected(
    #[prop(into)] count: Signal<usize>,
    #[prop(into)] on_confirm: Callback<()>,
) -> impl IntoView {
    let accounts = move || account_count_label(count.get());
    let count_value = Signal::derive(move || count.get() as f64);
    let title = move || format!("Delete {}?", accounts());
    let description = move || {
        let label = accounts();
        format!(
            "The selected {label} and their history are removed for the whole team. This cannot be undone."
        )
    };
    let action = move || format!("Delete {}", accounts());
    let confirm = move |_| on_confirm.run(());
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <AlertDialog>
            <AlertDialogTrigger class=trigger_class>
                <TrashIcon class="-ms-1 opacity-60" />
                "Delete"
                <span class=COUNT_BADGE>
                    <MotionNumber value=count_value class="text-foreground" />
                </span>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <div class="flex flex-col gap-3 max-sm:items-center sm:flex-row sm:gap-4">
                    <span
                        aria-hidden="true"
                        class="keycap-3d text-destructive-ink flex size-10 shrink-0 items-center justify-center rounded-full"
                    >
                        <CircleAlertIcon class="size-4" />
                    </span>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{title}</AlertDialogTitle>
                        <AlertDialogDescription>{description}</AlertDialogDescription>
                    </AlertDialogHeader>
                </div>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive on_click=confirm>
                        {action}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

fn field_cell(account: &'static Account, column: AccountColumn) -> impl IntoView {
    let cell_class = cell_class_of(column.align_class());
    view! { <TableCell class=cell_class>{field_of(account, column)}</TableCell> }
}

fn account_row(
    account: &'static Account,
    selected: RwSignal<Vec<&'static str>>,
    hidden: RwSignal<Vec<AccountColumn>>,
) -> impl IntoView {
    let is_selected = move || selected.with(|ids| ids.contains(&account.id));
    let toggle = move |checked: bool| {
        selected.update(|ids| *ids = toggled(ids, account.id, checked));
    };
    let aria_label = format!("Select {}", account.name);
    let cells = move || {
        let shown = hidden.with(|hidden| shown_columns(hidden));
        let cells = shown.into_iter().map(|column| field_cell(account, column));
        cells.collect_view()
    };
    let text_cell = cell_class_of(TEXT_CELL);
    view! {
        <TableRow attr:data-state=move || row_state_of(is_selected())>
            <TableCell class=text_cell.clone()>
                <Checkbox
                    checked=Signal::derive(is_selected)
                    on_checked_change=toggle
                    attr:aria-label=aria_label
                />
            </TableCell>
            {cells}
            <TableCell class=text_cell>
                <RowActions account=account />
            </TableCell>
        </TableRow>
    }
}

/// A complete accounts table: a name and email search, a status filter,
/// column toggles, row menus, a bulk delete behind a confirmation, and
/// pages with a rows per page select.
#[component]
pub fn Table20() -> impl IntoView {
    let page_size_id = use_id();
    let accounts = RwSignal::new(all_accounts());
    let sorting = RwSignal::new(INITIAL_SORTING);
    let name_filter = RwSignal::new(String::new());
    let status_filter: RwSignal<Vec<Status>> = RwSignal::new(Vec::new());
    let hidden_columns: RwSignal<Vec<AccountColumn>> = RwSignal::new(Vec::new());
    let page_index = RwSignal::new(0_usize);
    let page_size = RwSignal::new(FIRST_PAGE_SIZE);
    let selected: RwSignal<Vec<&'static str>> = RwSignal::new(Vec::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_variants = move || presence_variants_of(should_reduce_motion.get());
    let filtered = Memo::new(move |_| {
        let term = name_filter.get();
        let statuses = status_filter.get();
        accounts.with(|accounts| filtered_accounts(accounts, &term, &statuses))
    });
    let sorted = Memo::new(move |_| {
        let current = sorting.get();
        filtered.with(|rows| sorted_accounts(rows, current))
    });
    let page = Memo::new(move |_| {
        let index = page_index.get();
        let size = page_size.get();
        sorted.with(|rows| page_of(rows, index, size))
    });
    let has_rows = move || page.with(|page| !page.is_empty());
    let row_count = move || filtered.with(Vec::len);
    let page_count = move || page_count_of(row_count(), page_size.get());
    let range = move || range_of(page_index.get(), page_size.get(), row_count());
    let cannot_go_back = Signal::derive(move || page_index.get() == 0);
    let cannot_go_forward = Signal::derive(move || {
        let next_index = page_index.get() + 1;
        next_index >= page_count()
    });
    let selected_count = move || selected.with(Vec::len);
    let has_selection = move || selected_count() > 0;
    let delete_count = Memo::new(move |previous| kept_count(previous, selected_count()));
    let delete_presence = use_presence(
        Signal::derive(has_selection),
        Signal::derive(presence_variants),
    );
    let visible_column_count = move || {
        let shown = hidden_columns.with(|hidden| shown_columns(hidden));
        shown.len() + EDGE_COLUMN_COUNT
    };
    let range_label = move || {
        let shown = range();
        let count = row_count();
        format!(
            "Showing rows {} to {} of {count}",
            shown.first_row, shown.last_row
        )
    };
    let first_value = Signal::derive(move || range().first_row as f64);
    let last_value = Signal::derive(move || range().last_row as f64);
    // A change to the rows, their filters or their sorting goes back to the
    // first page.
    let delete_account = Callback::new(move |id: &'static str| {
        accounts.update(|current| current.retain(|account| account.id != id));
        selected.update(|ids| ids.retain(|entry| *entry != id));
        page_index.set(0);
    });
    provide_context(DeleteAccount(delete_account));
    let delete_selected = move |()| {
        let ids = selected.get_untracked();
        accounts.update(|current| current.retain(|account| !ids.contains(&account.id)));
        selected.set(Vec::new());
        page_index.set(0);
    };
    let change_name = move |term: String| {
        name_filter.set(term);
        page_index.set(0);
    };
    let change_statuses = move |statuses: Vec<Status>| {
        status_filter.set(statuses);
        page_index.set(0);
    };
    let clear_filters = move |_| {
        name_filter.set(String::new());
        status_filter.set(Vec::new());
        page_index.set(0);
    };
    let sort = move |column: AccountColumn| {
        sorting.update(|current| *current = next_sorting(*current, column));
        page_index.set(0);
    };
    // A new page size keeps the top row of the page in view.
    let change_page_size = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Ok(size) = value.parse::<usize>() else {
            return;
        };
        let size = size.max(1);
        let index = page_index.get_untracked();
        let old_size = page_size.get_untracked();
        page_index.set(resized_page_index(index, old_size, size));
        page_size.set(size);
    };
    let go_to_first = move |_| page_index.set(0);
    let go_back = move |_| page_index.update(|index| *index = index.saturating_sub(1));
    let go_forward = move |_| page_index.update(|index| *index += 1);
    let go_to_last = move |_| {
        let last_index = page_count().saturating_sub(1);
        page_index.set(last_index);
    };
    let heads = move || {
        let shown = hidden_columns.with(|hidden| shown_columns(hidden));
        let heads = shown.into_iter().map(|column| {
            view! { <AccountHead column=column sorting=sorting on_sort=sort /> }
        });
        heads.collect_view()
    };
    let rows = move || page.get();
    let page_sizes = move || {
        let page_sizes = PAGE_SIZES.iter().map(page_size_of);
        page_sizes.collect_view()
    };
    let items = page_sizes_item_labels();
    let size_value = Signal::derive(move || Some(page_size.get().to_string()));
    let actions_head_class = head_class_of(TEXT_CELL);
    view! {
        <div class="flex w-full flex-col gap-4">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex flex-wrap items-center gap-3">
                    <NameFilter value=name_filter on_change=change_name />
                    <StatusFilter chosen=status_filter accounts=accounts on_change=change_statuses />
                    <ColumnToggles hidden=hidden_columns />
                </div>
                <div class="flex items-center gap-3">
                    <Show when=move || delete_presence.is_mounted()>
                        <div style=move || delete_presence.style() node_ref=delete_presence.node()>
                            <DeleteSelected count=delete_count on_confirm=delete_selected />
                        </div>
                    </Show>
                    <Button variant=ButtonVariant::Outline>
                        <PlusIcon class="-ms-1 opacity-60" />
                        "Add user"
                    </Button>
                </div>
            </div>
            <div class=CARD>
                <Table class="table-fixed">
                    <TableHeader>
                        <TableRow class="hover:bg-transparent">
                            <SelectHead selected=selected page=page />
                            {heads}
                            <TableHead attr:style=ACTIONS_WIDTH class=actions_head_class>
                                <span class="sr-only">"Actions"</span>
                            </TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <For
                            each=rows
                            key=|account| account.id
                            children=move |account| account_row(account, selected, hidden_columns)
                        />
                        <Show when=move || !has_rows()>
                            <TableRow class="hover:bg-transparent">
                                <TableCell attr:colspan=visible_column_count class="h-24 text-center">
                                    <div class="flex flex-col items-center gap-1">
                                        <span class="text-muted-foreground">
                                            "No accounts match these filters."
                                        </span>
                                        <Button
                                            variant=ButtonVariant::Link
                                            size=ButtonSize::Sm
                                            on_click=clear_filters
                                        >
                                            "Clear filters"
                                        </Button>
                                    </div>
                                </TableCell>
                            </TableRow>
                        </Show>
                    </TableBody>
                </Table>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-x-8 gap-y-3">
                <div class="flex items-center gap-3">
                    <Label attr:r#for=page_size_id.clone() class="max-sm:sr-only">
                        "Rows per page"
                    </Label>
                    <Select items=items value=size_value on_value_change=change_page_size>
                        <SelectTrigger id=page_size_id class="w-fit tabular-nums">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>{page_sizes}</SelectContent>
                    </Select>
                </div>
                <p
                    aria-live="polite"
                    class="text-muted-foreground flex grow justify-end text-[13px] whitespace-nowrap tabular-nums"
                >
                    <span class="sr-only">{range_label}</span>
                    <span aria-hidden="true" class="inline-flex items-baseline">
                        <span class="text-foreground inline-flex items-baseline">
                            <MotionNumber value=first_value />
                            "–"
                            <MotionNumber value=last_value />
                        </span>
                        "\u{a0}of\u{a0}"
                        <span class="text-foreground">{row_count}</span>
                    </span>
                </p>
                <Pagination class="mx-0 w-auto">
                    <PaginationContent>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_to_first
                                disabled=cannot_go_back
                                attr:aria-label="Go to first page"
                            >
                                <ChevronFirstIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_back
                                disabled=cannot_go_back
                                attr:aria-label="Go to previous page"
                            >
                                <ChevronLeftIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_forward
                                disabled=cannot_go_forward
                                attr:aria-label="Go to next page"
                            >
                                <ChevronRightIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_to_last
                                disabled=cannot_go_forward
                                attr:aria-label="Go to last page"
                            >
                                <ChevronLastIcon />
                            </Button>
                        </PaginationItem>
                    </PaginationContent>
                </Pagination>
            </div>
        </div>
    }
}

use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::icons::{
    ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon, CircleAlertIcon,
    CircleXIcon, Columns3Icon, EllipsisIcon, FilterIcon, ListFilterIcon, PlusIcon, TrashIcon,
};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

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

use super::parts::account_table::{AccountHead, SelectHead, card_look, field_of, head_look_of};
use super::parts::accounts::{
    ACCOUNT_COLUMNS, Account, AccountColumn, INITIAL_SORTING, Status, all_accounts, next_sorting,
    page_count_of, page_of, range_of, resized_page_index, sorted_accounts, status_text,
    text_cell_look, toggled,
};

const FIRST_PAGE_SIZE: usize = 10;

#[derive(Clone)]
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

const HIDEABLE_COLUMNS: [AccountColumn; 4] = [
    AccountColumn::Email,
    AccountColumn::Location,
    AccountColumn::Status,
    AccountColumn::Balance,
];

const EDGE_COLUMN_COUNT: usize = 2;

fn actions_width_look() -> Look {
    Look::new().w(px(56.0))
}

fn last_cell_look() -> Look {
    Look::new().last(|look| look.py_0())
}

fn count_badge_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .mr_neg_1()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(px(5.0))
        .px_1()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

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

#[derive(Clone)]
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

fn status_count_of(accounts: &[&'static Account], status: Status) -> usize {
    let with_status = accounts.iter().filter(|account| account.status == status);
    with_status.count()
}

fn toggled_status(statuses: &[Status], status: Status, is_in: bool) -> Vec<Status> {
    let others = statuses.iter().copied().filter(|entry| *entry != status);
    let mut next = others.collect::<Vec<Status>>();
    if is_in {
        next.push(status);
    }
    next
}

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

fn cell_look_of(align: Look) -> Look {
    cn([last_cell_look(), align])
}

fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
}

struct Shortcut {
    key: Key,
    keys: &'static [&'static str],
}

component!(Shortcut);

impl Shortcut {
    #[track_caller]
    pub fn new(keys: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            keys,
        }
    }
}

impl RenderOnce for Shortcut {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { keys, .. } = self;

        DropdownMenuShortcut::new().child(
            KbdGroup::new().children(
                keys.iter()
                    .copied()
                    .map(|key| Kbd::new().key(key).child(key)),
            ),
        )
    }
}

struct RowActions {
    key: Key,
    account: &'static Account,
}

component!(RowActions);

impl RowActions {
    #[track_caller]
    pub fn new(account: &'static Account) -> Self {
        Self {
            key: Key::here(),
            account,
        }
    }
}

impl RenderOnce for RowActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { account, .. } = self;

        let delete_account = try_use_context::<DeleteAccount>(window, cx);
        let delete = {
            let account = account.clone();
            move |_| {
                let Some(DeleteAccount(delete_account)) = delete_account.clone() else {
                    return;
                };
                delete_account.call(account.id);
            }
        };
        let trigger_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            Look::new()
                .text_color(theme().muted_foreground)
                .hover(|look| look.text_color(theme().foreground)),
        ]);
        let edit_keys = &["⌘", "E"];
        let duplicate_keys = &["⌘", "D"];
        let archive_keys = &["⌘", "A"];
        let delete_keys = &["⌘", "⌫"];
        div().look(Look::new().flex().justify_end()).child(
            DropdownMenu::new()
                .child(
                    DropdownMenuTrigger::new()
                        .look(trigger_look)
                        .aria_label(format!("Actions for {}", account.name))
                        .child(EllipsisIcon::new()),
                )
                .child(
                    DropdownMenuContent::new()
                        .align(Align::End)
                        .child(
                            DropdownMenuGroup::new()
                                .child(
                                    DropdownMenuItem::new()
                                        .child("Edit")
                                        .child(Shortcut::new(edit_keys)),
                                )
                                .child(
                                    DropdownMenuItem::new()
                                        .child("Duplicate")
                                        .child(Shortcut::new(duplicate_keys)),
                                ),
                        )
                        .child(DropdownMenuSeparator::new())
                        .child(
                            DropdownMenuGroup::new()
                                .child(
                                    DropdownMenuItem::new()
                                        .child("Archive")
                                        .child(Shortcut::new(archive_keys)),
                                )
                                .child(
                                    DropdownMenuSub::new()
                                        .child(DropdownMenuSubTrigger::new().child("More"))
                                        .child(
                                            DropdownMenuSubContent::new()
                                                .child(
                                                    DropdownMenuItem::new()
                                                        .child("Move to project"),
                                                )
                                                .child(
                                                    DropdownMenuItem::new().child("Move to folder"),
                                                )
                                                .child(DropdownMenuSeparator::new())
                                                .child(
                                                    DropdownMenuItem::new()
                                                        .child("Advanced options"),
                                                ),
                                        ),
                                ),
                        )
                        .child(DropdownMenuSeparator::new())
                        .child(
                            DropdownMenuGroup::new()
                                .child(DropdownMenuItem::new().child("Share"))
                                .child(DropdownMenuItem::new().child("Add to favorites")),
                        )
                        .child(DropdownMenuSeparator::new())
                        .child(
                            DropdownMenuItem::new()
                                .variant(DropdownMenuItemVariant::Destructive)
                                .on_click(delete)
                                .child("Delete")
                                .child(Shortcut::new(delete_keys)),
                        ),
                ),
        )
    }
}

struct NameFilter {
    key: Key,
    value: String,
    on_change: EventHandler<String>,
}

component!(NameFilter);

impl NameFilter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for NameFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value, on_change, ..
        } = self;

        let id = use_id(window, cx);
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = presence_variants_of(should_reduce_motion());
        let has_value = !value.is_empty();
        let presence = use_presence(window, cx, has_value, variants);
        let clear = {
            let input_ref = input_ref.clone();
            let on_change = on_change.clone();
            move |_| {
                on_change.call(String::new());
                if let Some(element) = input_ref() {
                    spawn(async move {
                        control::focus(&element);
                    });
                }
            }
        };
        div()
            .look(Look::new().relative())
            .child(
                Input::new()
                    .look(Look::new().peer("peer").min_w(rems(15.0)).pl_8().pr_8())
                    .id(id)
                    .on_mounted(move |event: FocusHandle| input_ref.set(Some(event)))
                    .r#type("search")
                    .value(value)
                    .on_value_change(move |text: String| on_change.call(text))
                    .placeholder("Filter by name or email")
                    .aria_label("Filter by name or email"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pointer_events_none()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .flex()
                            .items_center()
                            .pl_2p5()
                            .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                    )
                    .child(ListFilterIcon::new().look(Look::new().size_4())),
            )
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .right_0p5()
                                .flex()
                                .items_center(),
                            presence.look(),
                        ]))
                        .child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .hover(|look| look.text_color(theme().foreground)),
                                )
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .on_click(clear)
                                .aria_label("Clear filter")
                                .child(CircleXIcon::new()),
                        )
                        .carried(presence),
                )
            })
    }
}

struct StatusFilter {
    key: Key,
    chosen: Vec<Status>,
    accounts: Vec<&'static Account>,
    on_change: EventHandler<Vec<Status>>,
}

component!(StatusFilter);

impl StatusFilter {
    #[track_caller]
    pub fn new(chosen: Vec<Status>, accounts: Vec<&'static Account>) -> Self {
        Self {
            key: Key::here(),
            chosen,
            accounts,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Vec<Status>) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for StatusFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            chosen,
            accounts,
            on_change,
            ..
        } = self;

        let id = use_id(window, cx);
        let chosen_count = chosen.len();
        let has_selection = chosen_count > 0;
        let count_value = chosen_count as f64;
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .child(FilterIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
                    .child("Status")
                    .when(has_selection, |parent| {
                        parent.child(
                            div().look(count_badge_look()).child(
                                MotionNumber::new()
                                    .look(Look::new().text_color(theme().foreground))
                                    .value(count_value),
                            ),
                        )
                    }),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_auto().min_w_40().p_3())
                    .align(Align::Start)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Filter by status"),
                            )
                            .children(STATUSES.into_iter().map(|status| {
                                StatusOption::new(status, chosen.clone())
                                    .key(status_text(status))
                                    .base_id(id.clone())
                                    .is_checked(chosen.contains(&status))
                                    .count(status_count_of(&accounts, status))
                                    .on_change({
                                        let on_change = on_change.clone();
                                        move |event| on_change.call(event)
                                    })
                            })),
                    ),
            )
    }
}

struct StatusOption {
    key: Key,
    base_id: String,
    status: Status,
    is_checked: bool,
    count: usize,
    chosen: Vec<Status>,
    on_change: EventHandler<Vec<Status>>,
}

component!(StatusOption);

impl StatusOption {
    #[track_caller]
    pub fn new(status: Status, chosen: Vec<Status>) -> Self {
        Self {
            key: Key::here(),
            base_id: String::new(),
            status,
            is_checked: false,
            count: 0,
            chosen,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn base_id(mut self, base_id: impl Into<String>) -> Self {
        self.base_id = base_id.into();
        self
    }

    pub fn is_checked(mut self, is_checked: bool) -> Self {
        self.is_checked = is_checked;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Vec<Status>) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for StatusOption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            base_id,
            status,
            is_checked,
            count,
            chosen,
            on_change,
            ..
        } = self;

        let text = status_text(status);
        let checkbox_id = format!("{base_id}-{text}");
        let change = move |checked: bool| {
            let next = toggled_status(&chosen, status, checked);
            on_change.call(next);
        };
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                Checkbox::new()
                    .id(checkbox_id.clone())
                    .checked(is_checked)
                    .on_checked_change(change),
            )
            .child(
                Label::new()
                    .look(
                        Look::new()
                            .flex()
                            .flex_grow_1()
                            .justify_between()
                            .gap_4()
                            .font_weight(FontWeight::NORMAL),
                    )
                    .r#for(checkbox_id)
                    .child(text)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count.to_string()),
                    ),
            )
    }
}

struct ColumnToggles {
    key: Key,
    hidden: Signal<Vec<AccountColumn>>,
}

component!(ColumnToggles);

impl ColumnToggles {
    #[track_caller]
    pub fn new(hidden: Signal<Vec<AccountColumn>>) -> Self {
        Self {
            key: Key::here(),
            hidden,
        }
    }
}

impl RenderOnce for ColumnToggles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { hidden, .. } = self;

        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let hidden_now = hidden();
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .child(Columns3Icon::new().look(Look::new().ml_neg_1().opacity(0.6)))
                    .child("View"),
            )
            .child(
                DropdownMenuContent::new()
                    .align(Align::End)
                    .child(DropdownMenuLabel::new().child("Columns"))
                    .children(HIDEABLE_COLUMNS.into_iter().map(|column| {
                        DropdownMenuCheckboxItem::new()
                            .key(column.label())
                            .checked(!hidden_now.contains(&column))
                            .on_checked_change({
                                let column = column.clone();
                                let hidden = hidden.clone();
                                move |checked: bool| {
                                    hidden.with_mut(|hidden| {
                                        *hidden = with_visibility(hidden, column, checked);
                                    });
                                }
                            })
                            .child(column.label())
                    })),
            )
    }
}

struct DeleteSelected {
    key: Key,
    count: usize,
    on_confirm: EventHandler<()>,
}

component!(DeleteSelected);

impl DeleteSelected {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(()) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for DeleteSelected {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            count, on_confirm, ..
        } = self;

        let accounts = account_count_label(count);
        let count_value = count as f64;
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        AlertDialog::new()
            .child(
                AlertDialogTrigger::new()
                    .look(trigger_look)
                    .child(TrashIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
                    .child("Delete")
                    .child(
                        div()
                            .look(count_badge_look())
                            .child(
                                MotionNumber::new()
                                    .look(Look::new().text_color(theme().foreground))
                                    .value(count_value),
                            ),
                    ),
            )
            .child(
                AlertDialogContent::new()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .max_sm(|look| look.items_center())
                                    .sm(|look| look.flex_row().gap_4()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().destructive_ink)
                                            .flex()
                                            .size_10()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true)
                                    .child(CircleAlertIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                AlertDialogHeader::new()
                                    .child(
                                        AlertDialogTitle::new().child(format!("Delete {accounts}?")),
                                    )
                                    .child(
                                        AlertDialogDescription::new()
                                            .child(
                                                format!(
                                                    "The selected {accounts} and their history are removed for the whole team. This cannot be undone."
                                                ),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Cancel"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| on_confirm.call(()))
                                    .child(format!("Delete {accounts}")),
                            ),
                    ),
            )
    }
}

struct AccountRow {
    key: Key,
    account: &'static Account,
    selected: Signal<Vec<&'static str>>,
    shown: Vec<AccountColumn>,
}

component!(AccountRow);

impl AccountRow {
    #[track_caller]
    pub fn new(
        account: &'static Account,
        selected: Signal<Vec<&'static str>>,
        shown: Vec<AccountColumn>,
    ) -> Self {
        Self {
            key: Key::here(),
            account,
            selected,
            shown,
        }
    }
}

impl RenderOnce for AccountRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            account,
            selected,
            shown,
            ..
        } = self;

        let is_selected = selected().contains(&account.id);
        let toggle = {
            let account = account.clone();
            move |checked: bool| {
                selected.with_mut(|ids| *ids = toggled(ids, account.id, checked));
            }
        };
        let text_cell = cell_look_of(text_cell_look());
        TableRow::new()
            .child(
                TableCell::new().look(text_cell.clone()).child(
                    Checkbox::new()
                        .checked(is_selected)
                        .on_checked_change(toggle)
                        .aria_label(format!("Select {}", account.name)),
                ),
            )
            .children(shown.into_iter().map(|column| {
                TableCell::new()
                    .key(column.label())
                    .look(cell_look_of(column.align_look()))
                    .child(field_of(account, column))
            }))
            .child(
                TableCell::new()
                    .look(text_cell)
                    .child(RowActions::new(account)),
            )
    }
}

pub struct Table20 {
    key: Key,
}

component!(Table20);
ndekoui_gpui::default_new!(Table20);

#[allow(dead_code)]
impl Table20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page_size_id = use_id(window, cx);
        let accounts = use_signal(window, cx, all_accounts);
        let sorting = use_signal(window, cx, || INITIAL_SORTING);
        let name_filter = use_signal(window, cx, String::new);
        let status_filter: Signal<Vec<Status>> = use_signal(window, cx, Vec::new);
        let hidden_columns: Signal<Vec<AccountColumn>> = use_signal(window, cx, Vec::new);
        let page_index = use_signal(window, cx, || 0_usize);
        let page_size = use_signal(window, cx, || FIRST_PAGE_SIZE);
        let selected: Signal<Vec<&'static str>> = use_signal(window, cx, Vec::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence_variants = presence_variants_of(should_reduce_motion());
        let delete_account = use_callback(window, cx, {
            let accounts = accounts.clone();
            let page_index = page_index.clone();
            let selected = selected.clone();
            move |id: &'static str| {
                accounts.with_mut(|current| current.retain(|account| account.id != id));
                selected.with_mut(|ids| ids.retain(|entry| *entry != id));
                page_index.set(0);
            }
        });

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
        let delete_count = use_hook(window, cx, || CopyValue::new(0_usize));
        let kept = kept_count(*delete_count.read(), selected_count);
        *delete_count.write() = kept;
        let delete_presence = use_presence(window, cx, has_selection, presence_variants);
        let shown = shown_columns(&hidden);
        let visible_column_count = shown.len() + EDGE_COLUMN_COUNT;
        let delete_selected = {
            let page_index = page_index.clone();
            let selected = selected.clone();
            move |()| {
                let ids = selected();
                accounts.with_mut(|current| current.retain(|account| !ids.contains(&account.id)));
                selected.set(Vec::new());
                page_index.set(0);
            }
        };
        let change_name = {
            let name_filter = name_filter.clone();
            let page_index = page_index.clone();
            move |text: String| {
                name_filter.set(text);
                page_index.set(0);
            }
        };
        let change_statuses = {
            let page_index = page_index.clone();
            let status_filter = status_filter.clone();
            move |next: Vec<Status>| {
                status_filter.set(next);
                page_index.set(0);
            }
        };
        let clear_filters = {
            let page_index = page_index.clone();
            move |_| {
                name_filter.set(String::new());
                status_filter.set(Vec::new());
                page_index.set(0);
            }
        };
        let sort = {
            let page_index = page_index.clone();
            let sorting = sorting.clone();
            move |column: AccountColumn| {
                sorting.with_mut(|current| *current = next_sorting(*current, column));
                page_index.set(0);
            }
        };
        let change_page_size = {
            let index = index.clone();
            let page_index = page_index.clone();
            let size = size.clone();
            move |value: Option<String>| {
                let Some(value) = value else {
                    return;
                };
                let Ok(new_size) = value.parse::<usize>() else {
                    return;
                };
                let new_size = new_size.max(1);
                page_index.set(resized_page_index(index, size, new_size));
                page_size.set(new_size);
            }
        };
        let items = page_sizes_item_labels();
        let size_value = Some(size.to_string());
        let actions_head_look = head_look_of(text_cell_look());
        let root = div()
            .look(Look::new().flex().w_full().flex_col().gap_4())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_3())
                            .child(NameFilter::new().value(term).on_change(change_name))
                            .child(
                                StatusFilter::new(statuses, all).on_change(change_statuses),
                            )
                            .child(ColumnToggles::new(hidden_columns)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3())
                            .when(
                                delete_presence.is_mounted(),
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(delete_presence.look())
                                                .child(
                                                    DeleteSelected::new()
                                                        .count(kept)
                                                        .on_confirm(delete_selected),
                                                )
                                                .carried(delete_presence),
                                        )
                                },
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .child(
                                        PlusIcon::new().look(Look::new().ml_neg_1().opacity(0.6)),
                                    )
                                    .child("Add user"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(card_look())
                    .child(
                        Table::new()
                            .data("table-fixed", true)
                            .look(Look::new())
                            .child(
                                TableHeader::new()
                                    .child(
                                        TableRow::new()
                                            .look(
                                                Look::new().hover(|look| look.bg(transparent_black())),
                                            )
                                            .child(SelectHead::new(selected, page.clone()))
                                            .children(
                                                shown
                                                    .iter()
                                                    .copied()
                                                    .map(|column| {
                                                        AccountHead::new(column, sorting())
                                                            .key(column.label())
                                                            .on_sort(sort)
                                                    }),
                                            )
                                            .child(
                                                TableHead::new()
                                                    .look(cn([actions_width_look(), actions_head_look]))
                                                    .child(div().look(Look::new().sr_only()).child("Actions")),
                                            ),
                                    ),
                            )
                            .child(
                                TableBody::new()
                                    .children(
                                        page
                                            .into_iter()
                                            .map(|account| {
                                                AccountRow::new(account, selected, shown.clone())
                                                    .key(account.id)
                                            }),
                                    )
                                    .when(
                                        !has_rows,
                                        |parent| {
                                            parent
                                                .child(
                                                    TableRow::new()
                                                        .look(
                                                            Look::new().hover(|look| look.bg(transparent_black())),
                                                        )
                                                        .child(
                                                            TableCell::new()
                                                                .look(Look::new().h_24().text_center())
                                                                .colspan(visible_column_count)
                                                                .child(
                                                                    div()
                                                                        .look(Look::new().flex().flex_col().items_center().gap_1())
                                                                        .child(
                                                                            div()
                                                                                .look(Look::new().text_color(theme().muted_foreground))
                                                                                .child("No accounts match these filters."),
                                                                        )
                                                                        .child(
                                                                            Button::new()
                                                                                .variant(ButtonVariant::Link)
                                                                                .size(ButtonSize::Sm)
                                                                                .on_click(clear_filters)
                                                                                .child("Clear filters"),
                                                                        ),
                                                                ),
                                                        ),
                                                )
                                        },
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_8()
                            .gap_y_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3())
                            .child(
                                Label::new()
                                    .look(Look::new().max_sm(|look| look.sr_only()))
                                    .r#for(page_size_id.clone())
                                    .child("Rows per page"),
                            )
                            .child(
                                Select::new()
                                    .items(items)
                                    .value(size_value)
                                    .on_value_change(change_page_size)
                                    .child(
                                        SelectTrigger::new()
                                            .look(Look::new().w_fit().tabular())
                                            .id(page_size_id)
                                            .child(SelectValue::new()),
                                    )
                                    .child(
                                        SelectContent::new()
                                            .children(
                                                PAGE_SIZES
                                                    .iter()
                                                    .map(|option| {
                                                        SelectItem::new()
                                                            .key(option.value)
                                                            .value(option.value.to_string())
                                                            .child(option.label)
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_grow_1()
                                    .justify_end()
                                    .text_size(px(13.0))
                                    .whitespace_nowrap()
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(
                                        format!(
                                            "Showing rows {first_row} to {last_row} of {row_count}"
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline())
                                    .data("aria-hidden", true)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .flex()
                                                    .items_baseline(),
                                            )
                                            .child(MotionNumber::new().value(first_value))
                                            .child("–")
                                            .child(MotionNumber::new().value(last_value)),
                                    )
                                    .child("\u{a0}of\u{a0}")
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().foreground))
                                            .child(row_count.to_string()),
                                    ),
                            ),
                    )
                    .child(
                        Pagination::new()
                            .look(Look::new().mx_0().w_auto())
                            .child(
                                PaginationContent::new()
                                    .child(
                                        PaginationItem::new()
                                            .child(
                                                Button::new()
                                                    .size(ButtonSize::Icon)
                                                    .variant(ButtonVariant::Outline)
                                                    .on_click({
                                                        let page_index = page_index.clone();
                                                        move |_| page_index.set(0)
                                                    })
                                                    .disabled(cannot_go_back)
                                                    .aria_label("Go to first page")
                                                    .child(ChevronFirstIcon::new()),
                                            ),
                                    )
                                    .child(
                                        PaginationItem::new()
                                            .child(
                                                Button::new()
                                                    .size(ButtonSize::Icon)
                                                    .variant(ButtonVariant::Outline)
                                                    .on_click({
                                                        let index = index.clone();
                                                        let page_index = page_index.clone();
                                                        move |_| page_index.set(index.saturating_sub(1))
                                                    })
                                                    .disabled(cannot_go_back)
                                                    .aria_label("Go to previous page")
                                                    .child(ChevronLeftIcon::new()),
                                            ),
                                    )
                                    .child(
                                        PaginationItem::new()
                                            .child(
                                                Button::new()
                                                    .size(ButtonSize::Icon)
                                                    .variant(ButtonVariant::Outline)
                                                    .on_click({
                                                        let page_index = page_index.clone();
                                                        move |_| page_index.set(index + 1)
                                                    })
                                                    .disabled(cannot_go_forward)
                                                    .aria_label("Go to next page")
                                                    .child(ChevronRightIcon::new()),
                                            ),
                                    )
                                    .child(
                                        PaginationItem::new()
                                            .child(
                                                Button::new()
                                                    .size(ButtonSize::Icon)
                                                    .variant(ButtonVariant::Outline)
                                                    .on_click(move |_| page_index.set(last_index))
                                                    .disabled(cannot_go_forward)
                                                    .aria_label("Go to last page")
                                                    .child(ChevronLastIcon::new()),
                                            ),
                                    ),
                            ),
                    ),
            );
        provide(DeleteAccount(delete_account), root)
    }
}

pub mod account_menu;
pub mod app_sidebar;
pub mod board_lane;
pub mod board_model;
pub mod board_moves;
pub mod board_page;
pub mod card_parts;
pub mod child_issues;
pub mod column_labels;
pub mod comment_composer;
pub mod data;
pub mod description_block;
pub mod detail_model;
pub mod draft_row;
pub mod drag_overlay_card;
pub mod drawer_bar;
pub mod empty_list;
pub mod estimate_field;
pub mod filter_menu;
pub mod inbox_glyphs;
pub mod inbox_list;
pub mod inbox_page;
pub mod inbox_popover;
pub mod inbox_row;
pub mod invitation_row;
pub mod invite_popover;
pub mod member_card;
pub mod member_parts;
pub mod motion_parts;
pub mod property_menus;
pub mod property_rows;
pub mod quick_create_menu;
pub mod scope_switch;
pub mod search_field;
pub mod search_palette;
pub mod sidebar_parts;
pub mod task_band;
pub mod task_drawer;
pub mod task_edits;
pub mod task_feed;
pub mod task_glyphs;
pub mod task_grid;
pub mod task_group;
pub mod task_list_page;
pub mod task_model;
pub mod task_row;
pub mod team_page;
pub mod top_bar;
pub mod use_copied;
pub mod use_delayed_placement;
pub mod use_team;
pub mod workspace_switcher;

use dioxus::document::Eval;
use dioxus::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::app_sidebar::{AppSidebar, PageCounts};
use self::board_model::{Columns, LaneId, tasks_in_columns_of};
use self::board_page::BoardPage;
use self::data::{
    CURRENT_USER_ID, FeedItem, INBOX, InboxItem, NAV_GROUPS, NavGroup, NavItem, PEOPLE, PageId,
    Person, StatusId, Task, WORKSPACES, first_tasks,
};
use self::inbox_page::InboxPage;
use self::inbox_popover::InboxPopover;
use self::quick_create_menu::CreateKind;
use self::search_palette::CommandPalette;
use self::task_drawer::TaskDrawer;
use self::task_edits::{TaskPatch, new_task_of, patched_task, with_comment};
use self::task_list_page::{NEW_TASK_STATUS, TaskListPage};
use self::task_model::{is_assigned_to, next_number_of};
use self::team_page::TeamPage;
use self::top_bar::TopBar;
use self::use_team::use_team;

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// What the script sends for ⌘K or Ctrl+K.
const PALETTE_SHORTCUT: &str = "palette";

/// Sends `palette` for each ⌘K or Ctrl+K and `create` for each bare C pressed outside a field,
/// anywhere on the page, after keeping the browser's own action from running, until it hears
/// back. A script listens, since Dioxus desktop and mobile run Rust outside the webview.
const FOLLOW_SHORTCUTS: &str = r#"
const isTypingTarget = (target) => {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const isField = target.matches("input, textarea, select");
  return isField || target.isContentEditable;
};
const followShortcut = (event) => {
  const key = event.key.toLowerCase();
  const hasCommand = event.metaKey || event.ctrlKey;
  const isPaletteShortcut = key === "k" && hasCommand;
  if (isPaletteShortcut) {
    event.preventDefault();
    dioxus.send("palette");
    return;
  }
  const hasModifier = hasCommand || event.altKey;
  const isBareC = key === "c" && !hasModifier;
  const isTyping = isTypingTarget(event.target);
  const isCreateShortcut = isBareC && !isTyping;
  if (!isCreateShortcut) {
    return;
  }
  event.preventDefault();
  dioxus.send("create");
};
document.addEventListener("keydown", followShortcut);
await dioxus.recv();
document.removeEventListener("keydown", followShortcut);
"#;

fn nav_item_of(page_id: PageId) -> &'static NavItem {
    let groups = NAV_GROUPS.iter();
    let mut items = groups.flat_map(|group| group.items.iter());
    let found = items.find(|candidate| candidate.id == page_id);
    if let Some(item) = found {
        return item;
    }
    &NAV_GROUPS[0].items[0]
}

fn has_page(group: &NavGroup, page_id: PageId) -> bool {
    let mut items = group.items.iter();
    items.any(|item| item.id == page_id)
}

fn ancestor_of(page_id: PageId) -> Option<&'static str> {
    let mut groups = NAV_GROUPS.iter();
    let group = groups.find(|candidate| has_page(candidate, page_id))?;
    let team = group.team?;
    Some(team.name)
}

/// The signed-in person, kept for the whole app.
fn current_person() -> &'static Person {
    let found = PEOPLE.iter().find(|person| person.id == CURRENT_USER_ID);
    found.unwrap_or(&PEOPLE[0])
}

fn my_tasks_of(tasks: &[Task]) -> Vec<Task> {
    let mine = tasks
        .iter()
        .filter(|task| is_assigned_to(task, CURRENT_USER_ID));
    mine.cloned().collect()
}

fn is_open_task(task: &Task) -> bool {
    task.status != StatusId::Done
}

fn open_count_of(tasks: &[Task]) -> usize {
    let open_tasks = tasks.iter().filter(|task| is_open_task(task));
    open_tasks.count()
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

fn patch_in(tasks: &mut [Task], number: u32, patch: TaskPatch) {
    let found = tasks.iter_mut().find(|task| task.number == number);
    let Some(task) = found else {
        return;
    };
    *task = patched_task(task, patch);
}

fn comment_in(tasks: &mut [Task], number: u32, comment: FeedItem) {
    let found = tasks.iter_mut().find(|task| task.number == number);
    let Some(task) = found else {
        return;
    };
    *task = with_comment(task, comment);
}

/// Puts a new task first and gives back its id.
fn add_task(
    mut tasks: Signal<Vec<Task>>,
    status: StatusId,
    title: String,
    assignee_ids: Vec<&'static str>,
) -> String {
    let number = next_number_of(&tasks.peek());
    let task = new_task_of(number, status, title, assignee_ids);
    let task_id = task.id.clone();
    tasks.write().insert(0, task);
    task_id
}

fn item_of(items: &[InboxItem], item_id: &str) -> Option<InboxItem> {
    let found = items.iter().find(|item| item.id == item_id);
    found.copied()
}

fn set_unread(items: &mut [InboxItem], item_id: &str, is_unread: bool) {
    for item in items.iter_mut() {
        if item.id == item_id {
            item.is_unread = is_unread;
        }
    }
}

fn mark_all_read(items: &mut [InboxItem]) {
    for item in items.iter_mut() {
        item.is_unread = false;
    }
}

fn has_task_numbered(tasks: &[Task], number: u32) -> bool {
    let mut all = tasks.iter();
    all.any(|task| task.number == number)
}

/// The tasks the inbox points at, in its order, each once.
fn inbox_sequence_of(items: &[InboxItem], tasks: &[Task]) -> Vec<u32> {
    let mut numbers = Vec::new();
    for item in items {
        let number = item.task_number;
        let is_known = has_task_numbered(tasks, number);
        let is_new = !numbers.contains(&number);
        if is_known && is_new {
            numbers.push(number);
        }
    }
    numbers
}

fn sidebar_content_class_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "h-full p-0 w-0";
    }
    "h-full p-0"
}

/// Starts listening for the shortcuts on the page.
fn follow_shortcuts(
    mut script: CopyValue<Option<Eval>>,
    is_palette_open: Signal<bool>,
    open_task_id: Signal<Option<u32>>,
    start_new_task: Callback<()>,
) {
    let running = document::eval(FOLLOW_SHORTCUTS);
    script.set(Some(running));
    spawn(run_shortcuts(
        running,
        is_palette_open,
        open_task_id,
        start_new_task,
    ));
}

/// Opens or closes the palette at each ⌘K, and starts a task at each C while no task is open.
async fn run_shortcuts(
    mut script: Eval,
    mut is_palette_open: Signal<bool>,
    open_task_id: Signal<Option<u32>>,
    start_new_task: Callback<()>,
) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(shortcut) = received else {
            return;
        };
        if shortcut == PALETTE_SHORTCUT {
            is_palette_open.toggle();
            continue;
        }
        let is_drawer_open = open_task_id.peek().is_some();
        if is_drawer_open {
            continue;
        }
        start_new_task.call(());
    }
}

/// Tells the script to stop listening.
fn stop_shortcuts(script: CopyValue<Option<Eval>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

/// A team workspace: a sidebar with search, quick create and an account menu, an inbox in the
/// top bar, my tasks as a grouped list, a board whose lanes set each task's status, the team
/// page, and a task drawer over every page. ⌘K opens the command palette and C starts a task.
#[component]
pub fn Application01() -> Element {
    let mut active_page_id = use_signal(|| PageId::MyTasks);
    let mut is_sidebar_hidden = use_signal(|| false);
    let mut is_navigation_open = use_signal(|| false);
    let mut is_palette_open = use_signal(|| false);
    let mut tasks = use_signal(first_tasks);
    let mut inbox = use_signal(|| INBOX.to_vec());
    let mut draft_status = use_signal(|| None::<StatusId>);
    let mut open_task_id = use_signal(|| None::<u32>);
    let mut shown_task_id = use_signal(|| None::<u32>);
    let mut sequence = use_signal(Vec::<u32>::new);
    let team = use_team();

    let start_new_task = use_callback(move |()| {
        is_navigation_open.set(false);
        active_page_id.set(PageId::MyTasks);
        draft_status.set(Some(NEW_TASK_STATUS));
    });
    let show_task = use_callback(move |number: u32| {
        open_task_id.set(Some(number));
        shown_task_id.set(Some(number));
    });
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(move || follow_shortcuts(script, is_palette_open, open_task_id, start_new_task));
    use_drop(move || stop_shortcuts(script));

    let navigate = use_callback(move |page_id: PageId| {
        active_page_id.set(page_id);
        is_navigation_open.set(false);
    });
    let create = use_callback(move |kind: CreateKind| {
        if kind == CreateKind::Task {
            start_new_task.call(());
            return;
        }
        navigate.call(PageId::Team);
    });
    let open_search = use_callback(move |()| {
        is_navigation_open.set(false);
        is_palette_open.set(true);
    });
    let keep_workspace = use_callback(move |_: &'static str| {});
    let open_task = use_callback(move |(number, next_sequence): (u32, Vec<u32>)| {
        sequence.set(next_sequence);
        show_task.call(number);
    });
    let patch_task = use_callback(move |(number, patch): (u32, TaskPatch)| {
        tasks.with_mut(|current| patch_in(current, number, patch));
    });
    let comment_on_task = use_callback(move |(number, comment): (u32, FeedItem)| {
        tasks.with_mut(|current| comment_in(current, number, comment));
    });
    let create_my_task = use_callback(move |(status, title): (StatusId, String)| {
        add_task(tasks, status, title, vec![CURRENT_USER_ID]);
    });
    let create_board_task = use_callback(move |(lane, title): (LaneId, String)| {
        add_task(tasks, lane, title, Vec::new())
    });
    let apply_columns = use_callback(move |columns: Columns| {
        let next = tasks_in_columns_of(&tasks.peek(), &columns);
        tasks.set(next);
    });
    let open_inbox_item = use_callback(move |item_id: &'static str| {
        let item = item_of(&inbox.peek(), item_id);
        inbox.with_mut(|items| set_unread(items, item_id, false));
        let Some(item) = item else {
            return;
        };
        let number = item.task_number;
        let has_task = has_task_numbered(&tasks.peek(), number);
        if !has_task {
            return;
        }
        let next_sequence = inbox_sequence_of(&inbox.peek(), &tasks.peek());
        open_task.call((number, next_sequence));
    });
    let toggle_read = use_callback(move |item_id: &'static str| {
        let item = item_of(&inbox.peek(), item_id);
        let Some(item) = item else {
            return;
        };
        inbox.with_mut(|items| set_unread(items, item_id, !item.is_unread));
    });
    let archive = use_callback(move |item_id: &'static str| {
        inbox.with_mut(|items| items.retain(|item| item.id != item_id));
    });
    let read_all = use_callback(move |()| inbox.with_mut(|items| mark_all_read(items)));

    let current_page_id = active_page_id();
    let workspace = &WORKSPACES[0];
    let active_page = nav_item_of(current_page_id);
    let ancestor = ancestor_of(current_page_id);
    let me = current_person();
    let my_tasks = my_tasks_of(&tasks.read());
    let counts = PageCounts {
        inbox: unread_count_of(&inbox.read()),
        my_tasks: open_count_of(&my_tasks),
    };
    let is_hidden = is_sidebar_hidden();
    let content_class = sidebar_content_class_of(is_hidden);
    rsx! {
        div { class: "bg-sidebar text-foreground flex h-dvh min-h-0 w-full md:p-2",
            aside { aria_label: "Sidebar", class: "hidden shrink-0 md:block",
                AnimatedSize {
                    axis: SizeAxis::Width,
                    inert: is_hidden,
                    class: "m-0 h-full",
                    content_class,
                    div { class: "h-full w-60 pr-2",
                        AppSidebar {
                            workspaces: WORKSPACES,
                            workspace,
                            on_workspace_change: keep_workspace,
                            groups: NAV_GROUPS,
                            active_page_id: current_page_id,
                            counts,
                            person: me,
                            on_navigate: navigate,
                            on_open_search: open_search,
                            on_create: create,
                            on_hide: move |()| is_sidebar_hidden.set(true),
                        }
                    }
                }
            }
            Sheet {
                open: is_navigation_open(),
                on_open_change: move |next: bool| is_navigation_open.set(next),
                SheetContent {
                    side: SheetSide::Left,
                    show_close_button: false,
                    class: "bg-sidebar w-72 gap-0 p-2",
                    SheetTitle { class: "sr-only", "Navigation" }
                    AppSidebar {
                        workspaces: WORKSPACES,
                        workspace,
                        on_workspace_change: keep_workspace,
                        groups: NAV_GROUPS,
                        active_page_id: current_page_id,
                        counts,
                        person: me,
                        on_navigate: navigate,
                        on_open_search: open_search,
                        on_create: create,
                    }
                }
            }
            main { class: MAIN,
                TopBar {
                    page: active_page,
                    ancestor,
                    people: &PEOPLE[..],
                    is_sidebar_hidden: is_hidden,
                    on_show_sidebar: move |()| is_sidebar_hidden.set(false),
                    on_open_navigation: move |()| is_navigation_open.set(true),
                    InboxPopover {
                        items: inbox,
                        on_mark_all_read: read_all,
                        on_open: open_inbox_item,
                        on_toggle_read: toggle_read,
                        on_archive: archive,
                    }
                }
                if current_page_id == PageId::Inbox {
                    InboxPage {
                        items: inbox,
                        on_mark_all_read: read_all,
                        on_open: open_inbox_item,
                        on_toggle_read: toggle_read,
                        on_archive: archive,
                    }
                }
                if current_page_id == PageId::MyTasks {
                    TaskListPage {
                        tasks: my_tasks,
                        open_task_id: open_task_id(),
                        draft_status: draft_status(),
                        on_draft_status_change: move |next: Option<StatusId>| draft_status.set(next),
                        on_open_task: open_task,
                        on_patch_task: patch_task,
                        on_create_task: create_my_task,
                    }
                }
                if current_page_id == PageId::Board {
                    BoardPage {
                        tasks,
                        on_columns_change: apply_columns,
                        on_create_task: create_board_task,
                    }
                }
                if current_page_id == PageId::Team {
                    TeamPage { team }
                }
            }
            TaskDrawer {
                tasks,
                sequence,
                open_task_id,
                shown_task_id,
                on_open_task: show_task,
                on_close: move |()| open_task_id.set(None),
                on_patch: patch_task,
                on_comment: comment_on_task,
            }
            CommandPalette {
                open: is_palette_open(),
                on_open_change: move |next: bool| is_palette_open.set(next),
                groups: NAV_GROUPS,
                on_navigate: navigate,
                on_create_task: start_new_task,
            }
        }
    }
}

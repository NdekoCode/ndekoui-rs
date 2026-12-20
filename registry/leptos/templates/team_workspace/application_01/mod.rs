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

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement};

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

const FIELD_SELECTOR: &str = "input, textarea, select";

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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
    tasks: RwSignal<Vec<Task>>,
    status: StatusId,
    title: String,
    assignee_ids: Vec<&'static str>,
) -> String {
    let number = tasks.with_untracked(|current| next_number_of(current));
    let task = new_task_of(number, status, title, assignee_ids);
    let task_id = task.id.clone();
    tasks.update(|current| current.insert(0, task));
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

fn sidebar_content_class_of(is_hidden: bool) -> String {
    if is_hidden {
        return "h-full p-0 w-0".to_string();
    }
    "h-full p-0".to_string()
}

fn is_typing_target(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Ok(element) = target.dyn_into::<HtmlElement>() else {
        return false;
    };
    let matched = element.matches(FIELD_SELECTOR);
    let is_field = matched.unwrap_or(false);
    is_field || element.is_content_editable()
}

/// Whether the key is ⌘K or Ctrl+K.
fn is_palette_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_k_key = lower_key == "k";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_k_key && has_modifier
}

/// Whether the key is a bare C, pressed outside a field.
fn is_create_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_c_key = lower_key == "c";
    let has_command = event.meta_key() || event.ctrl_key();
    let has_modifier = has_command || event.alt_key();
    let is_typing = is_typing_target(event.target());
    let is_bare_c = is_c_key && !has_modifier;
    is_bare_c && !is_typing
}

/// A team workspace: a sidebar with search, quick create and an account menu, an inbox in the
/// top bar, my tasks as a grouped list, a board whose lanes set each task's status, the team
/// page, and a task drawer over every page. ⌘K opens the command palette and C starts a task.
#[component]
pub fn Application01() -> impl IntoView {
    let active_page_id = RwSignal::new(PageId::MyTasks);
    let is_sidebar_hidden = RwSignal::new(false);
    let is_navigation_open = RwSignal::new(false);
    let is_palette_open = RwSignal::new(false);
    let tasks = RwSignal::new(first_tasks());
    let inbox = RwSignal::new(INBOX.to_vec());
    let draft_status = RwSignal::new(None::<StatusId>);
    let open_task_id = RwSignal::new(None::<u32>);
    let shown_task_id = RwSignal::new(None::<u32>);
    let sequence = RwSignal::new(Vec::<u32>::new());
    let team = use_team();

    let workspace = &WORKSPACES[0];
    let active_page = Signal::derive(move || nav_item_of(active_page_id.get()));
    let ancestor = Signal::derive(move || ancestor_of(active_page_id.get()));
    let me = current_person();
    let my_tasks = Memo::new(move |_| tasks.with(|all| my_tasks_of(all)));
    let counts = Signal::derive(move || {
        let unread = inbox.with(|items| unread_count_of(items));
        let my_open = my_tasks.with(|mine| open_count_of(mine));
        PageCounts {
            inbox: unread,
            my_tasks: my_open,
        }
    });

    let start_new_task = Callback::new(move |()| {
        is_navigation_open.set(false);
        active_page_id.set(PageId::MyTasks);
        draft_status.set(Some(NEW_TASK_STATUS));
    });
    let show_task = Callback::new(move |number: u32| {
        open_task_id.set(Some(number));
        shown_task_id.set(Some(number));
    });

    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        let shortcuts = window_event_listener(ev::keydown, move |event| {
            if is_palette_shortcut(&event) {
                event.prevent_default();
                is_palette_open.update(|is_open| *is_open = !*is_open);
                return;
            }
            let is_drawer_open = open_task_id.with_untracked(Option::is_some);
            if is_drawer_open {
                return;
            }
            if is_create_shortcut(&event) {
                event.prevent_default();
                start_new_task.run(());
            }
        });
        on_cleanup(move || shortcuts.remove());
    });

    let navigate = Callback::new(move |page_id: PageId| {
        active_page_id.set(page_id);
        is_navigation_open.set(false);
    });
    let create = Callback::new(move |kind: CreateKind| {
        if kind == CreateKind::Task {
            start_new_task.run(());
            return;
        }
        navigate.run(PageId::Team);
    });
    let open_search = Callback::new(move |()| {
        is_navigation_open.set(false);
        is_palette_open.set(true);
    });
    let keep_workspace = Callback::new(move |_: &'static str| {});
    let hide_sidebar = Callback::new(move |()| is_sidebar_hidden.set(true));
    let show_sidebar = Callback::new(move |()| is_sidebar_hidden.set(false));
    let open_navigation = Callback::new(move |()| is_navigation_open.set(true));
    let change_navigation = Callback::new(move |next: bool| is_navigation_open.set(next));
    let change_palette = Callback::new(move |next: bool| is_palette_open.set(next));
    let change_draft_status = Callback::new(move |next: Option<StatusId>| draft_status.set(next));
    let open_task = Callback::new(move |(number, next_sequence): (u32, Vec<u32>)| {
        sequence.set(next_sequence);
        show_task.run(number);
    });
    let close_drawer = Callback::new(move |()| open_task_id.set(None));
    let patch_task = Callback::new(move |(number, patch): (u32, TaskPatch)| {
        tasks.update(|current| patch_in(current, number, patch));
    });
    let comment_on_task = Callback::new(move |(number, comment): (u32, FeedItem)| {
        tasks.update(|current| comment_in(current, number, comment));
    });
    let create_my_task = Callback::new(move |(status, title): (StatusId, String)| {
        add_task(tasks, status, title, vec![CURRENT_USER_ID]);
    });
    let create_board_task = Callback::new(move |(lane, title): (LaneId, String)| {
        add_task(tasks, lane, title, Vec::new())
    });
    let apply_columns = Callback::new(move |columns: Columns| {
        tasks.update(|current| *current = tasks_in_columns_of(current, &columns));
    });
    let open_inbox_item = Callback::new(move |item_id: &'static str| {
        let item = inbox.with_untracked(|items| item_of(items, item_id));
        inbox.update(|items| set_unread(items, item_id, false));
        let Some(item) = item else {
            return;
        };
        let number = item.task_number;
        let has_task = tasks.with_untracked(|all| has_task_numbered(all, number));
        if !has_task {
            return;
        }
        let items = inbox.get_untracked();
        let next_sequence = tasks.with_untracked(|all| inbox_sequence_of(&items, all));
        open_task.run((number, next_sequence));
    });
    let toggle_read = Callback::new(move |item_id: &'static str| {
        let item = inbox.with_untracked(|items| item_of(items, item_id));
        let Some(item) = item else {
            return;
        };
        inbox.update(|items| set_unread(items, item_id, !item.is_unread));
    });
    let archive = Callback::new(move |item_id: &'static str| {
        inbox.update(|items| items.retain(|item| item.id != item_id));
    });
    let read_all = Callback::new(move |()| inbox.update(|items| mark_all_read(items)));

    let content_class = Signal::derive(move || sidebar_content_class_of(is_sidebar_hidden.get()));
    let is_sidebar_inert = move || is_sidebar_hidden.get();

    let sidebar = view! {
        <aside aria-label="Sidebar" class="hidden shrink-0 md:block">
            <AnimatedSize
                axis=SizeAxis::Width
                class="m-0 h-full"
                content_class=content_class
                attr:inert=is_sidebar_inert
            >
                <div class="h-full w-60 pr-2">
                    <AppSidebar
                        workspaces=WORKSPACES
                        workspace=workspace
                        on_workspace_change=keep_workspace
                        groups=NAV_GROUPS
                        active_page_id=active_page_id
                        counts=counts
                        person=me
                        on_navigate=navigate
                        on_open_search=open_search
                        on_create=create
                        on_hide=hide_sidebar
                    />
                </div>
            </AnimatedSize>
        </aside>
    }
    .into_any();
    let navigation_sheet = view! {
        <Sheet open=is_navigation_open on_open_change=change_navigation>
            <SheetContent
                side=SheetSide::Left
                show_close_button=false
                class="bg-sidebar w-72 gap-0 p-2"
            >
                <SheetTitle class="sr-only">"Navigation"</SheetTitle>
                <AppSidebar
                    workspaces=WORKSPACES
                    workspace=workspace
                    on_workspace_change=keep_workspace
                    groups=NAV_GROUPS
                    active_page_id=active_page_id
                    counts=counts
                    person=me
                    on_navigate=navigate
                    on_open_search=open_search
                    on_create=create
                />
            </SheetContent>
        </Sheet>
    }
    .into_any();
    let top_bar = view! {
        <TopBar
            page=active_page
            ancestor=ancestor
            people=&PEOPLE[..]
            is_sidebar_hidden=is_sidebar_hidden
            on_show_sidebar=show_sidebar
            on_open_navigation=open_navigation
        >
            <InboxPopover
                items=inbox
                on_mark_all_read=read_all
                on_open=open_inbox_item
                on_toggle_read=toggle_read
                on_archive=archive
            />
        </TopBar>
    }
    .into_any();
    let pages = view! {
        <Show when=move || active_page_id.get() == PageId::Inbox>
            <InboxPage
                items=inbox
                on_mark_all_read=read_all
                on_open=open_inbox_item
                on_toggle_read=toggle_read
                on_archive=archive
            />
        </Show>
        <Show when=move || active_page_id.get() == PageId::MyTasks>
            <TaskListPage
                tasks=my_tasks
                open_task_id=open_task_id
                draft_status=draft_status
                on_draft_status_change=change_draft_status
                on_open_task=open_task
                on_patch_task=patch_task
                on_create_task=create_my_task
            />
        </Show>
        <Show when=move || active_page_id.get() == PageId::Board>
            <BoardPage
                tasks=tasks
                on_columns_change=apply_columns
                on_create_task=create_board_task
            />
        </Show>
        <Show when=move || active_page_id.get() == PageId::Team>
            <TeamPage team=team />
        </Show>
    }
    .into_any();
    view! {
        <div class="bg-sidebar text-foreground flex h-dvh min-h-0 w-full md:p-2">
            {sidebar}
            {navigation_sheet}
            <main class=MAIN>
                {top_bar}
                {pages}
            </main>
            <TaskDrawer
                tasks=tasks
                sequence=sequence
                open_task_id=open_task_id
                shown_task_id=shown_task_id
                on_open_task=show_task
                on_close=close_drawer
                on_patch=patch_task
                on_comment=comment_on_task
            />
            <CommandPalette
                open=is_palette_open
                on_open_change=change_palette
                groups=NAV_GROUPS
                on_navigate=navigate
                on_create_task=start_new_task
            />
        </div>
    }
}

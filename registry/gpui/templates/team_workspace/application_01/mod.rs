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

use gpui::Role;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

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

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .md(|look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

const PALETTE_SHORTCUT: &str = "palette";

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

fn add_task(
    tasks: Signal<Vec<Task>>,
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

fn sidebar_content_look_of(is_hidden: bool) -> Look {
    if is_hidden {
        return Look::new().h_full().p_0().w_0();
    }
    Look::new().h_full().p_0()
}

fn follow_shortcuts(
    script: CopyValue<Option<Script>>,
    is_palette_open: Signal<bool>,
    open_task_id: Signal<Option<u32>>,
    start_new_task: Callback<()>,
) {
    let running = follow_shortcuts_script();
    script.set(Some(running));
    spawn(run_shortcuts(
        running,
        is_palette_open,
        open_task_id,
        start_new_task,
    ));
}

async fn run_shortcuts(
    script: Script,
    is_palette_open: Signal<bool>,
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

fn stop_shortcuts(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

pub struct Application01 {
    key: Key,
}

component!(Application01);
ndekoui_gpui::default_new!(Application01);

#[allow(dead_code)]
impl Application01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_page_id = use_signal(window, cx, || PageId::MyTasks);
        let is_sidebar_hidden = use_signal(window, cx, || false);
        let is_navigation_open = use_signal(window, cx, || false);
        let is_palette_open = use_signal(window, cx, || false);
        let tasks = use_signal(window, cx, first_tasks);
        let inbox = use_signal(window, cx, || INBOX.to_vec());
        let draft_status = use_signal(window, cx, || None::<StatusId>);
        let open_task_id = use_signal(window, cx, || None::<u32>);
        let shown_task_id = use_signal(window, cx, || None::<u32>);
        let sequence = use_signal(window, cx, Vec::<u32>::new);
        let team = use_team(window, cx);

        let start_new_task = use_callback(window, cx, {
            let active_page_id = active_page_id.clone();
            let draft_status = draft_status.clone();
            let is_navigation_open = is_navigation_open.clone();
            move |()| {
                is_navigation_open.set(false);
                active_page_id.set(PageId::MyTasks);
                draft_status.set(Some(NEW_TASK_STATUS));
            }
        });
        let show_task = use_callback(window, cx, {
            let open_task_id = open_task_id.clone();
            let shown_task_id = shown_task_id.clone();
            move |number: u32| {
                open_task_id.set(Some(number));
                shown_task_id.set(Some(number));
            }
        });
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let is_palette_open = is_palette_open.clone();
            let open_task_id = open_task_id.clone();
            let script = script.clone();
            let start_new_task = start_new_task.clone();
            move || {
                follow_shortcuts(
                    script,
                    is_palette_open,
                    open_task_id,
                    start_new_task.clone(),
                )
            }
        });
        use_drop(window, cx, move || stop_shortcuts(script));

        let navigate = use_callback(window, cx, {
            let active_page_id = active_page_id.clone();
            let is_navigation_open = is_navigation_open.clone();
            move |page_id: PageId| {
                active_page_id.set(page_id);
                is_navigation_open.set(false);
            }
        });
        let create = use_callback(window, cx, {
            let navigate = navigate.clone();
            let start_new_task = start_new_task.clone();
            move |kind: CreateKind| {
                if kind == CreateKind::Task {
                    start_new_task.call(());
                    return;
                }
                navigate.call(PageId::Team);
            }
        });
        let open_search = use_callback(window, cx, {
            let is_navigation_open = is_navigation_open.clone();
            let is_palette_open = is_palette_open.clone();
            move |()| {
                is_navigation_open.set(false);
                is_palette_open.set(true);
            }
        });
        let keep_workspace = use_callback(window, cx, move |_: &'static str| {});
        let open_task = use_callback(window, cx, {
            let sequence = sequence.clone();
            let show_task = show_task.clone();
            move |(number, next_sequence): (u32, Vec<u32>)| {
                sequence.set(next_sequence);
                show_task.call(number);
            }
        });
        let patch_task = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |(number, patch): (u32, TaskPatch)| {
                tasks.with_mut(|current| patch_in(current, number, patch));
            }
        });
        let comment_on_task = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |(number, comment): (u32, FeedItem)| {
                tasks.with_mut(|current| comment_in(current, number, comment));
            }
        });
        let create_my_task = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |(status, title): (StatusId, String)| {
                add_task(tasks, status, title, vec![CURRENT_USER_ID]);
            }
        });
        let create_board_task = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |(lane, title): (LaneId, String)| add_task(tasks, lane, title, Vec::new())
        });
        let apply_columns = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |columns: Columns| {
                let next = tasks_in_columns_of(&tasks.peek(), &columns);
                tasks.set(next);
            }
        });
        let open_inbox_item = use_callback(window, cx, {
            let inbox = inbox.clone();
            let open_task = open_task.clone();
            let tasks = tasks.clone();
            move |item_id: &'static str| {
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
            }
        });
        let toggle_read = use_callback(window, cx, {
            let inbox = inbox.clone();
            move |item_id: &'static str| {
                let item = item_of(&inbox.peek(), item_id);
                let Some(item) = item else {
                    return;
                };
                inbox.with_mut(|items| set_unread(items, item_id, !item.is_unread));
            }
        });
        let archive = use_callback(window, cx, {
            let inbox = inbox.clone();
            move |item_id: &'static str| {
                inbox.with_mut(|items| items.retain(|item| item.id != item_id));
            }
        });
        let read_all = use_callback(window, cx, {
            let inbox = inbox.clone();
            move |()| inbox.with_mut(|items| mark_all_read(items))
        });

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
        let content_look = sidebar_content_look_of(is_hidden);
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h_0()
                    .w_full()
                    .md(|look| look.p_2()),
            )
            .child(
                div()
                    .look(Look::new().hidden().flex_shrink_0().md(|look| look.block()))
                    .role(Role::Complementary)
                    .aria_label("Sidebar")
                    .child(
                        AnimatedSize::new()
                            .look(Look::new().m_0().h_full())
                            .axis(SizeAxis::Width)
                            .inert(is_hidden)
                            .content_look(content_look)
                            .child(
                                div().look(Look::new().h_full().w(rems(15.0)).pr_2()).child(
                                    AppSidebar::new(
                                        WORKSPACES,
                                        workspace,
                                        NAV_GROUPS,
                                        current_page_id,
                                        counts,
                                        me,
                                    )
                                    .on_workspace_change({
                                        let keep_workspace = keep_workspace.clone();
                                        move |event| keep_workspace.call(event)
                                    })
                                    .on_navigate({
                                        let navigate = navigate.clone();
                                        move |event| navigate.call(event)
                                    })
                                    .on_open_search({
                                        let open_search = open_search.clone();
                                        move |event| open_search.call(event)
                                    })
                                    .on_create({
                                        let create = create.clone();
                                        move |event| create.call(event)
                                    })
                                    .on_hide({
                                        let is_sidebar_hidden = is_sidebar_hidden.clone();
                                        move |()| is_sidebar_hidden.set(true)
                                    }),
                                ),
                            ),
                    ),
            )
            .child(
                Sheet::new()
                    .open(is_navigation_open())
                    .on_open_change({
                        let is_navigation_open = is_navigation_open.clone();
                        move |next: bool| is_navigation_open.set(next)
                    })
                    .child(
                        SheetContent::new()
                            .look(Look::new().bg(theme().sidebar).w_72().gap_0().p_2())
                            .side(SheetSide::Left)
                            .show_close_button(false)
                            .child(
                                SheetTitle::new()
                                    .look(Look::new().sr_only())
                                    .child("Navigation"),
                            )
                            .child(
                                AppSidebar::new(
                                    WORKSPACES,
                                    workspace,
                                    NAV_GROUPS,
                                    current_page_id,
                                    counts,
                                    me,
                                )
                                .on_workspace_change(move |event| keep_workspace.call(event))
                                .on_navigate({
                                    let navigate = navigate.clone();
                                    move |event| navigate.call(event)
                                })
                                .on_open_search(move |event| open_search.call(event))
                                .on_create(move |event| create.call(event)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(main_look())
                    .role(Role::Main)
                    .child(
                        TopBar::new(active_page, &PEOPLE[..])
                            .when_some(ancestor, |parent, ancestor| parent.ancestor(ancestor))
                            .is_sidebar_hidden(is_hidden)
                            .on_show_sidebar(move |()| is_sidebar_hidden.set(false))
                            .on_open_navigation(move |()| is_navigation_open.set(true))
                            .child(
                                InboxPopover::new(inbox)
                                    .on_mark_all_read({
                                        let read_all = read_all.clone();
                                        move |event| read_all.call(event)
                                    })
                                    .on_open({
                                        let open_inbox_item = open_inbox_item.clone();
                                        move |event| open_inbox_item.call(event)
                                    })
                                    .on_toggle_read({
                                        let toggle_read = toggle_read.clone();
                                        move |event| toggle_read.call(event)
                                    })
                                    .on_archive({
                                        let archive = archive.clone();
                                        move |event| archive.call(event)
                                    }),
                            ),
                    )
                    .when(current_page_id == PageId::Inbox, |parent| {
                        parent.child(
                            InboxPage::new(inbox)
                                .on_mark_all_read(move |event| read_all.call(event))
                                .on_open(move |event| open_inbox_item.call(event))
                                .on_toggle_read(move |event| toggle_read.call(event))
                                .on_archive(move |event| archive.call(event)),
                        )
                    })
                    .when(current_page_id == PageId::MyTasks, |parent| {
                        parent.child(
                            TaskListPage::new(my_tasks)
                                .when_some(open_task_id(), |parent, open_task_id| {
                                    parent.open_task_id(open_task_id)
                                })
                                .when_some(draft_status(), |parent, draft_status| {
                                    parent.draft_status(draft_status)
                                })
                                .on_draft_status_change(move |next: Option<StatusId>| {
                                    draft_status.set(next)
                                })
                                .on_open_task(move |event| open_task.call(event))
                                .on_patch_task({
                                    let patch_task = patch_task.clone();
                                    move |event| patch_task.call(event)
                                })
                                .on_create_task(move |event| create_my_task.call(event)),
                        )
                    })
                    .when(current_page_id == PageId::Board, |parent| {
                        parent.child(
                            BoardPage::new(tasks, move |event| create_board_task.call(event))
                                .on_columns_change(move |event| apply_columns.call(event)),
                        )
                    })
                    .when(current_page_id == PageId::Team, |parent| {
                        parent.child(TeamPage::new(team))
                    }),
            )
            .child(
                TaskDrawer::new(tasks, sequence, open_task_id, shown_task_id)
                    .on_open_task(move |event| show_task.call(event))
                    .on_close(move |()| open_task_id.set(None))
                    .on_patch(move |event| patch_task.call(event))
                    .on_comment(move |event| comment_on_task.call(event)),
            )
            .child(
                CommandPalette::new(NAV_GROUPS)
                    .open(is_palette_open())
                    .on_open_change(move |next: bool| is_palette_open.set(next))
                    .on_navigate(move |event| navigate.call(event))
                    .on_create_task(move |event| start_new_task.call(event)),
            )
    }
}

pub(super) fn follow_shortcuts_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_palette = pressed.has_command() && pressed.is_letter("k");
            if is_palette {
                let _ = item.send("palette".to_string());
                return true;
            }
            let is_create = pressed.is_bare() && pressed.is_letter("c");
            let is_wanted = is_create && !pressed.is_typing;
            if is_wanted {
                let _ = item.send("create".to_string());
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}

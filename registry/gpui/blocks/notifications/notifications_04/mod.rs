pub mod data;
pub mod glyphs;
pub mod inbox_list;
pub mod motion_parts;
pub mod notification_detail;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronRightIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::{INBOX, InboxFilter, InboxItem, NotificationKind, WORKSPACE_NAME};
use self::inbox_list::InboxList;
use self::notification_detail::NotificationDetail;

const FIRST_ID: &str = INBOX[0].id;

const UNDO_VISIBLE_MS: u64 = 6000;

fn list_pane_look() -> Look {
    Look::new()
        .hairline_r()
        .border_color(theme().border)
        .relative()
        .min_h_0()
        .w_full()
        .flex_col()
        .md(|look| look.flex().w(rems(23.0)).flex_shrink_0())
}

fn detail_pane_look() -> Look {
    Look::new()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .md(|look| look.block())
}

const PILL_ARRIVE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PILL_LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const PILL_OFFSET: f64 = 8.0;

const PILL_SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    ..Target::NONE
};

const PILL_RISE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(PILL_OFFSET),
        ..Target::NONE
    },
    animate: PILL_SHOWN,
    exit: Target {
        opacity: Some(0.0),
        y: Some(PILL_OFFSET),
        ..Target::NONE
    },
    transition: PILL_ARRIVE,
    delay: 0.0,
    exit_transition: PILL_LEAVE,
    exit_delay: 0.0,
};

const PILL_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: PILL_SHOWN,
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PILL_ARRIVE,
    delay: 0.0,
    exit_transition: PILL_LEAVE,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, PartialEq)]
struct Archived {
    item: InboxItem,
    index: usize,
}

#[derive(Clone, PartialEq)]
pub struct Reply {
    pub number: usize,
    pub item_id: &'static str,
    pub text: String,
}

fn set_read(items: &mut [InboxItem], item_id: &str, is_unread: bool) {
    for item in items.iter_mut() {
        if item.id == item_id {
            item.is_unread = is_unread;
        }
    }
}

fn flip_read(items: &mut [InboxItem], item_id: &str) {
    for item in items.iter_mut() {
        if item.id == item_id {
            item.is_unread = !item.is_unread;
        }
    }
}

fn mark_all_read(items: &mut [InboxItem]) {
    for item in items.iter_mut() {
        item.is_unread = false;
    }
}

fn initial_items() -> Vec<InboxItem> {
    let mut items = INBOX.to_vec();
    set_read(&mut items, FIRST_ID, false);
    items
}

fn is_visible(item: &InboxItem, filter: InboxFilter, selected_id: Option<&str>) -> bool {
    if filter == InboxFilter::Mentions {
        return matches!(item.kind, NotificationKind::Mention { .. });
    }
    if filter == InboxFilter::Unread {
        let is_selected = selected_id == Some(item.id);
        return item.is_unread || is_selected;
    }
    true
}

fn visible_of(
    items: &[InboxItem],
    filter: InboxFilter,
    selected_id: Option<&str>,
) -> Vec<InboxItem> {
    let visible = items
        .iter()
        .filter(|item| is_visible(item, filter, selected_id));
    visible.copied().collect()
}

fn item_of(items: &[InboxItem], selected_id: Option<&str>) -> Option<InboxItem> {
    let selected_id = selected_id?;
    let item = items.iter().find(|item| item.id == selected_id)?;
    Some(*item)
}

fn index_of(items: &[InboxItem], item_id: &str) -> Option<usize> {
    items.iter().position(|item| item.id == item_id)
}

fn neighbour_of(visible: &[InboxItem], item_id: &str) -> Option<&'static str> {
    let found = index_of(visible, item_id);
    let next_index = found.map_or(0, |index| index + 1);
    if let Some(next) = visible.get(next_index) {
        return Some(next.id);
    }
    let index = found?;
    let previous_index = index.checked_sub(1)?;
    let previous = visible.get(previous_index)?;
    Some(previous.id)
}

fn insert_archived(items: &mut Vec<InboxItem>, archived: Archived) {
    let index = archived.index.min(items.len());
    items.insert(index, archived.item);
}

fn add_reply(replies: &mut Vec<Reply>, item_id: &'static str, text: String) {
    let number = replies.len();
    replies.push(Reply {
        number,
        item_id,
        text,
    });
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

fn unread_label_of(count: usize) -> String {
    if count == 0 {
        return "Nothing unread".to_string();
    }
    format!("{count} unread")
}

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PILL_FADE;
    }
    PILL_RISE
}

fn list_pane_of(is_detail_open_on_phone: bool) -> Look {
    if is_detail_open_on_phone {
        return Look::new().hidden();
    }
    Look::new().flex()
}

fn detail_pane_of(is_detail_open_on_phone: bool) -> Look {
    if is_detail_open_on_phone {
        return Look::new().block();
    }
    Look::new().hidden()
}

fn key_of_archived(archived: &Archived) -> &'static str {
    archived.item.id
}

struct UndoPill {
    key: Key,
    archived: Archived,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_undo: EventHandler<()>,
}

component!(UndoPill);

impl UndoPill {
    #[track_caller]
    pub fn new(archived: Archived, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            archived,
            presence,
            motion,
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for UndoPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            archived,
            presence,
            motion,
            on_undo,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .surface_raised()
                    .absolute()
                    .left_3()
                    .right_3()
                    .bottom_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded_full()
                    .py_1()
                    .pl_4()
                    .pr_1()
                    .text_size(px(13.0)),
                presence.look(),
            ]))
            .role(Role::Status)
            .child(
                html::sentence()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child("Archived ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground).tabular())
                            .child(archived.item.task.key),
                    ),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(move |_| on_undo.call(()))
                    .child(RotateCcwIcon::new())
                    .child("Undo"),
            )
            .carried(presence)
    }
}

pub struct Notifications04 {
    key: Key,
}

component!(Notifications04);
ndekoui_gpui::default_new!(Notifications04);

#[allow(dead_code)]
impl Notifications04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notifications04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let items = use_signal(window, cx, initial_items);
        let filter = use_signal(window, cx, || InboxFilter::All);
        let selected_id = use_signal(window, cx, || Some(FIRST_ID));
        let is_detail_open_on_phone = use_signal(window, cx, || false);
        let replies = use_signal(window, cx, Vec::<Reply>::new);
        let archived = use_signal(window, cx, || None::<Archived>);
        let timers = use_timeouts(window, cx);
        let current_filter = filter();
        let current_id = selected_id();
        let visible_items = visible_of(&items.read(), current_filter, current_id);
        let selected = item_of(&items.read(), current_id);
        let unread_count = unread_count_of(&items.read());
        let unread_label = unread_label_of(unread_count);
        let pills: Vec<Archived> = archived().into_iter().collect();
        let pill_motion = pill_motion_of(should_reduce_motion());
        let pill_list = use_presence_list(window, cx, &pills, key_of_archived, PresenceMode::Sync);
        let pill_rows = pill_list.rows();
        let list_pane = list_pane_of(is_detail_open_on_phone());
        let list_look = cn([list_pane_look(), list_pane]);
        let detail_pane = detail_pane_of(is_detail_open_on_phone());
        let detail_look = cn([detail_pane_look(), detail_pane]);
        let select = {
            let is_detail_open_on_phone = is_detail_open_on_phone.clone();
            let items = items.clone();
            let selected_id = selected_id.clone();
            move |item_id: &'static str| {
                selected_id.set(Some(item_id));
                is_detail_open_on_phone.set(true);
                let mut all = items.write();
                set_read(&mut all, item_id, false);
            }
        };
        let toggle_read = {
            let items = items.clone();
            move |item_id: &'static str| {
                let mut all = items.write();
                flip_read(&mut all, item_id);
            }
        };
        let archive = {
            let archived = archived.clone();
            let filter = filter.clone();
            let items = items.clone();
            let selected_id = selected_id.clone();
            move |item_id: &'static str| {
                let Some(index) = index_of(&items.peek(), item_id) else {
                    return;
                };
                let current_id = *selected_id.peek();
                let is_selected = current_id == Some(item_id);
                if is_selected {
                    let current_filter = *filter.peek();
                    let visible = visible_of(&items.peek(), current_filter, current_id);
                    let neighbour_id = neighbour_of(&visible, item_id);
                    selected_id.set(neighbour_id);
                }
                let item = items.peek()[index];
                archived.set(Some(Archived { item, index }));
                timers.clear_all();
                timers.schedule(
                    {
                        let archived = archived.clone();
                        move || archived.set(None)
                    },
                    UNDO_VISIBLE_MS,
                );
                let mut all = items.write();
                all.retain(|entry| entry.id != item_id);
            }
        };
        let undo_archive = {
            let items = items.clone();
            move |_| {
                let Some(restored) = *archived.peek() else {
                    return;
                };
                selected_id.set(Some(restored.item.id));
                archived.set(None);
                let mut all = items.write();
                insert_archived(&mut all, restored);
            }
        };
        let read_all = move |_| {
            let mut all = items.write();
            mark_all_read(&mut all);
        };
        let reply = {
            let replies = replies.clone();
            move |(item_id, text): (&'static str, String)| {
                let mut all = replies.write();
                add_reply(&mut all, item_id, text);
            }
        };
        let back_to_list = move |_| is_detail_open_on_phone.set(false);
        let change_filter = move |next: InboxFilter| filter.set(next);
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(32.0))
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .h_11()
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Navigation)
                            .aria_label("Breadcrumb")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(WORKSPACE_NAME),
                            )
                            .child(
                                ChevronRightIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("Inbox"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(unread_label),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_0().flex_1())
                    .child(
                        div()
                            .look(list_look)
                            .role(Role::Region)
                            .aria_label("Notifications")
                            .child(
                                InboxList::new(visible_items, current_filter)
                                    .unread_count(unread_count)
                                    .when_some(current_id, |parent, selected_id| {
                                        parent.selected_id(selected_id)
                                    })
                                    .on_filter_change(change_filter)
                                    .on_select(select)
                                    .on_archive(archive)
                                    .on_mark_all_read(read_all),
                            )
                            .children(pill_rows.into_iter().map(|row| {
                                UndoPill::new(row.item, row.presence, pill_motion)
                                    .key(row.key)
                                    .on_undo(undo_archive)
                            })),
                    )
                    .child(
                        div()
                            .look(detail_look)
                            .role(Role::Region)
                            .aria_label("Selected notification")
                            .child(
                                NotificationDetail::new(replies())
                                    .when_some(selected, |parent, item| parent.item(item))
                                    .on_back(back_to_list)
                                    .on_toggle_read(toggle_read)
                                    .on_archive(archive)
                                    .on_reply(reply),
                            ),
                    ),
            )
    }
}

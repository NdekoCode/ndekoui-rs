use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    EllipsisIcon, PencilIcon, PinIcon, PinOffIcon, SearchIcon, TrashIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_layout_slide, use_presence, use_presence_list, use_row_presence, use_travel,
    use_travel_group,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::marked::{Marked, includes_query};
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{hold, key_delay_of, prefixes_of, spoken_unless};
use crate::components::motion_presets::{row_presence_of, spring_of};
use crate::components::recipes::ControlSize;
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

const HOUR_MS: i64 = 60 * 60 * 1000;

/// A fixed afternoon, 18 March 2026 at 15:00 UTC, so the groups read the
/// same in every visit.
const NOW: i64 = 1_773_846_000_000;

const START_CHAT: &str = "credit-request";

const RENAMED_TITLE: &str = "Invoice and shipping terms";

const DEMO_SEARCH: &str = "invoice";

const ROW: &str =
    "group/row relative flex h-8 items-center rounded-md transition-colors duration-150";

const OPEN_BUTTON: &str = "focus-visible:ring-ring/25 relative flex h-full min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md ps-2 pe-8 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const MENU_BUTTON: &str = "text-muted-foreground absolute end-0.5 size-7 opacity-0 transition-opacity duration-150 group-focus-within/row:opacity-100 group-hover/row:opacity-100 data-popup-open:opacity-100 pointer-coarse:opacity-100";

const RENAME_FIELD: &str = "bg-card hairline-ring ring-ring/40 focus-visible:ring-ring/25 relative h-7 w-full min-w-0 rounded-md px-2 text-[13px] outline-none focus-visible:ring-[3px]";

const HIGHLIGHT: &str =
    "bg-foreground/[0.06] dark:bg-foreground/[0.08] absolute inset-0 rounded-md";

/// Motion's default ease for a tween given only its duration.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const POP_ENTER: Transition = Transition::tween(0.15, EASE_OUT);

const POP_EXIT: Transition = Transition::tween(0.1, EASE_OUT);

/// Focuses the control the sent selector finds once the page shows it.
const FOCUS_IN: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(selector)?.focus();
});
"#;

/// Selects the text of the field that just took the focus.
const SELECT_FOCUSED: &str = r#"
document.activeElement?.select?.();
"#;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum GroupId {
    Pinned,
    Today,
    Yesterday,
    Week,
    Older,
}

#[derive(Clone, PartialEq)]
struct Conversation {
    id: &'static str,
    title: String,
    /// The last message, searched along with the title.
    preview: &'static str,
    updated_at: i64,
    is_pinned: bool,
}

/// Headings and rows in one list, so a pinned row glides to its new group
/// instead of jumping.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Entry {
    Heading(GroupId),
    Row(&'static str, GroupId),
}

#[derive(Clone, Copy, PartialEq)]
enum RowMode {
    View,
    Rename,
    Confirm,
}

#[derive(Clone, Copy, PartialEq)]
struct ListActions {
    select: Callback<&'static str>,
    pin: Callback<(&'static str, bool)>,
    start_rename: Callback<&'static str>,
    type_rename: Callback<String>,
    save_rename: Callback<()>,
    search: Callback<String>,
}

/// Runs what the rows, their menus and the search do, for a demonstration.
#[derive(Clone, Copy, PartialEq)]
struct ConversationListHandle {
    actions: CopyValue<Option<ListActions>>,
}

impl ConversationListHandle {
    fn act(&self, run: impl FnOnce(ListActions)) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        run(actions);
    }
}

fn use_list_handle() -> ConversationListHandle {
    let actions = use_hook(|| CopyValue::new(None));
    ConversationListHandle { actions }
}

/// What every row reads and runs, shared by the list.
#[derive(Clone, Copy, PartialEq)]
struct RowContext {
    conversations: Signal<Vec<Conversation>>,
    active_id: Signal<&'static str>,
    query: Signal<String>,
    tab_stop_id: Option<&'static str>,
    renaming_id: Signal<Option<&'static str>>,
    confirming_id: Signal<Option<&'static str>>,
    rename_draft: Signal<String>,
    is_demonstrated: bool,
    highlight: TravelGroup,
    select: Callback<&'static str>,
    keys: Callback<(KeyboardEvent, &'static str)>,
    start_rename: Callback<&'static str>,
    end_rename: Callback<(&'static str, Option<String>)>,
    ask_delete: Callback<&'static str>,
    cancel_delete: Callback<&'static str>,
    delete: Callback<&'static str>,
    pin_change: Callback<(&'static str, bool)>,
}

fn group_label_of(group: GroupId) -> &'static str {
    match group {
        GroupId::Pinned => "Pinned",
        GroupId::Today => "Today",
        GroupId::Yesterday => "Yesterday",
        GroupId::Week => "Previous 7 days",
        GroupId::Older => "Older",
    }
}

fn day_of(time: i64) -> i64 {
    time.div_euclid(DAY_MS)
}

fn group_of(conversation: &Conversation, now: i64) -> GroupId {
    if conversation.is_pinned {
        return GroupId::Pinned;
    }
    let age = day_of(now) - day_of(conversation.updated_at);
    if age <= 0 {
        return GroupId::Today;
    }
    if age == 1 {
        return GroupId::Yesterday;
    }
    if age <= 7 {
        return GroupId::Week;
    }
    GroupId::Older
}

fn matches_conversation(conversation: &Conversation, query: &str) -> bool {
    let text = format!("{} {}", conversation.title, conversation.preview);
    includes_query(&text, query)
}

fn entries_of(conversations: &[Conversation], now: i64, query: &str) -> Vec<Entry> {
    let matching = conversations
        .iter()
        .filter(|conversation| matches_conversation(conversation, query));
    let mut sorted: Vec<&Conversation> = matching.collect();
    sorted.sort_by_key(|conversation| (group_of(conversation, now), -conversation.updated_at));
    let mut entries = Vec::new();
    let mut last_group = None;
    for conversation in sorted {
        let group = group_of(conversation, now);
        if last_group != Some(group) {
            entries.push(Entry::Heading(group));
            last_group = Some(group);
        }
        entries.push(Entry::Row(conversation.id, group));
    }
    entries
}

fn rows_of(entries: &[Entry]) -> Vec<&'static str> {
    let mut rows = Vec::new();
    for entry in entries {
        if let Entry::Row(id, _) = entry {
            rows.push(*id);
        }
    }
    rows
}

/// The order of the list, so the rows glide only when it changes.
fn order_of(entries: &[Entry]) -> String {
    let keys = entries.iter().map(|entry| format!("{entry:?}"));
    let keys: Vec<String> = keys.collect();
    keys.join(" ")
}

fn conversation_in(conversations: &[Conversation], id: &str) -> Option<Conversation> {
    let mut found = conversations
        .iter()
        .filter(|conversation| conversation.id == id);
    found.next().cloned()
}

fn title_in(conversations: &[Conversation], id: &str) -> String {
    let Some(conversation) = conversation_in(conversations, id) else {
        return String::new();
    };
    conversation.title
}

fn is_pinned_in(conversations: &[Conversation], id: &str) -> bool {
    let found = conversation_in(conversations, id);
    found.is_some_and(|conversation| conversation.is_pinned)
}

fn row_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    "text-foreground/80 hover:bg-foreground/[0.04] hover:text-foreground"
}

fn confirm_tone_of(is_confirming: bool) -> &'static str {
    if is_confirming {
        return "bg-destructive/[0.07]";
    }
    ""
}

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin";
    }
    "Pin"
}

fn pin_icon_of(is_pinned: bool) -> Element {
    if is_pinned {
        return rsx! {
            PinOffIcon {}
        };
    }
    rsx! {
        PinIcon {}
    }
}

fn tab_index_of(is_tab_stop: bool) -> i32 {
    if is_tab_stop {
        return 0;
    }
    -1
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

fn role_of(entry: Entry) -> Option<&'static str> {
    let Entry::Heading(_) = entry else {
        return None;
    };
    Some("presentation")
}

fn next_focus_of(key: &Key, index: usize, count: usize) -> Option<usize> {
    let last = count.saturating_sub(1);
    match key {
        Key::ArrowDown => Some((index + 1).min(last)),
        Key::ArrowUp => Some(index.saturating_sub(1)),
        Key::Home => Some(0),
        Key::End => Some(last),
        _ => None,
    }
}

fn is_delete_key(key: &Key) -> bool {
    *key == Key::Delete || *key == Key::Backspace
}

/// The row that holds the single tab stop: the focused one if it is still
/// shown, else the active one, else the first.
fn tab_stop_of(
    rows: &[&'static str],
    focus_id: Option<&'static str>,
    active_id: &'static str,
) -> Option<&'static str> {
    let is_focus_shown = rows.iter().any(|row| Some(*row) == focus_id);
    if is_focus_shown {
        return focus_id;
    }
    let is_active_shown = rows.contains(&active_id);
    if is_active_shown {
        return Some(active_id);
    }
    rows.first().copied()
}

fn results_line_of(query: &str, count: usize) -> String {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if count == 0 {
        return format!("No chat matches “{trimmed}”");
    }
    count_of(count, "chat", None)
}

fn empty_line_of(query: &str) -> String {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return "No chats yet".to_string();
    }
    format!("No chat matches “{trimmed}”")
}

fn announcement_or_results(announcement: String, results: String) -> String {
    if !results.is_empty() {
        return results;
    }
    announcement
}

fn pin_message_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Pinned. It moved to the Pinned group";
    }
    "Unpinned. It went back to its day"
}

fn mode_of(id: &str, renaming_id: Option<&str>, confirming_id: Option<&str>) -> RowMode {
    if renaming_id == Some(id) {
        return RowMode::Rename;
    }
    if confirming_id == Some(id) {
        return RowMode::Confirm;
    }
    RowMode::View
}

fn pop_scale_of(should_reduce_motion: bool) -> Option<f64> {
    if should_reduce_motion {
        return None;
    }
    Some(0.6)
}

/// A small mark that comes with a change of state: the pin of a row, the
/// cross of a search.
fn pop_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = pop_scale_of(should_reduce_motion);
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            scale,
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            scale: scale.map(|_| 1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            scale,
            ..Target::NONE
        },
        transition: POP_ENTER,
        delay: 0.0,
        exit_transition: POP_EXIT,
        exit_delay: 0.0,
    }
}

fn trimmed_of(title: Option<String>) -> String {
    let Some(title) = title else {
        return String::new();
    };
    title.trim().to_string()
}

fn neighbour_of(rows: &[&'static str], index: Option<usize>) -> Option<&'static str> {
    let index = index?;
    let after = rows.get(index + 1);
    if let Some(after) = after {
        return Some(*after);
    }
    let before_index = index.checked_sub(1)?;
    rows.get(before_index).copied()
}

fn rename_in(conversations: &mut [Conversation], id: &str, title: &str) {
    for conversation in conversations.iter_mut() {
        if conversation.id == id {
            conversation.title = title.to_string();
        }
    }
}

fn pin_in(conversations: &mut [Conversation], id: &str, is_pinned: bool) {
    for conversation in conversations.iter_mut() {
        if conversation.id == id {
            conversation.is_pinned = is_pinned;
        }
    }
}

/// Focuses the control `action` names in the row `id` names, inside the
/// list the mark names, once the page shows it.
fn focus_in(list_mark: &str, id: &str, action: &str) {
    let selector = format!(
        "[data-ndekoui-chats=\"{list_mark}\"] [data-row=\"{id}\"] [data-action=\"{action}\"]"
    );
    let script = document::eval(FOCUS_IN);
    let _ = script.send(selector);
}

/// The highlight under the open chat, gliding from the one opened before.
#[component]
fn Highlight(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
            aria_hidden: "true",
            class: HIGHLIGHT,
        }
    }
}

/// Mounted for each rename; Enter or leaving saves, Escape keeps the old
/// title.
#[component]
fn RenameField(
    draft: Signal<String>,
    on_end: Callback<Option<String>>,
    takes_focus: bool,
) -> Element {
    let mut draft = draft;
    let mut is_done = use_hook(|| CopyValue::new(false));
    let mut end = move |next: Option<String>| {
        if is_done.cloned() {
            return;
        }
        is_done.set(true);
        on_end.call(next);
    };
    let handle_keys = move |event: KeyboardEvent| {
        event.stop_propagation();
        let key = event.key();
        if key == Key::Enter {
            event.prevent_default();
            end(Some(draft.cloned()));
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            end(None);
        }
    };
    let focus_on_mount = move |event: MountedEvent| {
        if !takes_focus {
            return;
        }
        spawn(async move {
            let _ = event.set_focus(true).await;
        });
    };
    rsx! {
        input {
            "data-rename-field": "",
            value: draft(),
            oninput: move |event: FormEvent| draft.set(event.value()),
            onkeydown: handle_keys,
            onpointerdown: move |event: PointerEvent| event.stop_propagation(),
            onblur: move |_| end(Some(draft.cloned())),
            onfocus: move |_| {
                document::eval(SELECT_FOCUSED);
            },
            onmounted: focus_on_mount,
            aria_label: "Rename the chat",
            class: RENAME_FIELD,
        }
    }
}

/// Asks before a chat goes; Escape keeps it.
#[component]
fn ConfirmDelete(id: &'static str, context: RowContext) -> Element {
    let title = title_in(&context.conversations.read(), id);
    let handle_keys = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        context.cancel_delete.call(id);
    };
    rsx! {
        div {
            role: "group",
            aria_label: "Delete “{title}”?",
            onkeydown: handle_keys,
            class: "flex w-full min-w-0 items-center gap-1.5 ps-2 pe-0.5",
            p { class: "text-destructive-ink min-w-0 flex-1 truncate text-xs", "Delete this chat?" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Destructive,
                size: ButtonSize::Sm,
                "data-action": "confirm-delete",
                onclick: move |_| context.delete.call(id),
                class: "h-6 px-2",
                "Delete"
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| context.cancel_delete.call(id),
                class: "h-6 px-2",
                "Cancel"
            }
        }
    }
}

/// The chat's title, pin and menu, as the row shows it most of the time.
#[component]
fn RowView(id: &'static str, group: GroupId, context: RowContext) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let pin_pop = pop_of(should_reduce_motion());
    let title = title_in(&context.conversations.read(), id);
    let is_pinned = is_pinned_in(&context.conversations.read(), id);
    let is_active = (context.active_id)() == id;
    let is_tab_stop = context.tab_stop_id == Some(id);
    let tab_index = tab_index_of(is_tab_stop);
    let pin = use_presence(is_pinned, pin_pop);
    let open_class = cn(&[OPEN_BUTTON, row_tone_of(is_active)]);
    let query = context.query.cloned();
    let menu_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        MENU_BUTTON,
    ]);
    let group_word = group_label_of(group);
    rsx! {
        button {
            r#type: "button",
            "data-action": "open",
            tabindex: tab_index,
            aria_current: current_of(is_active),
            aria_keyshortcuts: "F2 Delete",
            onclick: move |_| context.select.call(id),
            onkeydown: move |event: KeyboardEvent| context.keys.call((event, id)),
            class: open_class,
            if pin.is_mounted() {
                span {
                    class: "flex shrink-0",
                    style: pin.style(),
                    "data-ndekoui-presence": pin.mark(),
                    onmounted: move |mounted| pin.on_mounted(mounted),
                    PinIcon { class: "text-muted-foreground size-3.5" }
                }
            }
            span { class: "truncate",
                Marked { text: title.clone(), query }
            }
            span { class: "sr-only", ", {group_word}" }
        }
        DropdownMenu {
            DropdownMenuTrigger {
                class: menu_class,
                tabindex: tab_index,
                "data-action": "menu",
                aria_label: "More for “{title}”",
                EllipsisIcon {}
            }
            DropdownMenuContent { align: Align::End, class: "min-w-44",
                DropdownMenuItem { onclick: move |_| context.pin_change.call((id, !is_pinned)),
                    {pin_icon_of(is_pinned)}
                    {pin_label_of(is_pinned)}
                }
                DropdownMenuItem { onclick: move |_| context.start_rename.call(id),
                    PencilIcon {}
                    "Rename"
                    DropdownMenuShortcut { "F2" }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    onclick: move |_| context.ask_delete.call(id),
                    TrashIcon {}
                    "Delete"
                    DropdownMenuShortcut { "Del" }
                }
            }
        }
    }
}

/// One chat: its title and menu, its rename field, or the question before
/// it is deleted.
#[component]
fn ConversationRow(id: &'static str, group: GroupId, context: RowContext) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let spring = spring_of(should_reduce_motion());
    let renaming = (context.renaming_id)();
    let confirming = (context.confirming_id)();
    let mode = mode_of(id, renaming, confirming);
    let is_active = (context.active_id)() == id;
    let is_viewing = mode == RowMode::View;
    let shows_highlight = is_active && is_viewing;
    let is_confirming = mode == RowMode::Confirm;
    let classes = cn(&[ROW, confirm_tone_of(is_confirming)]);
    let takes_focus = !context.is_demonstrated;
    let on_end = use_callback(move |title: Option<String>| context.end_rename.call((id, title)));
    let body = match mode {
        RowMode::Rename => rsx! {
            RenameField { draft: context.rename_draft, on_end, takes_focus }
        },
        RowMode::Confirm => rsx! {
            ConfirmDelete { id, context }
        },
        RowMode::View => rsx! {
            RowView { id, group, context }
        },
    };
    rsx! {
        div { "data-row": id, class: classes,
            if shows_highlight {
                Highlight { travel: context.highlight, transition: spring }
            }
            {body}
        }
    }
}

fn heading_of(group: GroupId) -> Element {
    let label = group_label_of(group);
    rsx! {
        p {
            aria_hidden: "true",
            class: "text-muted-foreground px-2 pt-3 pb-1 text-xs font-medium",
            "{label}"
        }
    }
}

/// A heading or a chat, coming and going with its height.
#[component]
fn EntryItem(
    entry: Entry,
    presence: PresenceRow,
    motion: PresenceMotion,
    context: RowContext,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let content = match entry {
        Entry::Heading(group) => heading_of(group),
        Entry::Row(id, group) => rsx! {
            ConversationRow { id, group, context }
        },
    };
    rsx! {
        li {
            role: role_of(entry),
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            {content}
        }
    }
}

/// A chat history grouped by day, with pinned chats on top, a search that
/// marks what it finds, and rename, pin and delete on each row.
#[component]
fn ConversationList(
    conversations: Signal<Vec<Conversation>>,
    active_id: Signal<&'static str>,
    handle: ConversationListHandle,
    /// A demonstration drives the list: nothing takes the focus and nothing
    /// is read aloud.
    is_demonstrated: bool,
) -> Element {
    let mut conversations = conversations;
    let mut active_id = active_id;
    let mut query = use_signal(String::new);
    let mut focus_id = use_signal(|| None::<&'static str>);
    let mut renaming_id = use_signal(|| None::<&'static str>);
    let mut rename_draft = use_signal(String::new);
    let mut confirming_id = use_signal(|| None::<&'static str>);
    let mut announcement = use_signal(String::new);
    let mut is_list_mounted = use_signal(|| false);
    let list_mark = use_id();
    let search_id = use_id();
    let highlight = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let row_motion = row_presence_of(reduce);
    let clear_pop = pop_of(reduce);
    let spring = spring_of(reduce);
    let typed = query.cloned();
    let entries = entries_of(&conversations.read(), NOW, &typed);
    let rows = rows_of(&entries);
    let tab_stop_id = tab_stop_of(&rows, focus_id(), active_id());
    let is_empty = rows.is_empty();
    let has_query = !typed.is_empty();
    let results = results_line_of(&typed, rows.len());
    let line = announcement_or_results(announcement.cloned(), results);
    let message = spoken_unless(is_demonstrated, &line).to_string();
    let slide = use_layout_slide();
    // Measures the rows before the list below changes the page.
    slide.follow(&order_of(&entries), &spring, reduce);
    let entry_list = use_presence_list(&entries, |entry: &Entry| *entry, PresenceMode::Sync);
    let entry_rows = entry_list.rows();
    let shown_list_mark = is_list_mounted().then(|| list_mark.clone());

    let focus_mark = list_mark.clone();
    let focus_row = move |id: &'static str, action: &'static str| {
        focus_id.set(Some(id));
        if is_demonstrated {
            return;
        }
        focus_in(&focus_mark, id, action);
    };
    let mut start_rename = move |id: &'static str| {
        let title = title_in(&conversations.read(), id);
        confirming_id.set(None);
        rename_draft.set(title);
        renaming_id.set(Some(id));
        focus_id.set(Some(id));
    };
    let mut end_rename = {
        let mut focus_row = focus_row.clone();
        move |(id, title): (&'static str, Option<String>)| {
            renaming_id.set(None);
            let trimmed = trimmed_of(title);
            if !trimmed.is_empty() {
                conversations.with_mut(|all| rename_in(all, id, &trimmed));
                announcement.set(format!("Renamed to {trimmed}"));
            }
            focus_row(id, "open");
        }
    };
    let mut save_rename = {
        let mut end_rename = end_rename.clone();
        move || {
            let Some(id) = renaming_id() else {
                return;
            };
            end_rename((id, Some(rename_draft.cloned())));
        }
    };
    let mut ask_delete = {
        let mut focus_row = focus_row.clone();
        move |id: &'static str| {
            renaming_id.set(None);
            confirming_id.set(Some(id));
            focus_id.set(Some(id));
            announcement.set("Delete this chat? Enter deletes it, Escape keeps it".to_string());
            focus_row(id, "confirm-delete");
        }
    };
    let mut cancel_delete = {
        let mut focus_row = focus_row.clone();
        move |id: &'static str| {
            confirming_id.set(None);
            announcement.set("Kept the chat".to_string());
            focus_row(id, "open");
        }
    };
    let mut remove = {
        let mut focus_row = focus_row.clone();
        move |id: &'static str| {
            let typed = query.cloned();
            let shown = rows_of(&entries_of(&conversations.read(), NOW, &typed));
            let index = shown.iter().position(|row| *row == id);
            let neighbour = neighbour_of(&shown, index);
            let title = title_in(&conversations.read(), id);
            let was_active = active_id() == id;
            confirming_id.set(None);
            conversations.with_mut(|all| all.retain(|conversation| conversation.id != id));
            announcement.set(format!("Deleted “{title}”"));
            let Some(neighbour) = neighbour else {
                return;
            };
            if was_active {
                active_id.set(neighbour);
            }
            focus_row(neighbour, "open");
        }
    };
    let mut change_pin = {
        let mut focus_row = focus_row.clone();
        move |(id, is_pinned): (&'static str, bool)| {
            conversations.with_mut(|all| pin_in(all, id, is_pinned));
            announcement.set(pin_message_of(is_pinned).to_string());
            focus_row(id, "open");
        }
    };
    let mut select = move |id: &'static str| {
        focus_id.set(Some(id));
        active_id.set(id);
    };
    let mut handle_row_keys = {
        let mut ask_delete = ask_delete.clone();
        let mut focus_row = focus_row.clone();
        move |(event, id): (KeyboardEvent, &'static str)| {
            let key = event.key();
            if key == Key::F2 {
                event.prevent_default();
                start_rename(id);
                return;
            }
            if is_delete_key(&key) {
                event.prevent_default();
                ask_delete(id);
                return;
            }
            let typed = query.cloned();
            let shown = rows_of(&entries_of(&conversations.read(), NOW, &typed));
            let index = shown.iter().position(|row| *row == id).unwrap_or_default();
            let Some(next_index) = next_focus_of(&key, index, shown.len()) else {
                return;
            };
            event.prevent_default();
            let Some(next) = shown.get(next_index) else {
                return;
            };
            focus_row(next, "open");
        }
    };
    // The rename field stops its own presses and keys, so only those
    // elsewhere reach the list.
    let mut end_scripted_rename = move || {
        let is_renaming = renaming_id().is_some();
        let is_scripted = is_demonstrated && is_renaming;
        if !is_scripted {
            return;
        }
        renaming_id.set(None);
    };
    let select_callback = use_callback(move |id: &'static str| select(id));
    let pin_callback = use_callback(move |change: (&'static str, bool)| change_pin(change));
    let start_callback = use_callback(move |id: &'static str| start_rename(id));
    let end_callback = use_callback(move |end: (&'static str, Option<String>)| end_rename(end));
    let save_callback = use_callback(move |()| save_rename());
    let ask_callback = use_callback(move |id: &'static str| ask_delete(id));
    let cancel_callback = use_callback(move |id: &'static str| cancel_delete(id));
    let delete_callback = use_callback(move |id: &'static str| remove(id));
    let keys_callback =
        use_callback(move |pressed: (KeyboardEvent, &'static str)| handle_row_keys(pressed));
    let draft_callback = use_callback(move |title: String| rename_draft.set(title));
    let search_callback = use_callback(move |typed: String| query.set(typed));
    let mut kept = handle.actions;
    kept.set(Some(ListActions {
        select: select_callback,
        pin: pin_callback,
        start_rename: start_callback,
        type_rename: draft_callback,
        save_rename: save_callback,
        search: search_callback,
    }));
    let context = RowContext {
        conversations,
        active_id,
        query,
        tab_stop_id,
        renaming_id,
        confirming_id,
        rename_draft,
        is_demonstrated,
        highlight,
        select: select_callback,
        keys: keys_callback,
        start_rename: start_callback,
        end_rename: end_callback,
        ask_delete: ask_callback,
        cancel_delete: cancel_callback,
        delete: delete_callback,
        pin_change: pin_callback,
    };
    let clear_presence = use_presence(has_query, clear_pop);
    let empty_presence = use_presence(is_empty, row_motion);
    let empty_line = empty_line_of(&typed);

    rsx! {
        nav {
            aria_label: "Chat history",
            // A rename the demonstration left open ends when the person
            // acts anywhere but in its field.
            onpointerdown: move |_| end_scripted_rename(),
            onkeydown: move |_| end_scripted_rename(),
            class: "flex flex-col gap-2",
            div { class: "relative",
                label { r#for: search_id.clone(), class: "sr-only", "Search chats" }
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                Input {
                    id: search_id.clone(),
                    r#type: "search",
                    size: ControlSize::Sm,
                    value: typed,
                    on_value_change: move |next: String| query.set(next),
                    placeholder: "Search chats",
                    class: "ps-8 pe-8",
                }
                if clear_presence.is_mounted() {
                    span {
                        class: "absolute end-0.5 top-1/2 flex -translate-y-1/2",
                        style: clear_presence.style(),
                        "data-ndekoui-presence": clear_presence.mark(),
                        onmounted: move |mounted| clear_presence.on_mounted(mounted),
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Clear the search",
                            onclick: move |_| query.set(String::new()),
                            class: "text-muted-foreground size-6",
                            XIcon { class: "size-3.5" }
                        }
                    }
                }
            }
            ul {
                aria_label: "Chats",
                class: "flex flex-col",
                "data-ndekoui-slide": slide.mark(),
                "data-ndekoui-chats": shown_list_mark,
                onmounted: move |event| {
                    slide.on_mounted(event);
                    is_list_mounted.set(true);
                },
                for row in entry_rows {
                    EntryItem {
                        key: "{row.key:?}",
                        entry: row.item,
                        presence: row.presence,
                        motion: row_motion,
                        context,
                    }
                }
            }
            if empty_presence.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: empty_presence.style(),
                    "data-ndekoui-presence": empty_presence.mark(),
                    onmounted: move |mounted| empty_presence.on_mounted(mounted),
                    div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-2.5 rounded-lg px-3 py-5 text-center",
                        p { class: "text-muted-foreground text-[13px] text-balance",
                            "{empty_line}"
                        }
                        if has_query {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| query.set(String::new()),
                                "Clear the search"
                            }
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}

fn conversation(
    id: &'static str,
    title: &str,
    preview: &'static str,
    age_ms: i64,
    is_pinned: bool,
) -> Conversation {
    Conversation {
        id,
        title: title.to_string(),
        preview,
        updated_at: NOW - age_ms,
        is_pinned,
    }
}

fn starting_conversations() -> Vec<Conversation> {
    vec![
        conversation(
            "vendor-review",
            "Q3 vendor review",
            "Six lines were billed above the list price",
            2 * DAY_MS,
            true,
        ),
        conversation(
            "style-guide",
            "Writing style guide",
            "Keep vendor emails under 150 words",
            5 * DAY_MS,
            true,
        ),
        conversation(
            "credit-request",
            "Brightmoor credit request",
            "Draft ready, 186 words",
            4 * HOUR_MS,
            false,
        ),
        conversation(
            "shipping-terms",
            "Shipping terms compared",
            "Brightmoor ships within 3 working days",
            6 * HOUR_MS,
            false,
        ),
        conversation(
            "csv-import",
            "Fix the invoice CSV import",
            "The SKU column was missing",
            7 * HOUR_MS,
            false,
        ),
        conversation(
            "refund-policy",
            "Refund policy summary",
            "Store credit only, within 14 days",
            DAY_MS,
            false,
        ),
        conversation(
            "onboarding",
            "Onboarding email draft",
            "Welcome to Atlas, here is your first week",
            DAY_MS + 3 * HOUR_MS,
            false,
        ),
        conversation(
            "roadmap",
            "Atlas roadmap questions",
            "Billing settings move to the account page",
            3 * DAY_MS,
            false,
        ),
        conversation(
            "pricing-copy",
            "Pricing page copy",
            "One plan, billed monthly or yearly",
            4 * DAY_MS,
            false,
        ),
        conversation(
            "offsite",
            "Team offsite agenda",
            "Half a day for the roadmap",
            6 * DAY_MS,
            false,
        ),
    ]
}

fn typing_of(
    text: &str,
    start_after: u64,
    character_ms: u64,
    list: ConversationListHandle,
    search: bool,
) -> Vec<AutoplayStep> {
    let prefixes = prefixes_of(text);
    let typed = prefixes.into_iter().enumerate();
    let steps = typed.map(|(index, prefix)| {
        let after = key_delay_of(index, start_after, character_ms) as f64;
        AutoplayStep::new(after, move || type_into(list, search, prefix.clone()))
    });
    steps.collect()
}

/// Types into the search, or into the rename field.
fn type_into(list: ConversationListHandle, search: bool, typed: String) {
    list.act(|actions| {
        if search {
            actions.search.call(typed);
            return;
        }
        actions.type_rename.call(typed);
    });
}

/// A chat history that opens, pins, renames and searches chats on its own,
/// grouped by day with pinned chats first.
#[component]
pub fn Prompt10() -> Element {
    let mut conversations = use_signal(starting_conversations);
    let mut active_id = use_signal(|| START_CHAT);
    let list = use_list_handle();
    let mut steps = vec![
        AutoplayStep::new(1400.0, move || {
            list.act(|actions| actions.select.call("shipping-terms"))
        }),
        AutoplayStep::new(650.0, move || {
            list.act(|actions| actions.select.call("csv-import"))
        }),
        AutoplayStep::new(1000.0, move || {
            list.act(|actions| actions.pin.call(("csv-import", true)))
        }),
        AutoplayStep::new(1700.0, move || {
            list.act(|actions| actions.start_rename.call("shipping-terms"))
        }),
    ];
    steps.extend(typing_of(RENAMED_TITLE, 500, 48, list, false));
    steps.push(AutoplayStep::new(600.0, move || {
        list.act(|actions| actions.save_rename.call(()))
    }));
    steps.extend(typing_of(DEMO_SEARCH, 1200, 95, list, true));
    steps.extend([
        AutoplayStep::new(1800.0, move || type_into(list, true, String::new())),
        AutoplayStep::new(900.0, hold),
    ]);
    let options = AutoplayOptions::new().loop_after(2400.0).on_reset(move || {
        conversations.set(starting_conversations());
        active_id.set(START_CHAT);
        type_into(list, true, String::new());
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();

    rsx! {
        div {
            class: "bg-card hairline-ring ring-border flex w-full max-w-[19rem] flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ConversationList {
                conversations,
                active_id,
                handle: list,
                is_demonstrated: autoplay.is_autoplaying(),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

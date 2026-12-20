use leptos::ev;
use leptos::html::{Div, Input as InputElement, Ul};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, EventTarget, HtmlElement, HtmlUListElement};
use ndekoui_leptos::icons::{
    EllipsisIcon, PencilIcon, PinIcon, PinOffIcon, SearchIcon, TrashIcon, XIcon,
};
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    TravelGroup, use_layout_slide, use_presence, use_presence_list, use_row_presence, use_travel,
    use_travel_group,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::marked::{Marked, includes_query};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{hold, key_delay_of, prefixes_of, spoken_unless};
use crate::components::lib::motion_presets::{row_presence_of, spring_of};
use crate::components::lib::recipes::ControlSize;
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;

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

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

#[derive(Clone, Copy)]
struct ListActions {
    select: Callback<&'static str>,
    pin: Callback<(&'static str, bool)>,
    start_rename: Callback<&'static str>,
    type_rename: Callback<String>,
    save_rename: Callback<()>,
    search: Callback<String>,
}

/// Runs what the rows, their menus and the search do, for a demonstration.
#[derive(Clone, Copy)]
struct ConversationListHandle {
    actions: StoredValue<Option<ListActions>>,
}

impl Default for ConversationListHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl ConversationListHandle {
    fn act(&self, run: impl FnOnce(ListActions)) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        run(actions);
    }
}

/// What every row reads and runs, shared by the list.
#[derive(Clone, Copy)]
struct RowContext {
    conversations: RwSignal<Vec<Conversation>>,
    active_id: RwSignal<&'static str>,
    query: RwSignal<String>,
    tab_stop_id: Memo<Option<&'static str>>,
    renaming_id: RwSignal<Option<&'static str>>,
    confirming_id: RwSignal<Option<&'static str>>,
    rename_draft: RwSignal<String>,
    is_demonstrated: Signal<bool>,
    highlight: TravelGroup,
    select: Callback<&'static str>,
    keys: Callback<(ev::KeyboardEvent, &'static str)>,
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

fn pin_icon_of(is_pinned: bool) -> AnyView {
    if is_pinned {
        return view! { <PinOffIcon /> }.into_any();
    }
    view! { <PinIcon /> }.into_any()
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

fn next_focus_of(key: &str, index: usize, count: usize) -> Option<usize> {
    let last = count.saturating_sub(1);
    match key {
        "ArrowDown" => Some((index + 1).min(last)),
        "ArrowUp" => Some(index.saturating_sub(1)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

fn is_delete_key(key: &str) -> bool {
    key == "Delete" || key == "Backspace"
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

fn pop_scale_of(should_reduce_motion: bool) -> Option<f64> {
    if should_reduce_motion {
        return None;
    }
    Some(0.6)
}

fn element_of(target: Option<EventTarget>) -> Option<Element> {
    let target = target?;
    target.dyn_into::<Element>().ok()
}

fn is_in_rename_field(target: Option<EventTarget>) -> bool {
    let Some(element) = element_of(target) else {
        return true;
    };
    let field = element.closest("[data-rename-field]").ok().flatten();
    field.is_some()
}

/// Focuses the control `action` names in the row `id` names, once the page
/// shows it.
fn focus_in(list: Option<HtmlUListElement>, id: &str, action: &str) {
    let Some(list) = list else {
        return;
    };
    let selector = format!("[data-row=\"{id}\"] [data-action=\"{action}\"]");
    request_animation_frame(move || {
        let found = list.query_selector(&selector).ok().flatten();
        let Some(found) = found else {
            return;
        };
        let Ok(target) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = target.focus();
    });
}

/// The highlight under the open chat, gliding from the one opened before.
#[component]
fn Highlight(travel: TravelGroup, #[prop(into)] transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() aria-hidden="true" class=HIGHLIGHT></span> }
}

/// Mounted for each rename; Enter or leaving saves, Escape keeps the old
/// title.
#[component]
fn RenameField(
    draft: RwSignal<String>,
    on_end: Callback<Option<String>>,
    takes_focus: bool,
) -> impl IntoView {
    let is_done = StoredValue::new(false);
    let field = NodeRef::<InputElement>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(field) = field.get() else {
            return;
        };
        if takes_focus {
            let _ = field.focus();
        }
    });
    let end = move |next: Option<String>| {
        if is_done.get_value() {
            return;
        }
        is_done.set_value(true);
        on_end.run(next);
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            end(Some(draft.get_untracked()));
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            end(None);
        }
    };
    let select_all = move |_: ev::FocusEvent| {
        let Some(field) = field.get_untracked() else {
            return;
        };
        field.select();
    };
    view! {
        <input
            node_ref=field
            data-rename-field=""
            value=draft.get_untracked()
            prop:value=move || draft.get()
            on:input=move |event| draft.set(event_target_value(&event))
            on:keydown=handle_keys
            on:blur=move |_| end(Some(draft.get_untracked()))
            on:focus=select_all
            aria-label="Rename the chat"
            class=RENAME_FIELD
        />
    }
}

/// Asks before a chat goes; Escape keeps it.
#[component]
fn ConfirmDelete(id: &'static str, context: RowContext) -> impl IntoView {
    let title = move || context.conversations.with(|all| title_in(all, id));
    let label = move || format!("Delete “{}”?", title());
    let handle_keys = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        context.cancel_delete.run(id);
    };
    view! {
        <div
            role="group"
            aria-label=label
            on:keydown=handle_keys
            class="flex w-full min-w-0 items-center gap-1.5 ps-2 pe-0.5"
        >
            <p class="text-destructive-ink min-w-0 flex-1 truncate text-xs">"Delete this chat?"</p>
            <Button
                r#type="button"
                variant=ButtonVariant::Destructive
                size=ButtonSize::Sm
                attr:data-action="confirm-delete"
                on_click=Callback::new(move |_| context.delete.run(id))
                class="h-6 px-2"
            >
                "Delete"
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=Callback::new(move |_| context.cancel_delete.run(id))
                class="h-6 px-2"
            >
                "Cancel"
            </Button>
        </div>
    }
}

/// The chat's title, pin and menu, as the row shows it most of the time.
#[component]
fn RowView(id: &'static str, group: GroupId, context: RowContext) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let pin_pop = Signal::derive(move || pop_of(should_reduce_motion.get()));
    let conversation =
        Memo::new(move |_| context.conversations.with(|all| conversation_in(all, id)));
    let title = Signal::derive(move || conversation.with(title_of));
    let is_pinned = Signal::derive(move || conversation.with(is_pinned_of));
    let is_active = move || context.active_id.get() == id;
    let tab_index = Signal::derive(move || tab_index_of(context.tab_stop_id.get() == Some(id)));
    let pin = use_presence(is_pinned, pin_pop);
    let open_class = move || cn(&[OPEN_BUTTON, row_tone_of(is_active())]);
    let query = Signal::derive(move || context.query.get());
    let menu_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        MENU_BUTTON,
    ]);
    let menu_label = move || format!("More for “{}”", title.get());
    let group_word = format!(", {}", group_label_of(group));
    let toggle_pin =
        move |_: ev::MouseEvent| context.pin_change.run((id, !is_pinned.get_untracked()));
    view! {
        <button
            type="button"
            data-action="open"
            tabindex=tab_index
            aria-current=move || current_of(is_active())
            aria-keyshortcuts="F2 Delete"
            on:click=move |_| context.select.run(id)
            on:keydown=move |event: ev::KeyboardEvent| context.keys.run((event, id))
            class=open_class
        >
            <Show when=move || pin.is_mounted()>
                <span class="flex shrink-0" style=move || pin.style() node_ref=pin.node()>
                    <PinIcon class="text-muted-foreground size-3.5" />
                </span>
            </Show>
            <span class="truncate">
                {move || view! { <Marked text=title.get() query=query /> }}
            </span>
            <span class="sr-only">{group_word}</span>
        </button>
        <DropdownMenu>
            <DropdownMenuTrigger
                class=menu_class
                tabindex=tab_index
                attr:data-action="menu"
                attr:aria-label=menu_label
            >
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="min-w-44">
                <DropdownMenuItem on_click=Callback::new(toggle_pin)>
                    {move || pin_icon_of(is_pinned.get())}
                    {move || pin_label_of(is_pinned.get())}
                </DropdownMenuItem>
                <DropdownMenuItem on_click=Callback::new(move |_| context.start_rename.run(id))>
                    <PencilIcon />
                    "Rename"
                    <DropdownMenuShortcut>"F2"</DropdownMenuShortcut>
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    on_click=Callback::new(move |_| context.ask_delete.run(id))
                >
                    <TrashIcon />
                    "Delete"
                    <DropdownMenuShortcut>"Del"</DropdownMenuShortcut>
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// One chat: its title and menu, its rename field, or the question before
/// it is deleted.
#[component]
fn ConversationRow(id: &'static str, group: GroupId, context: RowContext) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let spring = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let mode = Memo::new(move |_| {
        let renaming = context.renaming_id.get();
        let confirming = context.confirming_id.get();
        mode_of(id, renaming, confirming)
    });
    let is_confirming = move || mode.get() == RowMode::Confirm;
    let shows_highlight = move || {
        let is_active = context.active_id.get() == id;
        let is_viewing = mode.get() == RowMode::View;
        is_active && is_viewing
    };
    let classes = move || cn(&[ROW, confirm_tone_of(is_confirming())]);
    let takes_focus = !context.is_demonstrated.get_untracked();
    let on_end = Callback::new(move |title: Option<String>| context.end_rename.run((id, title)));
    let body = move || {
        match mode.get() {
        RowMode::Rename => view! { <RenameField draft=context.rename_draft on_end=on_end takes_focus=takes_focus /> }.into_any(),
        RowMode::Confirm => view! { <ConfirmDelete id=id context=context /> }.into_any(),
        RowMode::View => view! { <RowView id=id group=group context=context /> }.into_any(),
    }
    };
    view! {
        <div data-row=id class=classes>
            <Show when=shows_highlight>
                <Highlight travel=context.highlight transition=spring />
            </Show>
            {body}
        </div>
    }
}

/// A heading or a chat, coming and going with its height.
#[component]
fn EntryItem(
    entry: Entry,
    presence: PresenceRow,
    #[prop(into)] motion: Signal<PresenceMotion>,
    context: RowContext,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content = match entry {
        Entry::Heading(group) => view! {
            <p aria-hidden="true" class="text-muted-foreground px-2 pt-3 pb-1 text-xs font-medium">
                {group_label_of(group)}
            </p>
        }
        .into_any(),
        Entry::Row(id, group) => {
            view! { <ConversationRow id=id group=group context=context /> }.into_any()
        }
    };
    view! {
        <li role=role_of(entry) class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            {content}
        </li>
    }
}

/// A chat history grouped by day, with pinned chats on top, a search that
/// marks what it finds, and rename, pin and delete on each row.
#[component]
fn ConversationList(
    conversations: RwSignal<Vec<Conversation>>,
    active_id: RwSignal<&'static str>,
    handle: ConversationListHandle,
    /// A demonstration drives the list: nothing takes the focus and nothing
    /// is read aloud.
    #[prop(into)]
    is_demonstrated: Signal<bool>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let focus_id = RwSignal::new(None::<&'static str>);
    let renaming_id = RwSignal::new(None::<&'static str>);
    let rename_draft = RwSignal::new(String::new());
    let confirming_id = RwSignal::new(None::<&'static str>);
    let announcement = RwSignal::new(String::new());
    let list = NodeRef::<Ul>::new();
    let search_id = use_id();
    let highlight = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let clear_pop = Signal::derive(move || pop_of(should_reduce_motion.get()));
    let entries = Memo::new(move |_| {
        let typed = query.get();
        conversations.with(|all| entries_of(all, NOW, &typed))
    });
    let rows = Memo::new(move |_| entries.with(|all| rows_of(all)));
    let tab_stop_id = Memo::new(move |_| {
        let focused = focus_id.get();
        let active = active_id.get();
        rows.with(|shown| tab_stop_of(shown, focused, active))
    });
    let is_empty = Signal::derive(move || rows.with(Vec::is_empty));
    let has_query = Signal::derive(move || query.with(|typed| !typed.is_empty()));
    let message = Signal::derive(move || {
        let count = rows.with(Vec::len);
        let results = query.with(|typed| results_line_of(typed, count));
        let line = announcement_or_results(announcement.get(), results);
        spoken_unless(is_demonstrated.get(), &line).to_string()
    });
    let drawn = RwSignal::new(entries.get_untracked());
    let slide = use_layout_slide();
    // Effects run after mount, and never on the server. The rows are
    // measured before the page shows the new order, then glide there.
    Effect::new(move |_| {
        let next = entries.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(spring_of(reduce), reduce);
        drawn.set(next);
    });
    let entry_list = use_presence_list(drawn, |entry: &Entry| *entry, PresenceMode::Sync);

    let focus_row = move |id: &'static str, action: &'static str| {
        focus_id.set(Some(id));
        if is_demonstrated.get_untracked() {
            return;
        }
        focus_in(list.get_untracked(), id, action);
    };
    let start_rename = move |id: &'static str| {
        let title = conversations.with_untracked(|all| title_in(all, id));
        confirming_id.set(None);
        rename_draft.set(title);
        renaming_id.set(Some(id));
        focus_id.set(Some(id));
    };
    let end_rename = move |(id, title): (&'static str, Option<String>)| {
        renaming_id.set(None);
        let trimmed = trimmed_of(title);
        if !trimmed.is_empty() {
            conversations.update(|all| rename_in(all, id, &trimmed));
            announcement.set(format!("Renamed to {trimmed}"));
        }
        focus_row(id, "open");
    };
    let save_rename = move || {
        let Some(id) = renaming_id.get_untracked() else {
            return;
        };
        end_rename((id, Some(rename_draft.get_untracked())));
    };
    let end_scripted_rename = move |target: Option<EventTarget>| {
        let is_renaming = renaming_id.with_untracked(Option::is_some);
        let is_scripted = is_demonstrated.get_untracked() && is_renaming;
        if !is_scripted {
            return;
        }
        if is_in_rename_field(target) {
            return;
        }
        renaming_id.set(None);
    };
    let ask_delete = move |id: &'static str| {
        renaming_id.set(None);
        confirming_id.set(Some(id));
        focus_id.set(Some(id));
        announcement.set("Delete this chat? Enter deletes it, Escape keeps it".to_string());
        focus_row(id, "confirm-delete");
    };
    let cancel_delete = move |id: &'static str| {
        confirming_id.set(None);
        announcement.set("Kept the chat".to_string());
        focus_row(id, "open");
    };
    let remove = move |id: &'static str| {
        let shown = rows.get_untracked();
        let index = shown.iter().position(|row| *row == id);
        let neighbour = neighbour_of(&shown, index);
        let title = conversations.with_untracked(|all| title_in(all, id));
        let was_active = active_id.get_untracked() == id;
        confirming_id.set(None);
        conversations.update(|all| all.retain(|conversation| conversation.id != id));
        announcement.set(format!("Deleted “{title}”"));
        let Some(neighbour) = neighbour else {
            return;
        };
        if was_active {
            active_id.set(neighbour);
        }
        focus_row(neighbour, "open");
    };
    let change_pin = move |(id, is_pinned): (&'static str, bool)| {
        conversations.update(|all| pin_in(all, id, is_pinned));
        announcement.set(pin_message_of(is_pinned).to_string());
        focus_row(id, "open");
    };
    let select = move |id: &'static str| {
        focus_id.set(Some(id));
        active_id.set(id);
    };
    let handle_row_keys = move |(event, id): (ev::KeyboardEvent, &'static str)| {
        let key = event.key();
        if key == "F2" {
            event.prevent_default();
            start_rename(id);
            return;
        }
        if is_delete_key(&key) {
            event.prevent_default();
            ask_delete(id);
            return;
        }
        let shown = rows.get_untracked();
        let index = shown.iter().position(|row| *row == id).unwrap_or_default();
        let Some(next_index) = next_focus_of(&key, index, shown.len()) else {
            return;
        };
        event.prevent_default();
        let Some(next) = shown.get(next_index) else {
            return;
        };
        focus_row(next, "open");
    };
    let actions = ListActions {
        select: Callback::new(select),
        pin: Callback::new(change_pin),
        start_rename: Callback::new(start_rename),
        type_rename: Callback::new(move |title: String| rename_draft.set(title)),
        save_rename: Callback::new(move |()| save_rename()),
        search: Callback::new(move |typed: String| query.set(typed)),
    };
    handle.actions.set_value(Some(actions));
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
        select: Callback::new(select),
        keys: Callback::new(handle_row_keys),
        start_rename: Callback::new(start_rename),
        end_rename: Callback::new(end_rename),
        ask_delete: Callback::new(ask_delete),
        cancel_delete: Callback::new(cancel_delete),
        delete: Callback::new(remove),
        pin_change: Callback::new(change_pin),
    };
    let clear = move |_: ev::MouseEvent| query.set(String::new());
    let clear_presence = use_presence(has_query, clear_pop);
    let empty_presence = use_presence(is_empty, row_motion);
    let empty_line = move || query.with(|typed| empty_line_of(typed));
    let typed_query = Signal::derive(move || query.get());
    let label_for = search_id.clone();

    view! {
        <nav
            aria-label="Chat history"
            on:pointerdown=move |event: ev::PointerEvent| end_scripted_rename(event.target())
            on:keydown=move |event: ev::KeyboardEvent| end_scripted_rename(event.target())
            class="flex flex-col gap-2"
        >
            <div class="relative">
                <label for=label_for class="sr-only">
                    "Search chats"
                </label>
                <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                <Input
                    id=search_id
                    attr:r#type="search"
                    size=ControlSize::Sm
                    value=typed_query
                    on_value_change=Callback::new(move |typed: String| query.set(typed))
                    attr:placeholder="Search chats"
                    class="ps-8 pe-8"
                />
                <Show when=move || clear_presence.is_mounted()>
                    <span
                        class="absolute end-0.5 top-1/2 flex -translate-y-1/2"
                        style=move || clear_presence.style()
                        node_ref=clear_presence.node()
                    >
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Clear the search"
                            on_click=Callback::new(clear)
                            class="text-muted-foreground size-6"
                        >
                            <XIcon class="size-3.5" />
                        </Button>
                    </span>
                </Show>
            </div>
            <ul node_ref=BothNodes(list, slide.node()) aria-label="Chats" class="flex flex-col">
                <For each=move || entry_list.rows() key=|row| row.key let:row>
                    <EntryItem entry=row.item presence=row.presence motion=row_motion context=context />
                </For>
            </ul>
            <Show when=move || empty_presence.is_mounted()>
                <div class="overflow-hidden" style=move || empty_presence.style() node_ref=empty_presence.node()>
                    <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-2.5 rounded-lg px-3 py-5 text-center">
                        <p class="text-muted-foreground text-[13px] text-balance">{empty_line}</p>
                        <Show when=move || has_query.get()>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=Callback::new(clear)
                            >
                                "Clear the search"
                            </Button>
                        </Show>
                    </div>
                </div>
            </Show>
            <LiveRegion message=message />
        </nav>
    }
}

fn title_of(found: &Option<Conversation>) -> String {
    let Some(found) = found else {
        return String::new();
    };
    found.title.clone()
}

fn is_pinned_of(found: &Option<Conversation>) -> bool {
    found.as_ref().is_some_and(|found| found.is_pinned)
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
    run: Callback<String>,
) -> Vec<AutoplayStep> {
    let prefixes = prefixes_of(text);
    let typed = prefixes.into_iter().enumerate();
    let steps = typed.map(|(index, prefix)| {
        let after = key_delay_of(index, start_after, character_ms) as f64;
        AutoplayStep::new(after, move || run.run(prefix.clone()))
    });
    steps.collect()
}

/// A chat history that opens, pins, renames and searches chats on its own,
/// grouped by day with pinned chats first.
#[component]
pub fn Prompt10() -> impl IntoView {
    let conversations = RwSignal::new(starting_conversations());
    let active_id = RwSignal::new(START_CHAT);
    let list = ConversationListHandle::default();
    let reset_demo = move || {
        conversations.set(starting_conversations());
        active_id.set(START_CHAT);
        list.act(|actions| actions.search.run(String::new()));
    };
    let type_rename =
        Callback::new(move |typed: String| list.act(|actions| actions.type_rename.run(typed)));
    let search = Callback::new(move |typed: String| list.act(|actions| actions.search.run(typed)));
    let mut steps = vec![
        AutoplayStep::new(1400.0, move || {
            list.act(|actions| actions.select.run("shipping-terms"))
        }),
        AutoplayStep::new(650.0, move || {
            list.act(|actions| actions.select.run("csv-import"))
        }),
        AutoplayStep::new(1000.0, move || {
            list.act(|actions| actions.pin.run(("csv-import", true)))
        }),
        AutoplayStep::new(1700.0, move || {
            list.act(|actions| actions.start_rename.run("shipping-terms"))
        }),
    ];
    steps.extend(typing_of(RENAMED_TITLE, 500, 48, type_rename));
    steps.push(AutoplayStep::new(600.0, move || {
        list.act(|actions| actions.save_rename.run(()))
    }));
    steps.extend(typing_of(DEMO_SEARCH, 1200, 95, search));
    steps.extend([
        AutoplayStep::new(1800.0, move || search.run(String::new())),
        AutoplayStep::new(900.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);

    view! {
        <div
            node_ref=demo.node_ref
            class="bg-card hairline-ring ring-border flex w-full max-w-[19rem] flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <ConversationList
                conversations=conversations
                active_id=active_id
                handle=list
                is_demonstrated=demo.is_autoplaying
            />
        </div>
    }
}

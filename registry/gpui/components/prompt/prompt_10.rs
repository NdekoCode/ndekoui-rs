use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::icons::{
    EllipsisIcon, PencilIcon, PinIcon, PinOffIcon, SearchIcon, TrashIcon, XIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_layout_slide, use_presence, use_presence_list, use_row_presence, use_travel,
    use_travel_group,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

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

use super::parts::marked::{Marked, includes_query};

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

const HOUR_MS: i64 = 60 * 60 * 1000;

const NOW: i64 = 1_773_846_000_000;

const START_CHAT: &str = "credit-request";

const RENAMED_TITLE: &str = "Invoice and shipping terms";

const DEMO_SEARCH: &str = "invoice";

fn row_look() -> Look {
    Look::new()
        .group("row")
        .relative()
        .flex()
        .h_8()
        .items_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn open_button_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_full()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .pl_2()
        .pr_8()
        .text_left()
        .text_size(px(13.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn menu_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_0p5()
        .size_7()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("row", |look| look.opacity(1.0))
        .group_hover("row", |look| look.opacity(1.0))
        .when_data("popup-open", |look| look.opacity(1.0))
}

fn rename_field_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().ring.opacity(0.4))
        .relative()
        .h_7()
        .w_full()
        .min_w_0()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn highlight_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .absolute()
        .inset_0()
        .rounded(theme().radius_md)
        .dark(|look| look.bg(theme().foreground.opacity(0.08)))
}

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const POP_ENTER: Transition = Transition::tween(0.15, EASE_OUT);

const POP_EXIT: Transition = Transition::tween(0.1, EASE_OUT);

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
    preview: &'static str,
    updated_at: i64,
    is_pinned: bool,
}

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

#[derive(Clone, PartialEq)]
struct ListActions {
    select: Callback<&'static str>,
    pin: Callback<(&'static str, bool)>,
    start_rename: Callback<&'static str>,
    type_rename: Callback<String>,
    save_rename: Callback<()>,
    search: Callback<String>,
}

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

#[track_caller]
fn use_list_handle(window: &mut Window, cx: &mut App) -> ConversationListHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    ConversationListHandle { actions }
}

#[derive(Clone, PartialEq)]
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
    keys: Callback<(KeyDownEvent, &'static str)>,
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

fn row_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().foreground.opacity(0.8))
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .text_color(theme().foreground)
        })
}

fn confirm_tone_of(is_confirming: bool) -> Look {
    if is_confirming {
        return Look::new().bg(theme().destructive.opacity(0.07));
    }
    Look::new()
}

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin";
    }
    "Pin"
}

fn pin_icon_of(is_pinned: bool) -> AnyElement {
    if is_pinned {
        return PinOffIcon::new().into_any_element();
    }
    PinIcon::new().into_any_element()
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

fn next_focus_of(key: &WebKey, index: usize, count: usize) -> Option<usize> {
    let last = count.saturating_sub(1);
    match key {
        WebKey::ArrowDown => Some((index + 1).min(last)),
        WebKey::ArrowUp => Some(index.saturating_sub(1)),
        WebKey::Home => Some(0),
        WebKey::End => Some(last),
        _ => None,
    }
}

fn is_delete_key(key: &WebKey) -> bool {
    *key == WebKey::Delete || *key == WebKey::Backspace
}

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

fn focus_in(list_mark: &str, id: &str, action: &str) {
    let selector = format!(
        "[data-ndekoui-chats=\"{list_mark}\"] [data-row=\"{id}\"] [data-action=\"{action}\"]"
    );
    page::focus_on(&selector);
}

struct Highlight {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(highlight_look())
            .data("aria-hidden", true)
            .carried(mark)
    }
}

struct RenameField {
    key: Key,
    draft: Signal<String>,
    on_end: Callback<Option<String>>,
    takes_focus: bool,
}

component!(RenameField);

impl RenameField {
    #[track_caller]
    pub fn new(draft: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            draft,
            on_end: Callback::new(|_| {}),
            takes_focus: false,
        }
    }

    pub fn on_end(mut self, on_end: impl Fn(Option<String>) + 'static) -> Self {
        self.on_end = Callback::new(on_end);
        self
    }

    pub fn takes_focus(mut self, takes_focus: bool) -> Self {
        self.takes_focus = takes_focus;
        self
    }
}

impl RenderOnce for RenameField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            draft,
            on_end,
            takes_focus,
            ..
        } = self;

        let draft = draft;
        let is_done = use_hook(window, cx, || CopyValue::new(false));
        let end = move |next: Option<String>| {
            if is_done.cloned() {
                return;
            }
            is_done.set(true);
            on_end.call(next);
        };
        let handle_keys = {
            let draft = draft.clone();
            let end = end.clone();
            move |event: KeyDownEvent| {
                stop_propagation();
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    prevent_default();
                    end(Some(draft.cloned()));
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    end(None);
                }
            }
        };
        let focus_on_mount = move |event: FocusHandle| {
            if !takes_focus {
                return;
            }
            spawn(async move {
                control::focus(&event);
            });
        };
        html::input()
            .look(rename_field_look())
            .value(draft())
            .on_input({
                let draft = draft.clone();
                move |event: FormEvent| draft.set(event.value())
            })
            .on_key_down(handle_keys)
            .on_pointer_down(move |_: PointerEvent| stop_propagation())
            .on_blur(move |_| end(Some(draft.cloned())))
            .on_focus(move |_| {
                page::select_active();
            })
            .on_mounted(focus_on_mount)
            .aria_label("Rename the chat")
    }
}

struct ConfirmDelete {
    key: Key,
    id: &'static str,
    context: RowContext,
}

component!(ConfirmDelete);

impl ConfirmDelete {
    #[track_caller]
    pub fn new(context: RowContext) -> Self {
        Self {
            key: Key::here(),
            id: "",
            context,
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for ConfirmDelete {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, context, .. } = self;

        let title = title_in(&context.conversations.read(), id);
        let handle_keys = {
            let context = context.clone();
            let id = id;
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                context.cancel_delete.call(id);
            }
        };
        html::tag()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap_1p5()
                    .pl_2()
                    .pr_0p5(),
            )
            .role(Role::Group)
            .aria_label(format!("Delete “{title}”?"))
            .on_key_down(handle_keys)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Delete this chat?"),
            )
            .child(
                Button::new()
                    .look(Look::new().h_6().px_2())
                    .r#type("button")
                    .variant(ButtonVariant::Destructive)
                    .size(ButtonSize::Sm)
                    .data("action=confirm-delete", true)
                    .on_click({
                        let context = context.clone();
                        let id = id;
                        move |_| context.delete.call(id)
                    })
                    .child("Delete"),
            )
            .child(
                Button::new()
                    .look(Look::new().h_6().px_2())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| context.cancel_delete.call(id))
                    .child("Cancel"),
            )
    }
}

struct RowView {
    key: Key,
    id: &'static str,
    group: GroupId,
    context: RowContext,
}

roots!(RowView);

impl RowView {
    #[track_caller]
    pub fn new(group: GroupId, context: RowContext) -> Self {
        Self {
            key: Key::here(),
            id: "",
            group,
            context,
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }
}

impl RenderRoots for RowView {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            id, group, context, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let pin_pop = pop_of(should_reduce_motion());
        let title = title_in(&context.conversations.read(), id);
        let is_pinned = is_pinned_in(&context.conversations.read(), id);
        let is_active = (context.active_id)() == id;
        let is_tab_stop = context.tab_stop_id == Some(id);
        let tab_index = tab_index_of(is_tab_stop);
        let pin = use_presence(window, cx, is_pinned, pin_pop);
        let open_look = cn([open_button_look(), row_tone_of(is_active)]);
        let query = context.query.cloned();
        let menu_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            menu_button_look(),
        ]);
        let group_word = group_label_of(group);
        Roots::new()
            .child(
                html::button()
                    .look(open_look)
                    .data("action=open", true)
                    .tabindex(tab_index)
                    .when_some(current_of(is_active), |parent, text| {
                        parent.aria_current(text)
                    })
                    .aria_keyshortcuts("F2 Delete")
                    .on_click({
                        let context = context.clone();
                        let id = id;
                        move |_| context.select.call(id)
                    })
                    .on_key_down({
                        let context = context.clone();
                        let id = id;
                        move |event: KeyDownEvent| context.keys.call((event, id))
                    })
                    .when(pin.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex().flex_shrink_0(), pin.look()]))
                                .child(PinIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ))
                                .carried(pin),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().truncate())
                            .child(Marked::new().text(title.clone()).query(query)),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!(", {group_word}")),
                    ),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(menu_look)
                            .tabindex(tab_index)
                            .data("action=menu", true)
                            .aria_label(format!("More for “{title}”"))
                            .child(EllipsisIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().min_w(rems(11.0)))
                            .align(Align::End)
                            .child(
                                DropdownMenuItem::new()
                                    .on_click({
                                        let context = context.clone();
                                        let id = id;
                                        let is_pinned = is_pinned.clone();
                                        move |_| context.pin_change.call((id, !is_pinned))
                                    })
                                    .child(pin_icon_of(is_pinned))
                                    .child(pin_label_of(is_pinned)),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click({
                                        let context = context.clone();
                                        let id = id;
                                        move |_| context.start_rename.call(id)
                                    })
                                    .child(PencilIcon::new())
                                    .child("Rename")
                                    .child(DropdownMenuShortcut::new().child("F2")),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .variant(DropdownMenuItemVariant::Destructive)
                                    .on_click(move |_| context.ask_delete.call(id))
                                    .child(TrashIcon::new())
                                    .child("Delete")
                                    .child(DropdownMenuShortcut::new().child("Del")),
                            ),
                    ),
            )
    }
}

struct ConversationRow {
    key: Key,
    id: &'static str,
    group: GroupId,
    context: RowContext,
}

component!(ConversationRow);

impl ConversationRow {
    #[track_caller]
    pub fn new(group: GroupId, context: RowContext) -> Self {
        Self {
            key: Key::here(),
            id: "",
            group,
            context,
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for ConversationRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id, group, context, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let spring = spring_of(should_reduce_motion());
        let renaming = (context.renaming_id)();
        let confirming = (context.confirming_id)();
        let mode = mode_of(id, renaming, confirming);
        let is_active = (context.active_id)() == id;
        let is_viewing = mode == RowMode::View;
        let shows_highlight = is_active && is_viewing;
        let is_confirming = mode == RowMode::Confirm;
        let looks = cn([row_look(), confirm_tone_of(is_confirming)]);
        let takes_focus = !context.is_demonstrated;
        let on_end = use_callback(window, cx, {
            let context = context.clone();
            let id = id;
            move |title: Option<String>| context.end_rename.call((id, title))
        });
        let body = match mode {
            RowMode::Rename => RenameField::new(context.rename_draft)
                .on_end(move |event| on_end.call(event))
                .takes_focus(takes_focus)
                .into_any_element(),
            RowMode::Confirm => ConfirmDelete::new(context.clone())
                .id(id)
                .into_any_element(),
            RowMode::View => RowView::new(group, context.clone())
                .id(id)
                .into_any_element(),
        };
        html::tag()
            .look(looks)
            .data("row", true)
            .data(format!("row={id}"), true)
            .when(shows_highlight, |parent| {
                parent.child(Highlight::new(context.highlight, spring))
            })
            .child(body)
    }
}

fn heading_of(group: GroupId) -> AnyElement {
    let label = group_label_of(group);
    div()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .px_2()
                .pt_3()
                .pb_1()
                .text_xs()
                .line_height(rems(1.0))
                .font_weight(FontWeight::MEDIUM),
        )
        .data("aria-hidden", true)
        .child(label)
        .into_any_element()
}

struct EntryItem {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
    motion: PresenceMotion,
    context: RowContext,
}

component!(EntryItem);

impl EntryItem {
    #[track_caller]
    pub fn new(
        entry: Entry,
        presence: PresenceRow,
        motion: PresenceMotion,
        context: RowContext,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
            context,
        }
    }
}

impl RenderOnce for EntryItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            context,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let content = match entry {
            Entry::Heading(group) => heading_of(group),
            Entry::Row(id, group) => ConversationRow::new(group, context)
                .id(id)
                .into_any_element(),
        };
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .when_some(role_of(entry).and_then(html::role_named), |parent, role| {
                parent.role(role)
            })
            .child(content)
            .carried(presence)
    }
}

struct ConversationList {
    key: Key,
    conversations: Signal<Vec<Conversation>>,
    active_id: Signal<&'static str>,
    handle: ConversationListHandle,
    is_demonstrated: bool,
}

component!(ConversationList);

impl ConversationList {
    #[track_caller]
    pub fn new(
        conversations: Signal<Vec<Conversation>>,
        active_id: Signal<&'static str>,
        handle: ConversationListHandle,
    ) -> Self {
        Self {
            key: Key::here(),
            conversations,
            active_id,
            handle,
            is_demonstrated: false,
        }
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }
}

impl RenderOnce for ConversationList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            conversations,
            active_id,
            handle,
            is_demonstrated,
            ..
        } = self;

        let conversations = conversations;
        let active_id = active_id;
        let query = use_signal(window, cx, String::new);
        let focus_id = use_signal(window, cx, || None::<&'static str>);
        let renaming_id = use_signal(window, cx, || None::<&'static str>);
        let rename_draft = use_signal(window, cx, String::new);
        let confirming_id = use_signal(window, cx, || None::<&'static str>);
        let announcement = use_signal(window, cx, String::new);
        let is_list_mounted = use_signal(window, cx, || false);
        let list_mark = use_id(window, cx);
        let search_id = use_id(window, cx);
        let highlight = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
        let slide = use_layout_slide(window, cx);
        slide.follow(&order_of(&entries), &spring, reduce);
        let entry_list = use_presence_list(
            window,
            cx,
            &entries,
            |entry: &Entry| *entry,
            PresenceMode::Sync,
        );
        let entry_rows = entry_list.rows();
        let shown_list_mark = is_list_mounted().then(|| list_mark.clone());

        let focus_mark = list_mark.clone();
        let focus_row = {
            let focus_id = focus_id.clone();
            let is_demonstrated = is_demonstrated.clone();
            move |id: &'static str, action: &'static str| {
                focus_id.set(Some(id));
                if is_demonstrated {
                    return;
                }
                focus_in(&focus_mark, id, action);
            }
        };
        let start_rename = {
            let confirming_id = confirming_id.clone();
            let conversations = conversations.clone();
            let focus_id = focus_id.clone();
            let rename_draft = rename_draft.clone();
            let renaming_id = renaming_id.clone();
            move |id: &'static str| {
                let title = title_in(&conversations.read(), id);
                confirming_id.set(None);
                rename_draft.set(title);
                renaming_id.set(Some(id));
                focus_id.set(Some(id));
            }
        };
        let end_rename = {
            let focus_row = focus_row.clone();
            {
                let announcement = announcement.clone();
                let conversations = conversations.clone();
                let renaming_id = renaming_id.clone();
                move |(id, title): (&'static str, Option<String>)| {
                    renaming_id.set(None);
                    let trimmed = trimmed_of(title);
                    if !trimmed.is_empty() {
                        conversations.with_mut(|all| rename_in(all, id, &trimmed));
                        announcement.set(format!("Renamed to {trimmed}"));
                    }
                    focus_row(id, "open");
                }
            }
        };
        let save_rename = {
            let end_rename = end_rename.clone();
            {
                let rename_draft = rename_draft.clone();
                let renaming_id = renaming_id.clone();
                move || {
                    let Some(id) = renaming_id() else {
                        return;
                    };
                    end_rename((id, Some(rename_draft.cloned())));
                }
            }
        };
        let ask_delete = {
            let focus_row = focus_row.clone();
            {
                let announcement = announcement.clone();
                let confirming_id = confirming_id.clone();
                let focus_id = focus_id.clone();
                let renaming_id = renaming_id.clone();
                move |id: &'static str| {
                    renaming_id.set(None);
                    confirming_id.set(Some(id));
                    focus_id.set(Some(id));
                    announcement
                        .set("Delete this chat? Enter deletes it, Escape keeps it".to_string());
                    focus_row(id, "confirm-delete");
                }
            }
        };
        let cancel_delete = {
            let focus_row = focus_row.clone();
            {
                let announcement = announcement.clone();
                let confirming_id = confirming_id.clone();
                move |id: &'static str| {
                    confirming_id.set(None);
                    announcement.set("Kept the chat".to_string());
                    focus_row(id, "open");
                }
            }
        };
        let remove = {
            let focus_row = focus_row.clone();
            {
                let active_id = active_id.clone();
                let announcement = announcement.clone();
                let confirming_id = confirming_id.clone();
                let conversations = conversations.clone();
                let query = query.clone();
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
            }
        };
        let change_pin = {
            let focus_row = focus_row.clone();
            {
                let conversations = conversations.clone();
                move |(id, is_pinned): (&'static str, bool)| {
                    conversations.with_mut(|all| pin_in(all, id, is_pinned));
                    announcement.set(pin_message_of(is_pinned).to_string());
                    focus_row(id, "open");
                }
            }
        };
        let select = {
            let active_id = active_id.clone();
            move |id: &'static str| {
                focus_id.set(Some(id));
                active_id.set(id);
            }
        };
        let handle_row_keys = {
            let ask_delete = ask_delete.clone();
            let focus_row = focus_row.clone();
            {
                let conversations = conversations.clone();
                let query = query.clone();
                let start_rename = start_rename.clone();
                move |(event, id): (KeyDownEvent, &'static str)| {
                    let key = html::key_of(&event);
                    let is_rename_key = key == WebKey::Character("f2".to_string());
                    if is_rename_key {
                        prevent_default();
                        start_rename(id);
                        return;
                    }
                    if is_delete_key(&key) {
                        prevent_default();
                        ask_delete(id);
                        return;
                    }
                    let typed = query.cloned();
                    let shown = rows_of(&entries_of(&conversations.read(), NOW, &typed));
                    let index = shown.iter().position(|row| *row == id).unwrap_or_default();
                    let Some(next_index) = next_focus_of(&key, index, shown.len()) else {
                        return;
                    };
                    prevent_default();
                    let Some(next) = shown.get(next_index) else {
                        return;
                    };
                    focus_row(next, "open");
                }
            }
        };
        let end_scripted_rename = {
            let is_demonstrated = is_demonstrated.clone();
            let renaming_id = renaming_id.clone();
            move || {
                let is_renaming = renaming_id().is_some();
                let is_scripted = is_demonstrated && is_renaming;
                if !is_scripted {
                    return;
                }
                renaming_id.set(None);
            }
        };
        let select_callback = use_callback(window, cx, move |id: &'static str| select(id));
        let pin_callback = use_callback(window, cx, move |change: (&'static str, bool)| {
            change_pin(change)
        });
        let start_callback = use_callback(window, cx, move |id: &'static str| start_rename(id));
        let end_callback = use_callback(window, cx, move |end: (&'static str, Option<String>)| {
            end_rename(end)
        });
        let save_callback = use_callback(window, cx, move |()| save_rename());
        let ask_callback = use_callback(window, cx, move |id: &'static str| ask_delete(id));
        let cancel_callback = use_callback(window, cx, move |id: &'static str| cancel_delete(id));
        let delete_callback = use_callback(window, cx, move |id: &'static str| remove(id));
        let keys_callback =
            use_callback(window, cx, move |pressed: (KeyDownEvent, &'static str)| {
                handle_row_keys(pressed)
            });
        let draft_callback = use_callback(window, cx, {
            let rename_draft = rename_draft.clone();
            move |title: String| rename_draft.set(title)
        });
        let search_callback = use_callback(window, cx, {
            let query = query.clone();
            move |typed: String| query.set(typed)
        });
        let kept = handle.actions;
        kept.set(Some(ListActions {
            select: select_callback.clone(),
            pin: pin_callback.clone(),
            start_rename: start_callback.clone(),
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
        let clear_presence = use_presence(window, cx, has_query, clear_pop);
        let empty_presence = use_presence(window, cx, is_empty, row_motion);
        let empty_line = empty_line_of(&typed);

        html::tag()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::Navigation)
            .aria_label("Chat history")
            .on_pointer_down({
                let end_scripted_rename = end_scripted_rename.clone();
                move |_| end_scripted_rename()
            })
            .on_key_down(move |_| end_scripted_rename())
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        html::label()
                            .look(Look::new().sr_only())
                            .r#for(search_id.clone())
                            .child("Search chats"),
                    )
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .left_2p5()
                                .top_1_2()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8().pr_8())
                            .id(search_id.clone())
                            .r#type("search")
                            .size(ControlSize::Sm)
                            .value(typed)
                            .on_value_change({
                                let query = query.clone();
                                move |next: String| query.set(next)
                            })
                            .placeholder("Search chats"),
                    )
                    .when(clear_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .absolute()
                                        .right_0p5()
                                        .top_1_2()
                                        .flex()
                                        .translate_y(relative(-0.5)),
                                    clear_presence.look(),
                                ]))
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_6(),
                                        )
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Clear the search")
                                        .on_click({
                                            let query = query.clone();
                                            move |_| query.set(String::new())
                                        })
                                        .child(XIcon::new().look(Look::new().size_3p5())),
                                )
                                .carried(clear_presence),
                        )
                    }),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Chats")
                    .when_some(shown_list_mark, |parent, mark| {
                        parent.data(format!("ndekoui-chats={}", mark), true)
                    })
                    .on_mounted(move |_| {
                        is_list_mounted.set(true);
                    })
                    .children(entry_rows.into_iter().map(|row| {
                        EntryItem::new(row.item, row.presence, row_motion, context.clone())
                            .key(format!("{:?}", row.key))
                    })),
            )
            .when(empty_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), empty_presence.look()]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_2p5()
                                        .rounded(theme().radius_lg)
                                        .px_3()
                                        .py_5()
                                        .text_center()
                                        .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0))
                                                .balance(),
                                        )
                                        .child(empty_line),
                                )
                                .when(has_query, |parent| {
                                    parent.child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| query.set(String::new()))
                                            .child("Clear the search"),
                                    )
                                }),
                        )
                        .carried(empty_presence),
                )
            })
            .child(LiveRegion::new().message(message))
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
        AutoplayStep::new(after, {
            let list = list.clone();
            let search = search.clone();
            move || type_into(list, search, prefix.clone())
        })
    });
    steps.collect()
}

fn type_into(list: ConversationListHandle, search: bool, typed: String) {
    list.act(|actions| {
        if search {
            actions.search.call(typed);
            return;
        }
        actions.type_rename.call(typed);
    });
}

pub struct Prompt10 {
    key: Key,
}

component!(Prompt10);
ndekoui_gpui::default_new!(Prompt10);

#[allow(dead_code)]
impl Prompt10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let conversations = use_signal(window, cx, starting_conversations);
        let active_id = use_signal(window, cx, || START_CHAT);
        let list = use_list_handle(window, cx);
        let mut steps = vec![
            AutoplayStep::new(1400.0, {
                let list = list.clone();
                move || list.act(|actions| actions.select.call("shipping-terms"))
            }),
            AutoplayStep::new(650.0, {
                let list = list.clone();
                move || list.act(|actions| actions.select.call("csv-import"))
            }),
            AutoplayStep::new(1000.0, {
                let list = list.clone();
                move || list.act(|actions| actions.pin.call(("csv-import", true)))
            }),
            AutoplayStep::new(1700.0, {
                let list = list.clone();
                move || list.act(|actions| actions.start_rename.call("shipping-terms"))
            }),
        ];
        steps.extend(typing_of(RENAMED_TITLE, 500, 48, list, false));
        steps.push(AutoplayStep::new(600.0, {
            let list = list.clone();
            move || list.act(|actions| actions.save_rename.call(()))
        }));
        steps.extend(typing_of(DEMO_SEARCH, 1200, 95, list, true));
        steps.extend([
            AutoplayStep::new(1800.0, {
                let list = list.clone();
                move || type_into(list, true, String::new())
            }),
            AutoplayStep::new(900.0, hold),
        ]);
        let options = AutoplayOptions::new().loop_after(2400.0).on_reset({
            let active_id = active_id.clone();
            let conversations = conversations.clone();
            let list = list.clone();
            move || {
                conversations.set(starting_conversations());
                active_id.set(START_CHAT);
                type_into(list, true, String::new());
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);

        div()
            .look(cn([
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w(rems(19.0))
                    .flex_col()
                    .rounded(theme().radius_xl)
                    .p_2()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ConversationList::new(conversations, active_id, list)
                    .is_demonstrated(autoplay.is_autoplaying()),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

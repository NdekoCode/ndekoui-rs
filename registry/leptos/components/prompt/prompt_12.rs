use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{Element, HtmlDivElement, HtmlTextAreaElement};
use ndekoui_leptos::icons::{
    ArrowUpIcon, BookOpenIcon, CodeIcon, FileTextIcon, GitCompareIcon, GlobeIcon, XIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceRow, Transition, TravelGroup, use_presence, use_presence_list,
    use_row_presence, use_travel, use_travel_group,
};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::list_keys::{ListKey, ListKeys};
use super::parts::marked::{Marked, includes_query};
use super::parts::option_list::{active_id_of, wrapped_index_of};
use super::parts::use_active_row::use_active_row_in_view;
use super::parts::use_autosize::{is_send_key, textarea_of, use_autosize};
use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::lib::motion_presets::{fade_presence, rise_presence_of, spring_of};
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[textarea:focus]:ring-ring/25 relative flex flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[textarea:focus]:ring-[3px]";

const TILE: &str = "keycap-3d text-muted-foreground flex shrink-0 items-center justify-center [&_svg:not([class*=\"size-\"])]:size-3.5";

const ROW: &str =
    "flex h-11 cursor-default items-center gap-2.5 rounded-lg px-2 transition-colors duration-100";

const CHIP: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] flex h-8 max-w-full items-center gap-1.5 rounded-lg ps-1 pe-0.5";

const FIELD: &str = "max-h-none min-h-10 border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const PLACEHOLDER: &str = "Ask something, or type @ to attach context";

const MAX_HEIGHT: f64 = 120.0;

const QUESTION: &str = "Why does the total differ by a cent?";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum MentionKind {
    File,
    Symbol,
    Diff,
    Doc,
    Page,
}

const KINDS: [MentionKind; 5] = [
    MentionKind::File,
    MentionKind::Symbol,
    MentionKind::Diff,
    MentionKind::Doc,
    MentionKind::Page,
];

#[derive(Clone, Copy, PartialEq)]
struct MentionItem {
    id: &'static str,
    kind: MentionKind,
    name: &'static str,
    path: &'static str,
    /// An estimate of what the item adds to the context.
    tokens: u32,
}

#[derive(Clone, PartialEq)]
struct MentionMessage {
    mentions: Vec<MentionItem>,
}

/// The `@` word the caret is in, in UTF-16 units as the field counts.
#[derive(Clone, PartialEq)]
struct MentionToken {
    start: usize,
    end: usize,
    query: String,
}

#[derive(Clone, PartialEq)]
struct MentionGroup {
    kind: MentionKind,
    title: &'static str,
    items: Vec<MentionItem>,
}

/// The text once the `@` word is taken out, and where the caret goes.
struct TextEdit {
    text: String,
    caret: usize,
}

const ITEMS: [MentionItem; 10] = [
    MentionItem {
        id: "invoice-file",
        kind: MentionKind::File,
        name: "invoice.ts",
        path: "src/lib/invoice.ts",
        tokens: 1240,
    },
    MentionItem {
        id: "invoice-test",
        kind: MentionKind::File,
        name: "invoice-totals.test.ts",
        path: "tests/invoice-totals.test.ts",
        tokens: 860,
    },
    MentionItem {
        id: "format-total",
        kind: MentionKind::Symbol,
        name: "formatInvoiceTotal",
        path: "src/lib/money.ts:42",
        tokens: 180,
    },
    MentionItem {
        id: "round-cents",
        kind: MentionKind::Symbol,
        name: "roundToCents",
        path: "src/lib/money.ts:18",
        tokens: 120,
    },
    MentionItem {
        id: "staged-diff",
        kind: MentionKind::Diff,
        name: "Invoice rounding, staged",
        path: "3 files changed",
        tokens: 540,
    },
    MentionItem {
        id: "last-commit",
        kind: MentionKind::Diff,
        name: "Last commit",
        path: "5 files changed",
        tokens: 1100,
    },
    MentionItem {
        id: "refund-policy",
        kind: MentionKind::Doc,
        name: "Refund policy",
        path: "docs/refunds.md",
        tokens: 420,
    },
    MentionItem {
        id: "invoice-numbering",
        kind: MentionKind::Doc,
        name: "Invoice numbering",
        path: "docs/invoice-numbering.md",
        tokens: 310,
    },
    MentionItem {
        id: "orders-page",
        kind: MentionKind::Page,
        name: "Orders dashboard",
        path: "shop.example/admin/orders",
        tokens: 650,
    },
    MentionItem {
        id: "returns-page",
        kind: MentionKind::Page,
        name: "Returns policy",
        path: "shop.example/returns-policy",
        tokens: 380,
    },
];

#[derive(Clone, Copy)]
struct ComposerActions {
    move_by: Callback<isize>,
    jump_group: Callback<isize>,
    pick_highlighted: Callback<()>,
}

/// Moves, jumps and picks from outside, for a demonstration.
#[derive(Clone, Copy)]
struct MentionComposerHandle {
    actions: StoredValue<Option<ComposerActions>>,
}

impl Default for MentionComposerHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl MentionComposerHandle {
    fn move_by(&self, step: isize) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.move_by.run(step);
    }

    fn jump_group(&self, step: isize) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.jump_group.run(step);
    }

    fn pick_highlighted(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.pick_highlighted.run(());
    }
}

fn kind_title_of(kind: MentionKind) -> &'static str {
    match kind {
        MentionKind::File => "Files",
        MentionKind::Symbol => "Symbols",
        MentionKind::Diff => "Diffs",
        MentionKind::Doc => "Docs",
        MentionKind::Page => "Pages",
    }
}

fn kind_icon_of(kind: MentionKind) -> AnyView {
    match kind {
        MentionKind::File => view! { <FileTextIcon /> }.into_any(),
        MentionKind::Symbol => view! { <CodeIcon /> }.into_any(),
        MentionKind::Diff => view! { <GitCompareIcon /> }.into_any(),
        MentionKind::Doc => view! { <BookOpenIcon /> }.into_any(),
        MentionKind::Page => view! { <GlobeIcon /> }.into_any(),
    }
}

/// The count written as `Intl.NumberFormat('en-US')` writes it: `1,240`.
fn token_text_of(tokens: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return tokens.to_string();
    };
    format.format(f64::from(tokens))
}

fn total_tokens_of(mentions: &[MentionItem]) -> u32 {
    let tokens = mentions.iter().map(|mention| mention.tokens);
    tokens.sum()
}

fn number_of(count: usize) -> f64 {
    count as f64
}

fn total_number_of(mentions: &[MentionItem]) -> f64 {
    let total = total_tokens_of(mentions);
    f64::from(total)
}

fn query_of(token: Option<&MentionToken>) -> String {
    let Some(token) = token else {
        return String::new();
    };
    token.query.clone()
}

fn utf16_length_of(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The byte index of `text` at `units` UTF-16 units, as the field counts
/// its caret; the end of the text past it.
fn byte_index_of(text: &str, units: usize) -> usize {
    let mut counted = 0;
    for (index, letter) in text.char_indices() {
        if counted >= units {
            return index;
        }
        counted += letter.len_utf16();
    }
    text.len()
}

/// The `@` word that ends at the caret: an `@` that starts a word, and no
/// space after it.
fn mention_token_at(value: &str, cursor: usize) -> Option<MentionToken> {
    let cursor_index = byte_index_of(value, cursor);
    let before = &value[..cursor_index];
    let at_index = before.rfind('@')?;
    let previous = before[..at_index].chars().next_back();
    let is_at_start = at_index == 0;
    let is_after_space = previous.is_some_and(char::is_whitespace);
    let starts_word = is_at_start || is_after_space;
    if !starts_word {
        return None;
    }
    let query = &before[at_index + 1..];
    let has_space = query.chars().any(char::is_whitespace);
    if has_space {
        return None;
    }
    let start = utf16_length_of(&before[..at_index]);
    let token = MentionToken {
        start,
        end: cursor,
        query: query.to_string(),
    };
    Some(token)
}

/// The text without the `@` word, one space kept where two would meet.
fn text_without_token(value: &str, token: &MentionToken) -> TextEdit {
    let start_index = byte_index_of(value, token.start);
    let end_index = byte_index_of(value, token.end);
    let before = &value[..start_index];
    let after = &value[end_index..];
    let ends_with_space = before.chars().next_back().is_some_and(char::is_whitespace);
    let mut rest = after.chars();
    let starts_with_space = rest.next().is_some_and(char::is_whitespace);
    let has_double_space = ends_with_space && starts_with_space;
    let caret = token.start;
    if has_double_space {
        let text = format!("{before}{}", rest.as_str());
        return TextEdit { text, caret };
    }
    let text = format!("{before}{after}");
    TextEdit { text, caret }
}

/// At the end of the text the caret is left unset, so text written from
/// outside still lands after it.
fn caret_after_of(edit: &TextEdit) -> Option<usize> {
    let is_at_end = edit.caret >= utf16_length_of(&edit.text);
    if is_at_end {
        return None;
    }
    Some(edit.caret)
}

fn is_free_match(item: &MentionItem, mentions: &[MentionItem], query: &str) -> bool {
    let is_taken = mentions.iter().any(|mention| mention.id == item.id);
    let haystack = format!("{} {}", item.name, item.path);
    let is_match = includes_query(&haystack, query);
    !is_taken && is_match
}

fn matches_of(mentions: &[MentionItem], query: &str) -> Vec<MentionItem> {
    let found = ITEMS
        .iter()
        .filter(|item| is_free_match(item, mentions, query));
    found.copied().collect()
}

fn groups_of(matches: &[MentionItem]) -> Vec<MentionGroup> {
    let mut groups = Vec::new();
    for kind in KINDS {
        let of_kind = matches.iter().filter(|item| item.kind == kind);
        let items: Vec<MentionItem> = of_kind.copied().collect();
        if items.is_empty() {
            continue;
        }
        groups.push(MentionGroup {
            kind,
            title: kind_title_of(kind),
            items,
        });
    }
    groups
}

fn flat_of(groups: &[MentionGroup]) -> Vec<MentionItem> {
    let items = groups.iter().flat_map(|group| group.items.iter());
    items.copied().collect()
}

fn items_of_kind(groups: &[MentionGroup], kind: MentionKind) -> Vec<MentionItem> {
    let mut found = groups.iter().filter(|group| group.kind == kind);
    let Some(group) = found.next() else {
        return Vec::new();
    };
    group.items.clone()
}

fn ids_of(items: &[MentionItem]) -> Vec<String> {
    let ids = items.iter().map(|item| item.id.to_string());
    ids.collect()
}

fn has_item(group: &MentionGroup, active_id: Option<&str>) -> bool {
    group.items.iter().any(|item| Some(item.id) == active_id)
}

fn group_index_of(groups: &[MentionGroup], active_id: Option<&str>) -> Option<usize> {
    groups.iter().position(|group| has_item(group, active_id))
}

fn step_of_tab(event: &ev::KeyboardEvent) -> isize {
    if event.shift_key() {
        return -1;
    }
    1
}

fn active_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/5";
    }
    ""
}

fn send_label_of(has_content: bool) -> &'static str {
    if has_content {
        return "Send";
    }
    "Send, write something first"
}

fn chip_space_of(has_mentions: bool) -> &'static str {
    if has_mentions {
        return "px-1 pt-1 pb-1.5";
    }
    ""
}

fn active_descendant_of(is_open: bool, prefix: &str, active_id: Option<&str>) -> Option<String> {
    if !is_open {
        return None;
    }
    let id = active_id?;
    Some(format!("{prefix}-{id}"))
}

fn results_message_of(is_open: bool, count: usize, is_demonstrating: bool) -> String {
    let is_quiet = !is_open || is_demonstrating;
    if is_quiet {
        return String::new();
    }
    count_of(count, "result", None)
}

fn is_active_id(active: &Option<String>, id: &str) -> bool {
    active.as_deref() == Some(id)
}

fn caret_of_field(field: &HtmlTextAreaElement) -> Option<usize> {
    let start = field.selection_start().ok().flatten()?;
    usize::try_from(start).ok()
}

fn units_of(caret: usize) -> u32 {
    u32::try_from(caret).unwrap_or(u32::MAX)
}

/// Puts the caret at `caret` once the page shows the new text, while the
/// field has the focus.
fn place_caret(host: Option<HtmlDivElement>, caret: usize) {
    let Some(host) = host else {
        return;
    };
    request_animation_frame(move || {
        let element: &Element = &host;
        let Some(field) = textarea_of(element) else {
            return;
        };
        let active = document().active_element();
        let field_element: &Element = &field;
        let is_typing = active.as_ref() == Some(field_element);
        if !is_typing {
            return;
        }
        let units = units_of(caret);
        let _ = field.set_selection_range(units, units);
    });
}

/// One thing to attach, with the typed part of its name and path marked.
#[component]
fn OptionRow(
    item: MentionItem,
    #[prop(into)] query: Signal<String>,
    option_id: String,
    #[prop(into)] is_active: Signal<bool>,
    tiles: TravelGroup,
    #[prop(into)] glide: Signal<Transition>,
    on_hover: Callback<&'static str>,
    on_pick: Callback<MentionItem>,
) -> impl IntoView {
    let tile = use_travel(tiles.part(item.id), glide);
    let classes = move || cn(&[ROW, active_tone_of(is_active.get())]);
    let tile_classes = cn(&[TILE, "size-7 rounded-md"]);
    let selected = move || is_active.get().to_string();
    view! {
        <div
            id=option_id
            role="option"
            aria-selected=selected
            on:mousemove=move |_| on_hover.run(item.id)
            on:click=move |_| on_pick.run(item)
            class=classes
        >
            <span node_ref=tile.node() class=tile_classes>
                {kind_icon_of(item.kind)}
            </span>
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">
                    <Marked text=item.name query=query />
                </span>
                <span class="text-muted-foreground truncate font-mono text-[11px]">
                    <Marked text=item.path query=query />
                </span>
            </span>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                {token_text_of(item.tokens)}
            </span>
        </div>
    }
}

/// The things that match, grouped by kind, with the keys of the list
/// under them.
#[component]
fn MentionList(
    #[prop(into)] groups: Signal<Vec<MentionGroup>>,
    #[prop(into)] query: Signal<String>,
    list_id: String,
    #[prop(into)] active_id: Signal<Option<String>>,
    option_prefix: String,
    #[prop(into)] pressed_key: Signal<Option<ListKey>>,
    tiles: TravelGroup,
    #[prop(into)] glide: Signal<Transition>,
    on_hover: Callback<&'static str>,
    on_pick: Callback<MentionItem>,
) -> impl IntoView {
    let has_groups = Signal::derive(move || groups.with(Vec::len) > 1);
    let is_empty = move || groups.with(Vec::is_empty);
    let prefix = StoredValue::new(option_prefix);
    let row = move |item: MentionItem| {
        let option_id = format!("{}-{}", prefix.get_value(), item.id);
        let is_active =
            Signal::derive(move || active_id.with(|active| is_active_id(active, item.id)));
        view! {
            <OptionRow
                item=item
                query=query
                option_id=option_id
                is_active=is_active
                tiles=tiles
                glide=glide
                on_hover=on_hover
                on_pick=on_pick
            />
        }
    };
    let group_view = move |group: MentionGroup| {
        let kind = group.kind;
        let items = move || groups.with(|all| items_of_kind(all, kind));
        view! {
            <div role="group" aria-label=group.title class="flex flex-col">
                <p aria-hidden="true" class="text-muted-foreground px-2 pt-2 pb-1 text-xs font-medium">
                    {group.title}
                </p>
                <For each=items key=|item| item.id children=row />
            </div>
        }
    };
    view! {
        <div class="surface-raised flex flex-col overflow-hidden rounded-xl">
            <div
                id=list_id
                role="listbox"
                aria-label="Context to attach"
                on:mousedown=|event: ev::MouseEvent| event.prevent_default()
                class="relative flex max-h-56 flex-col overflow-y-auto p-1"
            >
                <Show when=is_empty>
                    <p class="text-muted-foreground px-2 py-6 text-center text-xs">
                        "Nothing matches “" {move || query.get()} "”. Keep typing, or press Escape."
                    </p>
                </Show>
                <For each=move || groups.get() key=|group| group.kind children=group_view />
            </div>
            <ListKeys
                pressed=pressed_key
                has_groups=has_groups
                enter_label="attaches"
                class="bg-foreground/[0.03] px-3 py-2"
            />
        </div>
    }
}

/// One attached thing, its tile arriving from the list row it was picked
/// from.
#[component]
fn MentionChip(
    item: MentionItem,
    presence: PresenceRow,
    tiles: TravelGroup,
    #[prop(into)] glide: Signal<Transition>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let fade = Signal::derive(fade_presence);
    let presence = use_row_presence(presence, fade);
    let tile = use_travel(tiles.part(item.id), glide);
    let tile_classes = cn(&[TILE, "size-6 rounded-[5px]"]);
    let remove_label = format!("Remove {}", item.name);
    view! {
        <li class=CHIP style=move || presence.style() node_ref=presence.node()>
            <span node_ref=tile.node() class=tile_classes>
                {kind_icon_of(item.kind)}
            </span>
            <span class="min-w-0 truncate text-xs font-medium">{item.name}</span>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=Callback::new(move |_| on_remove.run(item.id))
                class="text-muted-foreground size-6"
            >
                <XIcon class="size-3" />
            </Button>
        </li>
    }
}

/// The count of what is attached and its tokens, or what `@` does.
#[component]
fn MentionSummary(#[prop(into)] mentions: Signal<Vec<MentionItem>>) -> impl IntoView {
    let count = Signal::derive(move || mentions.with(Vec::len));
    let count_number = Signal::derive(move || number_of(count.get()));
    let total = Signal::derive(move || mentions.with(|items| total_number_of(items)));
    let noun = move || noun_of(count.get(), "mention", None);
    move || {
        let has_mentions = count.get() > 0;
        if !has_mentions {
            return view! {
                <span class="truncate">
                    <Kbd>"@"</Kbd>
                    " attaches files, symbols, diffs, docs and pages"
                </span>
            }
            .into_any();
        }
        view! {
            <span class="truncate">
                <MotionNumber value=count_number />
                " "
                {noun}
                ", about "
                <MotionNumber value=total />
                " tokens"
            </span>
        }
        .into_any()
    }
}

/// A composer where `@` lists files, symbols, diffs, docs and pages to
/// attach; each one picked becomes a chip above the text.
#[component]
fn MentionComposer(
    value: RwSignal<String>,
    mentions: RwSignal<Vec<MentionItem>>,
    /// Shows the list without focus, for a demonstration.
    #[prop(into)]
    shows_unfocused: Signal<bool>,
    on_send: Callback<MentionMessage>,
    handle: MentionComposerHandle,
    /// The key a demonstration is holding down in the list.
    #[prop(into)]
    pressed_key: Signal<Option<ListKey>>,
) -> impl IntoView {
    let is_focused = RwSignal::new(false);
    let highlighted_id = RwSignal::new(None::<&'static str>);
    let dismissed_start = RwSignal::new(None::<usize>);
    let caret = RwSignal::new(None::<usize>);
    let notice = RwSignal::new(String::new());
    let shell = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise_motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let glide = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let tiles = use_travel_group();
    let list_id = use_id();
    let option_prefix = use_id();
    let token = Memo::new(move |_| {
        value.with(|text| {
            let length = utf16_length_of(text);
            let chosen = caret.get().unwrap_or(length);
            let cursor = chosen.min(length);
            mention_token_at(text, cursor)
        })
    });
    let is_open = Memo::new(move |_| {
        let current = token.get();
        let Some(current) = current else {
            return false;
        };
        let is_dismissed = dismissed_start.get() == Some(current.start);
        let is_showing = is_focused.get() || shows_unfocused.get();
        !is_dismissed && is_showing
    });
    let query = Memo::new(move |_| token.with(|current| query_of(current.as_ref())));
    let groups = Memo::new(move |_| {
        let found = mentions.with(|taken| query.with(|text| matches_of(taken, text)));
        groups_of(&found)
    });
    let flat = Memo::new(move |_| groups.with(|all| flat_of(all)));
    let flat_ids = move || flat.with(|items| ids_of(items));
    let active_id = Memo::new(move |_| active_id_of(&flat_ids(), highlighted_id.get()));
    let has_mentions = Memo::new(move |_| mentions.with(|items| !items.is_empty()));
    let has_content = Memo::new(move |_| {
        let has_text = value.with(|text| !text.trim().is_empty());
        has_mentions.get() || has_text
    });
    let descendant_prefix = option_prefix.clone();
    let active_descendant = Signal::derive(move || {
        let active = active_id.get();
        active_descendant_of(is_open.get(), &descendant_prefix, active.as_deref())
    });
    let results_message = Signal::derive(move || {
        let count = flat.with(Vec::len);
        results_message_of(is_open.get(), count, shows_unfocused.get())
    });
    let spoken_notice = Signal::derive(move || {
        let text = notice.get();
        spoken_unless(shows_unfocused.get(), &text).to_string()
    });
    use_autosize(shell, value.into(), MAX_HEIGHT);
    use_active_row_in_view(list_id.clone(), active_descendant);

    let move_by = move |step: isize| {
        let ids = flat_ids();
        let active = active_id.get_untracked();
        let current = ids.iter().position(|id| Some(id) == active.as_ref());
        let Some(next) = wrapped_index_of(current, step, ids.len()) else {
            return;
        };
        let found = flat.with_untracked(|items| items.get(next).map(|item| item.id));
        if let Some(id) = found {
            highlighted_id.set(Some(id));
        }
    };
    let jump_group = move |step: isize| {
        let active = active_id.get_untracked();
        let target = groups.with_untracked(|all| {
            let current = group_index_of(all, active.as_deref());
            let next = wrapped_index_of(current, step, all.len())?;
            let group = all.get(next)?;
            group.items.first().map(|item| item.id)
        });
        if let Some(id) = target {
            highlighted_id.set(Some(id));
        }
    };
    let pick = move |item: MentionItem| {
        let Some(current) = token.get_untracked() else {
            return;
        };
        let edit = value.with_untracked(|text| text_without_token(text, &current));
        let next_caret = edit.caret;
        caret.set(caret_after_of(&edit));
        value.set(edit.text);
        mentions.update(|items| items.push(item));
        dismissed_start.set(None);
        notice.set(format!("{} attached", item.name));
        place_caret(shell.get_untracked(), next_caret);
    };
    let pick_highlighted = move || {
        let active = active_id.get_untracked();
        let found = flat.with_untracked(|items| {
            let mut entries = items.iter();
            entries
                .find(|entry| Some(entry.id) == active.as_deref())
                .copied()
        });
        if let Some(item) = found {
            pick(item);
        }
    };
    let actions = ComposerActions {
        move_by: Callback::new(move_by),
        jump_group: Callback::new(jump_group),
        pick_highlighted: Callback::new(move |()| pick_highlighted()),
    };
    handle.actions.set_value(Some(actions));
    let remove_mention = move |item_id: &'static str| {
        let removed = mentions.with_untracked(|items| {
            let mut entries = items.iter();
            entries
                .find(|mention| mention.id == item_id)
                .map(|mention| mention.name)
        });
        mentions.update(|items| items.retain(|mention| mention.id != item_id));
        let name = removed.unwrap_or("Mention");
        notice.set(format!("{name} removed"));
    };
    let dismiss = move || {
        let Some(current) = token.get_untracked() else {
            return;
        };
        dismissed_start.set(Some(current.start));
    };
    let send = move || {
        if !has_content.get_untracked() {
            return;
        }
        let attached = mentions.get_untracked();
        on_send.run(MentionMessage { mentions: attached });
        value.set(String::new());
        mentions.set(Vec::new());
        caret.set(None);
        notice.set("Message sent".to_string());
    };
    let change_value = move |event: ev::Event| {
        let field = event_target::<HtmlTextAreaElement>(&event);
        caret.set(caret_of_field(&field));
        dismissed_start.set(None);
        value.set(field.value());
    };
    let follow_selection = move |event: ev::Event| {
        let field = event_target::<HtmlTextAreaElement>(&event);
        caret.set(caret_of_field(&field));
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let key = event.key();
        if is_open.get_untracked() {
            let is_enter = key == "Enter" && !event.shift_key();
            let has_several_groups = groups.with_untracked(Vec::len) > 1;
            let can_jump = key == "Tab" && has_several_groups;
            if key == "ArrowDown" {
                event.prevent_default();
                move_by(1);
                return;
            }
            if key == "ArrowUp" {
                event.prevent_default();
                move_by(-1);
                return;
            }
            if is_enter {
                event.prevent_default();
                pick_highlighted();
                return;
            }
            if can_jump {
                event.prevent_default();
                jump_group(step_of_tab(&event));
                return;
            }
            if key == "Escape" {
                event.prevent_default();
                dismiss();
                return;
            }
        }
        if is_send_key(&event) {
            event.prevent_default();
            send();
            return;
        }
        let is_backspace = key == "Backspace";
        let is_value_empty = value.with_untracked(String::is_empty);
        let is_empty_backspace = is_backspace && is_value_empty;
        let can_remove_last = is_empty_backspace && has_mentions.get_untracked();
        if !can_remove_last {
            return;
        }
        event.prevent_default();
        let last = mentions.with_untracked(|items| items.last().map(|item| item.id));
        if let Some(last) = last {
            remove_mention(last);
        }
    };
    let chip_list = use_presence_list(mentions, |item: &MentionItem| item.id, PresenceMode::Sync);
    let list_presence = use_presence(is_open, rise_motion);
    let chips_class = move || cn(&["flex flex-wrap gap-1.5", chip_space_of(has_mentions.get())]);
    let send_label = move || send_label_of(has_content.get());
    let cannot_send = Signal::derive(move || !has_content.get());
    let remove_callback = Callback::new(remove_mention);
    let hover = Callback::new(move |id: &'static str| highlighted_id.set(Some(id)));
    let pick_callback = Callback::new(pick);
    let query_text = Signal::derive(move || query.get());
    let controls = list_id.clone();
    let list_view = move || {
        view! {
            <MentionList
                groups=groups
                query=query_text
                list_id=list_id.clone()
                active_id=active_id
                option_prefix=option_prefix.clone()
                pressed_key=pressed_key
                tiles=tiles
                glide=glide
                on_hover=hover
                on_pick=pick_callback
            />
        }
    };

    view! {
        <div class="relative flex w-full flex-col gap-2">
            <div class=SHELL node_ref=shell>
                <AnimatedSize>
                    <ul aria-label="Attached context" class=chips_class>
                        <For each=move || chip_list.rows() key=|row| row.key let:row>
                            <MentionChip
                                item=row.item
                                presence=row.presence
                                tiles=tiles
                                glide=glide
                                on_remove=remove_callback
                            />
                        </For>
                    </ul>
                    <Textarea
                        value=value
                        class=FIELD
                        attr:rows="1"
                        attr:aria-label="Message"
                        attr:aria-autocomplete="list"
                        attr:aria-controls=controls
                        attr:aria-activedescendant=move || active_descendant.get()
                        attr:placeholder=PLACEHOLDER
                        on:input=change_value
                        on:select=follow_selection
                        on:keyup=move |event: ev::KeyboardEvent| follow_selection(event.into())
                        on:mouseup=move |event: ev::MouseEvent| follow_selection(event.into())
                        on:keydown=handle_keys
                        on:focus=move |_| is_focused.set(true)
                        on:blur=move |_| is_focused.set(false)
                    />
                </AnimatedSize>
                <div class="flex items-center gap-2 pt-1">
                    <p class="text-muted-foreground flex min-w-0 flex-1 items-baseline gap-1 ps-2 text-xs">
                        <MentionSummary mentions=mentions />
                    </p>
                    <Button
                        r#type="button"
                        size=ButtonSize::Icon
                        attr:aria-label=send_label
                        disabled=cannot_send
                        focusable_when_disabled=true
                        on_click=Callback::new(move |_| send())
                    >
                        <ArrowUpIcon />
                    </Button>
                </div>
            </div>
            <Show when=move || list_presence.is_mounted()>
                <div style=move || list_presence.style() node_ref=list_presence.node()>
                    {list_view.clone()}
                </div>
            </Show>
            <LiveRegion message=results_message />
            <LiveRegion message=spoken_notice />
        </div>
    }
}

fn starting_value_of(is_resting: bool) -> String {
    if is_resting {
        return format!("{QUESTION} @pol");
    }
    format!("{QUESTION} @")
}

fn starting_mentions_of(is_resting: bool) -> Vec<MentionItem> {
    if is_resting {
        return vec![ITEMS[0]];
    }
    Vec::new()
}

fn footnote_of(sent_count: usize) -> String {
    if sent_count > 0 {
        let mentions = count_of(sent_count, "mention", None);
        return format!("Sent with {mentions}");
    }
    "Illustrative token estimates on sample files".to_string()
}

/// The composer typing two mentions on its own: one picked with the
/// arrows, one by jumping to its group with Tab.
#[component]
fn MentionDemo(is_resting: bool) -> impl IntoView {
    let value = RwSignal::new(starting_value_of(is_resting));
    let mentions = RwSignal::new(starting_mentions_of(is_resting));
    let sent_count = RwSignal::new(0usize);
    let composer = MentionComposerHandle::default();
    let (pressed, press) = use_press::<ListKey>();
    let reset_demo = move || {
        value.set(starting_value_of(false));
        mentions.set(Vec::new());
    };
    let note_sent =
        Callback::new(move |message: MentionMessage| sent_count.set(message.mentions.len()));
    let type_mention = Callback::new(move |typed: String| value.set(format!("{QUESTION} {typed}")));
    let typing = TypingOptions {
        start_after: 1500.0,
        character_ms: 140.0,
    };
    let mut steps = typing_steps("@inv", type_mention, typing);
    steps.extend([
        AutoplayStep::new(1000.0, move || press.run(ListKey::Move)),
        AutoplayStep::new(PRESS_LEAD, move || composer.move_by(1)),
        AutoplayStep::new(800.0, move || press.run(ListKey::Move)),
        AutoplayStep::new(PRESS_LEAD, move || composer.move_by(-1)),
        AutoplayStep::new(900.0, move || press.run(ListKey::Enter)),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
    ]);
    steps.extend(typing_steps("@pol", type_mention, typing));
    steps.extend([
        AutoplayStep::new(1000.0, move || press.run(ListKey::Tab)),
        AutoplayStep::new(PRESS_LEAD, move || composer.jump_group(1)),
        AutoplayStep::new(900.0, move || press.run(ListKey::Enter)),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
        AutoplayStep::new(2800.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let footnote = move || footnote_of(sent_count.get());

    view! {
        <div node_ref=demo.node_ref class="@container flex min-h-[27rem] w-full max-w-[32rem] flex-col gap-2">
            <MentionComposer
                value=value
                mentions=mentions
                shows_unfocused=demo.is_autoplaying
                on_send=note_sent
                handle=composer
                pressed_key=pressed
            />
            <p class="text-muted-foreground h-5 px-1 text-xs">{footnote}</p>
        </div>
    }
}

/// A composer where `@` attaches files, symbols, diffs, docs and pages,
/// each picked from a grouped list and kept as a chip with its token
/// estimate.
#[component]
pub fn Prompt12() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    // A change of preference starts the demonstration again, at rest or
    // playing.
    move || {
        let is_resting = should_reduce_motion.get();
        view! { <MentionDemo is_resting=is_resting /> }
    }
}

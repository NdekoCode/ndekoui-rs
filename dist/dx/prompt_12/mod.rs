use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowUpIcon, BookOpenIcon, CodeIcon, FileTextIcon, GitCompareIcon, GlobeIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, Transition, TravelGroup, use_presence, use_presence_list,
    use_row_presence, use_travel, use_travel_group,
};
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::list_keys::{ListKey, ListKeys};
use self::parts::marked::{Marked, includes_query};
use self::parts::option_list::{active_id_of, wrapped_index_of};
use self::parts::use_active_row::use_active_row_in_view;
use self::parts::use_autosize::{is_send_key, use_autosize};
use crate::components::motion_number::MotionNumber;
use crate::components::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::motion_presets::{fade_presence, rise_presence_of, spring_of};
use crate::components::words::{count_of, noun_of};
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::kbd::Kbd;
use crate::components::live_region::LiveRegion;
use crate::components::textarea::Textarea;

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

/// Sends the caret of the field the sent selector finds, in UTF-16 units.
const READ_CARET: &str = r#"
const selector = await dioxus.recv();
const field = document.querySelector(selector);
dioxus.send(field ? field.selectionStart : null);
"#;

/// Puts the caret at the sent place once the page shows the new text,
/// while the field has the focus.
const PLACE_CARET: &str = r#"
const [selector, caret] = await dioxus.recv();
requestAnimationFrame(() => {
  const field = document.querySelector(selector);
  const isTyping = document.activeElement === field;
  if (field && isTyping) {
    field.setSelectionRange(caret, caret);
  }
});
"#;

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Clone, Copy, PartialEq)]
struct ComposerActions {
    move_by: Callback<isize>,
    jump_group: Callback<isize>,
    pick_highlighted: Callback<()>,
}

/// Moves, jumps and picks from outside, for a demonstration.
#[derive(Clone, Copy, PartialEq)]
struct MentionComposerHandle {
    actions: CopyValue<Option<ComposerActions>>,
}

impl MentionComposerHandle {
    fn move_by(&self, step: isize) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.move_by.call(step);
    }

    fn jump_group(&self, step: isize) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.jump_group.call(step);
    }

    fn pick_highlighted(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick_highlighted.call(());
    }
}

fn use_composer_handle() -> MentionComposerHandle {
    let actions = use_hook(|| CopyValue::new(None));
    MentionComposerHandle { actions }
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

fn kind_icon_of(kind: MentionKind) -> Element {
    match kind {
        MentionKind::File => rsx! {
            FileTextIcon {}
        },
        MentionKind::Symbol => rsx! {
            CodeIcon {}
        },
        MentionKind::Diff => rsx! {
            GitCompareIcon {}
        },
        MentionKind::Doc => rsx! {
            BookOpenIcon {}
        },
        MentionKind::Page => rsx! {
            GlobeIcon {}
        },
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

/// The token at the caret, or at the end of the text when no caret is
/// known.
fn token_of(value: &str, caret: Option<usize>) -> Option<MentionToken> {
    let length = utf16_length_of(value);
    let chosen = caret.unwrap_or(length);
    let cursor = chosen.min(length);
    mention_token_at(value, cursor)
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

fn step_of_tab(event: &KeyboardEvent) -> isize {
    if event.modifiers().shift() {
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

fn query_of(token: Option<&MentionToken>) -> String {
    let Some(token) = token else {
        return String::new();
    };
    token.query.clone()
}

/// The caret of the field the selector finds, when the page can tell.
async fn caret_of(selector: String) -> Option<usize> {
    let script = document::eval(READ_CARET);
    let sent = script.send(selector);
    if sent.is_err() {
        return None;
    }
    let answer = script.join::<Option<usize>>().await;
    answer.ok().flatten()
}

fn place_caret(selector: String, caret: usize) {
    let script = document::eval(PLACE_CARET);
    let _ = script.send((selector, caret));
}

/// One thing to attach, with the typed part of its name and path marked.
#[component]
fn OptionRow(
    item: MentionItem,
    query: String,
    option_id: String,
    is_active: bool,
    tiles: TravelGroup,
    glide: Transition,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<MentionItem>,
) -> Element {
    let tile = use_travel(tiles.part(item.id), glide);
    let classes = cn(&[ROW, active_tone_of(is_active)]);
    let tile_classes = cn(&[TILE, "size-7 rounded-md"]);
    rsx! {
        div {
            id: option_id,
            role: "option",
            aria_selected: "{is_active}",
            onmousemove: move |_| on_hover.call(item.id),
            onclick: move |_| on_pick.call(item),
            class: classes,
            span {
                class: tile_classes,
                "data-ndekoui-travel": tile.mark(),
                onmounted: move |event| tile.on_mounted(event),
                {kind_icon_of(item.kind)}
            }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium",
                    Marked { text: item.name.to_string(), query: query.clone() }
                }
                span { class: "text-muted-foreground truncate font-mono text-[11px]",
                    Marked { text: item.path.to_string(), query: query.clone() }
                }
            }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                {token_text_of(item.tokens)}
            }
        }
    }
}

/// The things that match, grouped by kind, with the keys of the list
/// under them.
#[component]
fn MentionList(
    groups: Vec<MentionGroup>,
    query: String,
    list_id: String,
    active_id: Option<String>,
    option_prefix: String,
    pressed_key: Option<ListKey>,
    tiles: TravelGroup,
    glide: Transition,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<MentionItem>,
) -> Element {
    let has_groups = groups.len() > 1;
    let is_empty = groups.is_empty();
    rsx! {
        div { class: "surface-raised flex flex-col overflow-hidden rounded-xl",
            div {
                id: list_id,
                role: "listbox",
                aria_label: "Context to attach",
                onmousedown: move |event: MouseEvent| event.prevent_default(),
                class: "relative flex max-h-56 flex-col overflow-y-auto p-1",
                if is_empty {
                    p { class: "text-muted-foreground px-2 py-6 text-center text-xs",
                        "Nothing matches “{query}”. Keep typing, or press Escape."
                    }
                }
                for group in groups {
                    div {
                        key: "{group.title}",
                        role: "group",
                        aria_label: group.title,
                        class: "flex flex-col",
                        p {
                            aria_hidden: "true",
                            class: "text-muted-foreground px-2 pt-2 pb-1 text-xs font-medium",
                            "{group.title}"
                        }
                        for item in group.items {
                            OptionRow {
                                key: "{item.id}",
                                item,
                                query: query.clone(),
                                option_id: format!("{option_prefix}-{}", item.id),
                                is_active: active_id.as_deref() == Some(item.id),
                                tiles,
                                glide,
                                on_hover,
                                on_pick,
                            }
                        }
                    }
                }
            }
            ListKeys {
                pressed: pressed_key,
                has_groups,
                enter_label: "attaches",
                class: "bg-foreground/[0.03] px-3 py-2",
            }
        }
    }
}

/// One attached thing, its tile arriving from the list row it was picked
/// from.
#[component]
fn MentionChip(
    item: MentionItem,
    presence: PresenceRow,
    tiles: TravelGroup,
    glide: Transition,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    let tile = use_travel(tiles.part(item.id), glide);
    let tile_classes = cn(&[TILE, "size-6 rounded-[5px]"]);
    rsx! {
        li {
            class: CHIP,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            span {
                class: tile_classes,
                "data-ndekoui-travel": tile.mark(),
                onmounted: move |event| tile.on_mounted(event),
                {kind_icon_of(item.kind)}
            }
            span { class: "min-w-0 truncate text-xs font-medium", "{item.name}" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Remove {item.name}",
                onclick: move |_| on_remove.call(item.id),
                class: "text-muted-foreground size-6",
                XIcon { class: "size-3" }
            }
        }
    }
}

/// The count of what is attached and its tokens, or what `@` does.
#[component]
fn MentionSummary(mentions: Vec<MentionItem>) -> Element {
    let count = mentions.len();
    if count == 0 {
        return rsx! {
            span { class: "truncate",
                Kbd { "@" }
                " attaches files, symbols, diffs, docs and pages"
            }
        };
    }
    let total = total_tokens_of(&mentions);
    let noun = noun_of(count, "mention", None);
    rsx! {
        span { class: "truncate",
            MotionNumber { value: number_of(count) }
            " {noun}, about "
            MotionNumber { value: f64::from(total) }
            " tokens"
        }
    }
}

/// A composer where `@` lists files, symbols, diffs, docs and pages to
/// attach; each one picked becomes a chip above the text.
#[component]
fn MentionComposer(
    value: Signal<String>,
    mentions: Signal<Vec<MentionItem>>,
    /// Shows the list without focus, for a demonstration.
    shows_unfocused: bool,
    on_send: EventHandler<MentionMessage>,
    handle: MentionComposerHandle,
    /// The key a demonstration is holding down in the list.
    pressed_key: Option<ListKey>,
) -> Element {
    let mut value = value;
    let mut mentions = mentions;
    let mut is_focused = use_signal(|| false);
    let mut highlighted_id = use_signal(|| None::<&'static str>);
    let mut dismissed_start = use_signal(|| None::<usize>);
    let mut caret = use_signal(|| None::<usize>);
    let mut notice = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let rise_motion = rise_presence_of(reduce);
    let glide = spring_of(reduce);
    let tiles = use_travel_group();
    let list_id = use_id();
    let option_prefix = use_id();
    let current_value = value.cloned();
    let attached = mentions.cloned();
    let autosize = use_autosize(&current_value, MAX_HEIGHT);
    let token = token_of(&current_value, caret());
    let token_start = token.as_ref().map(|found| found.start);
    let has_token = token.is_some();
    let is_dismissed = has_token && token_start == dismissed_start();
    let is_showing = is_focused() || shows_unfocused;
    let is_kept = has_token && !is_dismissed;
    let is_open = is_kept && is_showing;
    let query = query_of(token.as_ref());
    let current_groups = move || {
        let text = value.read();
        let found_token = token_of(&text, caret());
        let found_query = query_of(found_token.as_ref());
        let found = matches_of(&mentions.read(), &found_query);
        groups_of(&found)
    };
    let current_active = move || {
        let groups = current_groups();
        let flat = flat_of(&groups);
        let ids = ids_of(&flat);
        active_id_of(&ids, highlighted_id.cloned())
    };
    let groups = current_groups();
    let flat = flat_of(&groups);
    let active_id = current_active();
    let has_mentions = !attached.is_empty();
    let has_text = !current_value.trim().is_empty();
    let has_content = has_mentions || has_text;
    let active_descendant = active_descendant_of(is_open, &option_prefix, active_id.as_deref());
    let results_message = results_message_of(is_open, flat.len(), shows_unfocused);
    let notice_text = notice.cloned();
    let spoken_notice = spoken_unless(shows_unfocused, &notice_text).to_string();
    use_active_row_in_view(&list_id, active_descendant.clone());

    let mut move_by = move |step: isize| {
        let found = flat_of(&current_groups());
        let ids = ids_of(&found);
        let active = current_active();
        let current = ids.iter().position(|id| Some(id) == active.as_ref());
        let Some(next) = wrapped_index_of(current, step, ids.len()) else {
            return;
        };
        let Some(item) = found.get(next) else {
            return;
        };
        highlighted_id.set(Some(item.id));
    };
    let mut jump_group = move |step: isize| {
        let all = current_groups();
        let active = current_active();
        let current = group_index_of(&all, active.as_deref());
        let Some(next) = wrapped_index_of(current, step, all.len()) else {
            return;
        };
        let Some(group) = all.get(next) else {
            return;
        };
        let Some(first) = group.items.first() else {
            return;
        };
        highlighted_id.set(Some(first.id));
    };
    let mut pick = move |item: MentionItem| {
        let text = value.cloned();
        let Some(found_token) = token_of(&text, caret()) else {
            return;
        };
        let edit = text_without_token(&text, &found_token);
        let next_caret = edit.caret;
        caret.set(caret_after_of(&edit));
        value.set(edit.text);
        mentions.with_mut(|items| items.push(item));
        dismissed_start.set(None);
        notice.set(format!("{} attached", item.name));
        place_caret(autosize.selector(), next_caret);
    };
    let mut pick_highlighted = move || {
        let found = flat_of(&current_groups());
        let active = current_active();
        let mut entries = found.iter();
        let picked = entries.find(|entry| Some(entry.id) == active.as_deref());
        if let Some(item) = picked.copied() {
            pick(item);
        }
    };
    let move_callback = use_callback(move |step: isize| move_by(step));
    let jump_callback = use_callback(move |step: isize| jump_group(step));
    let pick_callback = use_callback(move |()| pick_highlighted());
    let mut kept = handle.actions;
    kept.set(Some(ComposerActions {
        move_by: move_callback,
        jump_group: jump_callback,
        pick_highlighted: pick_callback,
    }));
    let mut remove_mention = move |item_id: &'static str| {
        let current = mentions.cloned();
        let mut entries = current.iter();
        let removed = entries.find(|mention| mention.id == item_id);
        let name = removed.map_or("Mention", |mention| mention.name);
        mentions.with_mut(|items| items.retain(|mention| mention.id != item_id));
        notice.set(format!("{name} removed"));
    };
    let mut dismiss = move || {
        let text = value.cloned();
        let Some(found_token) = token_of(&text, caret()) else {
            return;
        };
        dismissed_start.set(Some(found_token.start));
    };
    let mut send = move || {
        if !has_content {
            return;
        }
        let sent = mentions.cloned();
        on_send.call(MentionMessage { mentions: sent });
        value.set(String::new());
        mentions.set(Vec::new());
        caret.set(None);
        notice.set("Message sent".to_string());
    };
    let has_several_groups = groups.len() > 1;
    let is_value_empty = current_value.is_empty();
    let last_id = attached.last().map(|item| item.id);
    let follow_selection = move || {
        let selector = autosize.selector();
        spawn(async move {
            let read = caret_of(selector).await;
            caret.set(read);
        });
    };
    let change_value = move |event: FormEvent| {
        dismissed_start.set(None);
        value.set(event.value());
        follow_selection();
    };
    let handle_keys = move |event: KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let key = event.key();
        if is_open {
            let is_shift_held = event.modifiers().shift();
            let is_enter = key == Key::Enter && !is_shift_held;
            let can_jump = key == Key::Tab && has_several_groups;
            if key == Key::ArrowDown {
                event.prevent_default();
                move_by(1);
                return;
            }
            if key == Key::ArrowUp {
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
            if key == Key::Escape {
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
        let is_backspace = key == Key::Backspace;
        let is_empty_backspace = is_backspace && is_value_empty;
        let can_remove_last = is_empty_backspace && has_mentions;
        if !can_remove_last {
            return;
        }
        event.prevent_default();
        if let Some(last_id) = last_id {
            remove_mention(last_id);
        }
    };
    let chip_list = use_presence_list(&attached, |item: &MentionItem| item.id, PresenceMode::Sync);
    let chip_rows = chip_list.rows();
    let list_presence = use_presence(is_open, rise_motion);
    let chips_class = cn(&["flex flex-wrap gap-1.5", chip_space_of(has_mentions)]);
    let field_text = current_value.clone();

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            // React follows the caret on each selection change; clicks in
            // the field are caught here, keys on the field itself.
            div { class: SHELL, onmouseup: move |_| follow_selection(),
                AnimatedSize {
                    ul { aria_label: "Attached context", class: chips_class,
                        for row in chip_rows {
                            MentionChip {
                                key: "{row.key}",
                                item: row.item,
                                presence: row.presence,
                                tiles,
                                glide,
                                on_remove: move |item_id: &'static str| remove_mention(item_id),
                            }
                        }
                    }
                    Textarea {
                        value: field_text,
                        class: FIELD,
                        rows: "1",
                        aria_label: "Message",
                        aria_autocomplete: "list",
                        aria_controls: list_id.clone(),
                        aria_activedescendant: active_descendant,
                        placeholder: PLACEHOLDER,
                        "data-ndekoui-autosize": autosize.mark(),
                        oninput: change_value,
                        onkeyup: move |_| follow_selection(),
                        onkeydown: handle_keys,
                        onfocus: move |_| is_focused.set(true),
                        onblur: move |_| is_focused.set(false),
                        onmounted: move |_| autosize.on_mounted(),
                    }
                }
                div { class: "flex items-center gap-2 pt-1",
                    p { class: "text-muted-foreground flex min-w-0 flex-1 items-baseline gap-1 ps-2 text-xs",
                        MentionSummary { mentions: attached }
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Icon,
                        aria_label: send_label_of(has_content),
                        disabled: !has_content,
                        focusable_when_disabled: true,
                        onclick: move |_| send(),
                        ArrowUpIcon {}
                    }
                }
            }
            if list_presence.is_mounted() {
                div {
                    style: list_presence.style(),
                    "data-ndekoui-presence": list_presence.mark(),
                    onmounted: move |mounted| list_presence.on_mounted(mounted),
                    MentionList {
                        groups,
                        query,
                        list_id: list_id.clone(),
                        active_id,
                        option_prefix,
                        pressed_key,
                        tiles,
                        glide,
                        on_hover: move |id: &'static str| highlighted_id.set(Some(id)),
                        on_pick: move |item: MentionItem| pick(item),
                    }
                }
            }
            LiveRegion { message: results_message }
            LiveRegion { message: spoken_notice }
        }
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
fn MentionDemo(is_resting: bool) -> Element {
    let mut value = use_signal(|| starting_value_of(is_resting));
    let mut mentions = use_signal(|| starting_mentions_of(is_resting));
    let mut sent_count = use_signal(|| 0usize);
    let composer = use_composer_handle();
    let (pressed, press) = use_press::<ListKey>();
    let typing = TypingOptions {
        start_after: 1500.0,
        character_ms: 140.0,
    };
    let mut steps = typing_steps(
        "@inv",
        move |typed: String| value.set(format!("{QUESTION} {typed}")),
        typing,
    );
    steps.extend([
        AutoplayStep::new(1000.0, move || press.call(ListKey::Move)),
        AutoplayStep::new(PRESS_LEAD, move || composer.move_by(1)),
        AutoplayStep::new(800.0, move || press.call(ListKey::Move)),
        AutoplayStep::new(PRESS_LEAD, move || composer.move_by(-1)),
        AutoplayStep::new(900.0, move || press.call(ListKey::Enter)),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
    ]);
    steps.extend(typing_steps(
        "@pol",
        move |typed: String| value.set(format!("{QUESTION} {typed}")),
        typing,
    ));
    steps.extend([
        AutoplayStep::new(1000.0, move || press.call(ListKey::Tab)),
        AutoplayStep::new(PRESS_LEAD, move || composer.jump_group(1)),
        AutoplayStep::new(900.0, move || press.call(ListKey::Enter)),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
        AutoplayStep::new(2800.0, hold),
    ]);
    let options = AutoplayOptions::new().loop_after(1600.0).on_reset(move || {
        value.set(starting_value_of(false));
        mentions.set(Vec::new());
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let footnote = footnote_of(sent_count());

    rsx! {
        div {
            class: "@container flex min-h-[27rem] w-full max-w-[32rem] flex-col gap-2",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            MentionComposer {
                value,
                mentions,
                shows_unfocused: autoplay.is_autoplaying(),
                on_send: move |message: MentionMessage| sent_count.set(message.mentions.len()),
                handle: composer,
                pressed_key: pressed.cloned(),
            }
            p { class: "text-muted-foreground h-5 px-1 text-xs", "{footnote}" }
        }
    }
}

/// A composer where `@` attaches files, symbols, diffs, docs and pages,
/// each picked from a grouped list and kept as a chip with its token
/// estimate.
#[component]
pub fn Prompt12() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_resting = should_reduce_motion();
    // A change of preference starts the demonstration again, at rest or
    // playing.
    rsx! {
        MentionDemo { key: "{is_resting}", is_resting }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

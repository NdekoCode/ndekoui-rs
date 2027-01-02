use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpIcon, BookOpenIcon, CodeIcon, FileTextIcon, GitCompareIcon, GlobeIcon, XIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, Transition, TravelGroup, use_presence, use_presence_list,
    use_row_presence, use_travel, use_travel_group,
};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::lib::motion_presets::{fade_presence, rise_presence_of, spring_of};
use crate::components::lib::recipes::control_recipe;
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;

use super::parts::list_keys::{ListKey, ListKeys};
use super::parts::marked::{Marked, includes_query};
use super::parts::option_list::{active_id_of, wrapped_index_of};
use super::parts::use_active_row::use_active_row_in_view;
use super::parts::use_autosize::{is_send_key, use_autosize};

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .relative()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .svg_default(|look| look.size_3p5())
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .cursor_default()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2()
        .transition(Moves::COLORS, 100, Curve::Default)
}

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h_8()
        .max_w_full()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .pl_1()
        .pr_0p5()
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn field_look() -> Look {
    Look::new()
        .max_h_auto()
        .min_h_10()
        .border_0()
        .bg(transparent_black())
        .px_2()
        .py_1p5()
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

const PLACEHOLDER: &str = "Ask something, or type @ to attach context";

const MAX_HEIGHT: f64 = 120.0;

const QUESTION: &str = "Why does the total differ by a cent?";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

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
    tokens: u32,
}

#[derive(Clone, PartialEq)]
struct MentionMessage {
    mentions: Vec<MentionItem>,
}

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

#[derive(Clone)]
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

#[derive(Clone, PartialEq)]
struct ComposerActions {
    move_by: Callback<isize>,
    jump_group: Callback<isize>,
    pick_highlighted: Callback<()>,
}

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

#[track_caller]
fn use_composer_handle(window: &mut Window, cx: &mut App) -> MentionComposerHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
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

fn kind_icon_of(kind: MentionKind) -> AnyElement {
    match kind {
        MentionKind::File => FileTextIcon::new().into_any_element(),
        MentionKind::Symbol => CodeIcon::new().into_any_element(),
        MentionKind::Diff => GitCompareIcon::new().into_any_element(),
        MentionKind::Doc => BookOpenIcon::new().into_any_element(),
        MentionKind::Page => GlobeIcon::new().into_any_element(),
    }
}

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

fn length_of(text: &str) -> usize {
    text.chars().count()
}

fn byte_index_of(text: &str, at: usize) -> usize {
    let after = text.char_indices().nth(at);
    after.map_or(text.len(), |(index, _)| index)
}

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
    let start = length_of(&before[..at_index]);
    let token = MentionToken {
        start,
        end: cursor,
        query: query.to_string(),
    };
    Some(token)
}

fn token_of(value: &str, caret: Option<usize>) -> Option<MentionToken> {
    let length = length_of(value);
    let chosen = caret.unwrap_or(length);
    let cursor = chosen.min(length);
    mention_token_at(value, cursor)
}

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

fn caret_after_of(edit: &TextEdit) -> Option<usize> {
    let is_at_end = edit.caret >= length_of(&edit.text);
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

fn step_of_tab(event: &KeyDownEvent) -> isize {
    if event.keystroke.modifiers.shift {
        return -1;
    }
    1
}

fn active_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().bg(theme().foreground.opacity(0.05));
    }
    Look::new()
}

fn send_label_of(has_content: bool) -> &'static str {
    if has_content {
        return "Send";
    }
    "Send, write something first"
}

fn chip_space_of(has_mentions: bool) -> Look {
    if has_mentions {
        return Look::new().px_1().pt_1().pb_1p5();
    }
    Look::new()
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

/// Only where someone types: the demonstration never takes the focus.
fn place_caret(selector: &str, caret: usize) {
    if page::has_focus_inside(selector) {
        page::select_range_on(selector, caret, caret);
    }
}

struct OptionRow {
    key: Key,
    item: MentionItem,
    query: String,
    option_id: String,
    is_active: bool,
    tiles: TravelGroup,
    glide: Transition,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<MentionItem>,
}

component!(OptionRow);

impl OptionRow {
    #[track_caller]
    pub fn new(item: MentionItem, tiles: TravelGroup, glide: Transition) -> Self {
        Self {
            key: Key::here(),
            item,
            query: String::new(),
            option_id: String::new(),
            is_active: false,
            tiles,
            glide,
            on_hover: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn option_id(mut self, option_id: impl Into<String>) -> Self {
        self.option_id = option_id.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(&'static str) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(MentionItem) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for OptionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            query,
            option_id,
            is_active,
            tiles,
            glide,
            on_hover,
            on_pick,
            ..
        } = self;

        let tile = use_travel(window, cx, tiles.part(item.id), glide);
        let looks = cn([row_look(), active_tone_of(is_active)]);
        let tile_looks = cn([tile_look(), Look::new().size_7().rounded(theme().radius_md)]);
        html::tag()
            .look(looks)
            .id(option_id)
            .role(Role::ListBoxOption)
            .aria_selected(is_active)
            .on_mouse_move({
                let item = item.clone();
                move |_| on_hover.call(item.id)
            })
            .on_click({
                let item = item.clone();
                move |_| on_pick.call(item)
            })
            .child(
                div()
                    .look(tile_looks)
                    .child(kind_icon_of(item.kind))
                    .carried(tile),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                Marked::new()
                                    .text(item.name.to_string())
                                    .query(query.clone()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .font_family(MONO)
                                    .text_size(px(11.0)),
                            )
                            .child(
                                Marked::new()
                                    .text(item.path.to_string())
                                    .query(query.clone()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(token_text_of(item.tokens)),
            )
    }
}

struct MentionList {
    key: Key,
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
}

component!(MentionList);

impl MentionList {
    #[track_caller]
    pub fn new(groups: Vec<MentionGroup>, tiles: TravelGroup, glide: Transition) -> Self {
        Self {
            key: Key::here(),
            groups,
            query: String::new(),
            list_id: String::new(),
            active_id: None,
            option_prefix: String::new(),
            pressed_key: None,
            tiles,
            glide,
            on_hover: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = list_id.into();
        self
    }

    pub fn active_id(mut self, active_id: impl Into<String>) -> Self {
        self.active_id = Some(active_id.into());
        self
    }

    pub fn option_prefix(mut self, option_prefix: impl Into<String>) -> Self {
        self.option_prefix = option_prefix.into();
        self
    }

    pub fn pressed_key(mut self, pressed_key: ListKey) -> Self {
        self.pressed_key = Some(pressed_key);
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(&'static str) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(MentionItem) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for MentionList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            groups,
            query,
            list_id,
            active_id,
            option_prefix,
            pressed_key,
            tiles,
            glide,
            on_hover,
            on_pick,
            ..
        } = self;

        let has_groups = groups.len() > 1;
        let is_empty = groups.is_empty();
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .max_h_56()
                            .flex_col()
                            .overflow_y_scroll()
                            .p_1(),
                    )
                    .id(list_id)
                    .role(Role::ListBox)
                    .aria_label("Context to attach")
                    .on_mouse_down(move |_: ClickEvent| prevent_default())
                    .when(is_empty, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_2()
                                        .py_6()
                                        .text_center()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(format!(
                                    "Nothing matches “{query}”. Keep typing, or press Escape."
                                )),
                        )
                    })
                    .children(groups.into_iter().map(|group| {
                        div()
                            .id(group.title)
                            .look(Look::new().flex().flex_col())
                            .role(Role::Group)
                            .aria_label(group.title)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2()
                                            .pt_2()
                                            .pb_1()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .data("aria-hidden", true)
                                    .child(group.title),
                            )
                            .children(group.items.into_iter().map(|item| {
                                OptionRow::new(item, tiles, glide)
                                    .key(item.id)
                                    .query(query.clone())
                                    .option_id(format!("{option_prefix}-{}", item.id))
                                    .is_active(active_id.as_deref() == Some(item.id))
                                    .on_hover({
                                        let on_hover = on_hover.clone();
                                        move |event| on_hover.call(event)
                                    })
                                    .on_pick({
                                        let on_pick = on_pick.clone();
                                        move |event| on_pick.call(event)
                                    })
                            }))
                    })),
            )
            .child(
                ListKeys::new()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .px_3()
                            .py_2(),
                    )
                    .when_some(pressed_key, |parent, pressed| parent.pressed(pressed))
                    .has_groups(has_groups)
                    .enter_label("attaches"),
            )
    }
}

struct MentionChip {
    key: Key,
    item: MentionItem,
    presence: PresenceRow,
    tiles: TravelGroup,
    glide: Transition,
    on_remove: EventHandler<&'static str>,
}

component!(MentionChip);

impl MentionChip {
    #[track_caller]
    pub fn new(
        item: MentionItem,
        presence: PresenceRow,
        tiles: TravelGroup,
        glide: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            tiles,
            glide,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for MentionChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            tiles,
            glide,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        let tile = use_travel(window, cx, tiles.part(item.id), glide);
        let tile_looks = cn([tile_look(), Look::new().size_6().rounded(px(5.0))]);
        div()
            .look(cn([chip_look(), presence.look()]))
            .child(
                div()
                    .look(tile_looks)
                    .child(kind_icon_of(item.kind))
                    .carried(tile),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(item.name),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground).size_6())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove {}", item.name))
                    .on_click(move |_| on_remove.call(item.id))
                    .child(XIcon::new().look(Look::new().size_3())),
            )
            .carried(presence)
    }
}

struct MentionSummary {
    key: Key,
    mentions: Vec<MentionItem>,
}

component!(MentionSummary);

impl MentionSummary {
    #[track_caller]
    pub fn new(mentions: Vec<MentionItem>) -> Self {
        Self {
            key: Key::here(),
            mentions,
        }
    }
}

impl RenderOnce for MentionSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mentions, .. } = self;

        let count = mentions.len();
        if count == 0 {
            return html::sentence()
                .look(Look::new().truncate())
                .child(Kbd::new().child("@"))
                .child(" attaches files, symbols, diffs, docs and pages")
                .into_any_element();
        }
        let total = total_tokens_of(&mentions);
        let noun = noun_of(count, "mention", None);
        html::sentence()
            .look(Look::new().truncate())
            .child(MotionNumber::new().value(number_of(count)))
            .child(format!(" {noun}, about "))
            .child(MotionNumber::new().value(f64::from(total)))
            .child(" tokens")
            .into_any_element()
    }
}

struct MentionComposer {
    key: Key,
    value: Signal<String>,
    mentions: Signal<Vec<MentionItem>>,
    shows_unfocused: bool,
    on_send: EventHandler<MentionMessage>,
    handle: MentionComposerHandle,
    pressed_key: Option<ListKey>,
}

component!(MentionComposer);

impl MentionComposer {
    #[track_caller]
    pub fn new(
        value: Signal<String>,
        mentions: Signal<Vec<MentionItem>>,
        handle: MentionComposerHandle,
    ) -> Self {
        Self {
            key: Key::here(),
            value,
            mentions,
            shows_unfocused: false,
            on_send: Callback::new(|_| {}),
            handle,
            pressed_key: None,
        }
    }

    pub fn shows_unfocused(mut self, shows_unfocused: bool) -> Self {
        self.shows_unfocused = shows_unfocused;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(MentionMessage) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn pressed_key(mut self, pressed_key: ListKey) -> Self {
        self.pressed_key = Some(pressed_key);
        self
    }
}

impl RenderOnce for MentionComposer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            mentions,
            shows_unfocused,
            on_send,
            handle,
            pressed_key,
            ..
        } = self;

        let is_focused = use_signal(window, cx, || false);
        let highlighted_id = use_signal(window, cx, || None::<&'static str>);
        let dismissed_start = use_signal(window, cx, || None::<usize>);
        let caret = use_signal(window, cx, || None::<usize>);
        let notice = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let rise_motion = rise_presence_of(reduce);
        let glide = spring_of(reduce);
        let tiles = use_travel_group(window, cx);
        let list_id = use_id(window, cx);
        let option_prefix = use_id(window, cx);
        let current_value = value.cloned();
        let attached = mentions.cloned();
        let autosize = use_autosize(window, cx, &current_value, MAX_HEIGHT);
        let token = token_of(&current_value, caret());
        let token_start = token.as_ref().map(|found| found.start);
        let has_token = token.is_some();
        let is_dismissed = has_token && token_start == dismissed_start();
        let is_showing = is_focused() || shows_unfocused;
        let is_kept = has_token && !is_dismissed;
        let is_open = is_kept && is_showing;
        let query = query_of(token.as_ref());
        let current_groups = {
            let caret = caret.clone();
            let mentions = mentions.clone();
            let value = value.clone();
            move || {
                let text = value.read();
                let found_token = token_of(&text, caret());
                let found_query = query_of(found_token.as_ref());
                let found = matches_of(&mentions.read(), &found_query);
                groups_of(&found)
            }
        };
        let current_active = {
            let current_groups = current_groups.clone();
            let highlighted_id = highlighted_id.clone();
            move || {
                let groups = current_groups();
                let flat = flat_of(&groups);
                let ids = ids_of(&flat);
                active_id_of(&ids, highlighted_id.cloned())
            }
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
        use_active_row_in_view(window, cx, &list_id, active_descendant.clone());

        let move_by = {
            let current_active = current_active.clone();
            let current_groups = current_groups.clone();
            let highlighted_id = highlighted_id.clone();
            move |step: isize| {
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
            }
        };
        let jump_group = {
            let current_active = current_active.clone();
            let current_groups = current_groups.clone();
            let highlighted_id = highlighted_id.clone();
            move |step: isize| {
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
            }
        };
        let pick = {
            let autosize = autosize.clone();
            let caret = caret.clone();
            let dismissed_start = dismissed_start.clone();
            let mentions = mentions.clone();
            let notice = notice.clone();
            let value = value.clone();
            move |item: MentionItem| {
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
                place_caret(&autosize.selector(), next_caret);
            }
        };
        let pick_highlighted = {
            let pick = pick.clone();
            move || {
                let found = flat_of(&current_groups());
                let active = current_active();
                let mut entries = found.iter();
                let picked = entries.find(|entry| Some(entry.id) == active.as_deref());
                if let Some(item) = picked.copied() {
                    pick(item);
                }
            }
        };
        let move_callback = use_callback(window, cx, {
            let move_by = move_by.clone();
            move |step: isize| move_by(step)
        });
        let jump_callback = use_callback(window, cx, {
            let jump_group = jump_group.clone();
            move |step: isize| jump_group(step)
        });
        let pick_callback = use_callback(window, cx, {
            let pick_highlighted = pick_highlighted.clone();
            move |()| pick_highlighted()
        });
        let kept = handle.actions;
        kept.set(Some(ComposerActions {
            move_by: move_callback,
            jump_group: jump_callback,
            pick_highlighted: pick_callback,
        }));
        let remove_mention = {
            let mentions = mentions.clone();
            let notice = notice.clone();
            move |item_id: &'static str| {
                let current = mentions.cloned();
                let mut entries = current.iter();
                let removed = entries.find(|mention| mention.id == item_id);
                let name = removed.map_or("Mention", |mention| mention.name);
                mentions.with_mut(|items| items.retain(|mention| mention.id != item_id));
                notice.set(format!("{name} removed"));
            }
        };
        let dismiss = {
            let caret = caret.clone();
            let dismissed_start = dismissed_start.clone();
            let value = value.clone();
            move || {
                let text = value.cloned();
                let Some(found_token) = token_of(&text, caret()) else {
                    return;
                };
                dismissed_start.set(Some(found_token.start));
            }
        };
        let send = {
            let caret = caret.clone();
            let has_content = has_content.clone();
            let value = value.clone();
            move || {
                if !has_content {
                    return;
                }
                let sent = mentions.cloned();
                on_send.call(MentionMessage { mentions: sent });
                value.set(String::new());
                mentions.set(Vec::new());
                caret.set(None);
                notice.set("Message sent".to_string());
            }
        };
        let has_several_groups = groups.len() > 1;
        let is_value_empty = current_value.is_empty();
        let last_id = attached.last().map(|item| item.id);
        // The caret has moved by the next task only.
        let follow_selection = move || {
            let selector = autosize.selector();
            spawn(async move {
                page::with_selection_on(&selector, move |_, end| caret.set(Some(end)));
            });
        };
        let change_value = {
            let follow_selection = follow_selection.clone();
            move |event: FormEvent| {
                dismissed_start.set(None);
                value.set(event.value());
                follow_selection();
            }
        };
        let handle_keys = {
            let has_mentions = has_mentions.clone();
            let is_open = is_open.clone();
            let remove_mention = remove_mention.clone();
            let send = send.clone();
            move |event: KeyDownEvent| {
                if html::is_composing(&event) {
                    return;
                }
                let key = html::key_of(&event);
                if is_open {
                    let is_shift_held = event.keystroke.modifiers.shift;
                    let is_enter = key == WebKey::Enter && !is_shift_held;
                    let can_jump = key == WebKey::Tab && has_several_groups;
                    if key == WebKey::ArrowDown {
                        prevent_default();
                        move_by(1);
                        return;
                    }
                    if key == WebKey::ArrowUp {
                        prevent_default();
                        move_by(-1);
                        return;
                    }
                    if is_enter {
                        prevent_default();
                        pick_highlighted();
                        return;
                    }
                    if can_jump {
                        prevent_default();
                        jump_group(step_of_tab(&event));
                        return;
                    }
                    if key == WebKey::Escape {
                        prevent_default();
                        dismiss();
                        return;
                    }
                }
                if is_send_key(&event) {
                    prevent_default();
                    send();
                    return;
                }
                let is_backspace = key == WebKey::Backspace;
                let is_empty_backspace = is_backspace && is_value_empty;
                let can_remove_last = is_empty_backspace && has_mentions;
                if !can_remove_last {
                    return;
                }
                prevent_default();
                if let Some(last_id) = last_id {
                    remove_mention(last_id);
                }
            }
        };
        let chip_list = use_presence_list(
            window,
            cx,
            &attached,
            |item: &MentionItem| item.id,
            PresenceMode::Sync,
        );
        let chip_rows = chip_list.rows();
        let list_presence = use_presence(window, cx, is_open, rise_motion);
        let chips_look = cn([
            Look::new().flex().flex_wrap().gap_1p5(),
            chip_space_of(has_mentions),
        ]);
        let field_text = current_value.clone();

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                html::tag()
                    .look(shell_look())
                    .on_mouse_up({
                        let follow_selection = follow_selection.clone();
                        move |_| follow_selection()
                    })
                    .child(
                        AnimatedSize::new()
                            .child(
                                div()
                                    .look(chips_look)
                                    .role(Role::List)
                                    .aria_label("Attached context")
                                    .children(chip_rows.into_iter().map(|row| {
                                        MentionChip::new(row.item, row.presence, tiles, glide)
                                            .key(row.key)
                                            .on_remove({
                                                let remove_mention = remove_mention.clone();
                                                move |item_id: &'static str| remove_mention(item_id)
                                            })
                                    })),
                            )
                            .child(
                                html::textarea()
                                    .look(cn([control_recipe(), field_look()]))
                                    .value(field_text)
                                    .rows(1)
                                    .aria_label("Message")
                                    .placeholder(PLACEHOLDER)
                                    .data(autosize.data_name(), true)
                                    .grows_to(autosize.grows_to())
                                    .on_input(change_value)
                                    .on_key_up(move |_| follow_selection())
                                    .on_key_down(handle_keys)
                                    .on_focus({
                                        let is_focused = is_focused.clone();
                                        move |_| is_focused.set(true)
                                    })
                                    .on_blur(move |_| is_focused.set(false)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2().pt_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .items_baseline()
                                            .gap_1()
                                            .pl_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(MentionSummary::new(attached)),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .size(ButtonSize::Icon)
                                    .aria_label(send_label_of(has_content))
                                    .disabled(!has_content)
                                    .focusable_when_disabled(true)
                                    .on_click(move |_| send())
                                    .child(ArrowUpIcon::new()),
                            ),
                    ),
            )
            .when(list_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(list_presence.look())
                        .child(
                            MentionList::new(groups, tiles, glide)
                                .query(query)
                                .list_id(list_id.clone())
                                .when_some(active_id, |parent, active_id| {
                                    parent.active_id(active_id)
                                })
                                .option_prefix(option_prefix)
                                .when_some(pressed_key, |parent, pressed_key| {
                                    parent.pressed_key(pressed_key)
                                })
                                .on_hover(move |id: &'static str| highlighted_id.set(Some(id)))
                                .on_pick(move |item: MentionItem| pick(item)),
                        )
                        .carried(list_presence),
                )
            })
            .child(LiveRegion::new().message(results_message))
            .child(LiveRegion::new().message(spoken_notice))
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

struct MentionDemo {
    key: Key,
    is_resting: bool,
}

component!(MentionDemo);

impl MentionDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_resting: false,
        }
    }

    pub fn is_resting(mut self, is_resting: bool) -> Self {
        self.is_resting = is_resting;
        self
    }
}

impl RenderOnce for MentionDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_resting, .. } = self;

        let value = use_signal(window, cx, || starting_value_of(is_resting));
        let mentions = use_signal(window, cx, || starting_mentions_of(is_resting));
        let sent_count = use_signal(window, cx, || 0usize);
        let composer = use_composer_handle(window, cx);
        let (pressed, press) = use_press::<ListKey>(window, cx);
        let typing = TypingOptions {
            start_after: 1500.0,
            character_ms: 140.0,
        };
        let mut steps = typing_steps(
            "@inv",
            {
                let value = value.clone();
                move |typed: String| value.set(format!("{QUESTION} {typed}"))
            },
            typing,
        );
        steps.extend([
            AutoplayStep::new(1000.0, {
                let press = press.clone();
                move || press.call(ListKey::Move)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.move_by(1)
            }),
            AutoplayStep::new(800.0, {
                let press = press.clone();
                move || press.call(ListKey::Move)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.move_by(-1)
            }),
            AutoplayStep::new(900.0, {
                let press = press.clone();
                move || press.call(ListKey::Enter)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.pick_highlighted()
            }),
        ]);
        steps.extend(typing_steps(
            "@pol",
            {
                let value = value.clone();
                move |typed: String| value.set(format!("{QUESTION} {typed}"))
            },
            typing,
        ));
        steps.extend([
            AutoplayStep::new(1000.0, {
                let press = press.clone();
                move || press.call(ListKey::Tab)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.jump_group(1)
            }),
            AutoplayStep::new(900.0, move || press.call(ListKey::Enter)),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.pick_highlighted()
            }),
            AutoplayStep::new(2800.0, hold),
        ]);
        let options = AutoplayOptions::new().loop_after(1600.0).on_reset({
            let mentions = mentions.clone();
            let value = value.clone();
            move || {
                value.set(starting_value_of(false));
                mentions.set(Vec::new());
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let footnote = footnote_of(sent_count());

        div()
            .look(cn([
                Look::new()
                    .container()
                    .flex()
                    .min_h(rems(27.0))
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                MentionComposer::new(value, mentions, composer)
                    .shows_unfocused(autoplay.is_autoplaying())
                    .on_send(move |message: MentionMessage| sent_count.set(message.mentions.len()))
                    .when_some(pressed.cloned(), |parent, pressed_key| {
                        parent.pressed_key(pressed_key)
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .h_5()
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(footnote),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

pub struct Prompt12 {
    key: Key,
}

component!(Prompt12);
ndekoui_gpui::default_new!(Prompt12);

#[allow(dead_code)]
impl Prompt12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_resting = should_reduce_motion();
        MentionDemo::new()
            .key(is_resting.to_string())
            .is_resting(is_resting)
    }
}

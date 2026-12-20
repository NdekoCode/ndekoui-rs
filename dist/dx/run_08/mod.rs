use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::progress::{number_text, percent_length};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::agent_run::format_tokens;
use crate::components::demonstration::spoken_unless;
use crate::components::motion_presets::{EASE_IN_OUT_STRONG, FADE, rise_presence_of};
use crate::components::animated_size::AnimatedSize;
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;
use crate::components::segments::{Segment, Segments};

use self::parts::compact_offer::{CompactOffer, context_announcement_of};
use self::parts::context::{
    Compaction, ContextBudget, ContextPartId, ContextSlot, free_tokens_of, level_of, percent_of,
    reserve_style,
};
use self::parts::context_header::ContextHeader;
use self::parts::treemap::{TreemapEntry, TreemapRect, squarify};
use self::parts::use_context_demo::{CompactStatus, filling_session, use_context_session};

/// A tile of the map: an item of a part, the room left, or the share held
/// for the answer.
#[derive(Clone, Debug, PartialEq)]
struct Tile {
    id: String,
    /// The key the tile keeps across layouts: the summary takes the key of
    /// the turn it turns into.
    layout_id: String,
    kind: ContextSlot,
    group: &'static str,
    label: String,
    tokens: f64,
    rect: TreemapRect,
}

/// The context the map shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MapView {
    Before,
    After,
}

impl MapView {
    const fn name(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::After => "after",
        }
    }
}

fn view_named(name: &str) -> MapView {
    if name == "before" {
        return MapView::Before;
    }
    MapView::After
}

/// How much of a tile's text fits in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TileRoom {
    None,
    Name,
    Full,
}

/// The map is laid out on a 4 by 3 field, the shape of its frame.
const FIELD_WIDTH: f64 = 100.0;

const FIELD_HEIGHT: f64 = 75.0;

const FIELD: TreemapRect = TreemapRect {
    x: 0.0,
    y: 0.0,
    width: FIELD_WIDTH,
    height: FIELD_HEIGHT,
};

/// The summary takes the place of the oldest turn, so that turn is the one
/// that turns into it.
const SUMMARY_LAYOUT_ID: &str = "turn-1";

const FREE_LABEL: &str = "Free";

const RESERVE_LABEL: &str = "Held for the answer";

/// A tile fades in, and one that leaves stays long enough to be seen on its
/// way before it is gone.
const TILE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE,
    delay: 0.0,
    exit_transition: Transition::tween(0.3, EASE_IN_OUT_STRONG),
    exit_delay: 0.0,
};

const TILE_BUTTON: &str = "focus-visible:ring-ring/40 relative block size-full cursor-pointer rounded-md text-start outline-none focus-visible:ring-[3px]";

const TILE_BOX: &str = "absolute inset-0 origin-top-left rounded-md";

const TILE_RING: &str = "ring-foreground/60 absolute inset-0 rounded-md ring-2 transition-opacity duration-150 ring-inset";

const TILE_LABEL: &str =
    "relative flex size-full flex-col items-start justify-start overflow-hidden p-1.5";

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("before", "Before"),
        Segment::new("after", "After"),
    ]
}

fn layout_id_of(item_id: &str) -> String {
    if item_id == "summary" {
        return SUMMARY_LAYOUT_ID.to_string();
    }
    item_id.to_string()
}

fn group_entries_of(budget: &ContextBudget) -> Vec<TreemapEntry> {
    let free = free_tokens_of(budget);
    let mut entries: Vec<TreemapEntry> = budget
        .parts
        .iter()
        .map(|part| TreemapEntry {
            id: part.id.key().to_string(),
            value: part.tokens,
        })
        .collect();
    entries.push(TreemapEntry {
        id: "free".to_string(),
        value: free,
    });
    entries.push(TreemapEntry {
        id: "reserve".to_string(),
        value: budget.reserve,
    });
    entries
}

fn single_tile(kind: ContextSlot, label: &'static str, tokens: f64, rect: TreemapRect) -> Tile {
    let id = kind.key().to_string();
    Tile {
        id: id.clone(),
        layout_id: id,
        kind,
        group: label,
        label: label.to_string(),
        tokens,
        rect,
    }
}

fn tiles_of(budget: &ContextBudget) -> Vec<Tile> {
    let groups = squarify(&group_entries_of(budget), FIELD);
    let mut tiles = Vec::new();
    for group in groups {
        if group.id == "free" {
            tiles.push(single_tile(
                ContextSlot::Free,
                FREE_LABEL,
                group.value,
                group.rect,
            ));
            continue;
        }
        if group.id == "reserve" {
            tiles.push(single_tile(
                ContextSlot::Reserve,
                RESERVE_LABEL,
                group.value,
                group.rect,
            ));
            continue;
        }
        let part = budget
            .parts
            .iter()
            .find(|candidate| candidate.id.key() == group.id);
        let Some(part) = part else {
            continue;
        };
        let items: Vec<TreemapEntry> = part
            .items
            .iter()
            .map(|item| TreemapEntry {
                id: item.id.clone(),
                value: item.tokens,
            })
            .collect();
        for placed in squarify(&items, group.rect) {
            let item = part
                .items
                .iter()
                .find(|candidate| candidate.id == placed.id);
            let label = item.map_or_else(|| placed.id.clone(), |item| item.label.clone());
            tiles.push(Tile {
                id: placed.id.clone(),
                layout_id: layout_id_of(&placed.id),
                kind: ContextSlot::Part(part.id),
                group: part.label,
                label,
                tokens: placed.value,
                rect: placed.rect,
            });
        }
    }
    tiles
}

fn rect_style_of(rect: TreemapRect) -> String {
    let left = (rect.x / FIELD_WIDTH) * 100.0;
    let top = (rect.y / FIELD_HEIGHT) * 100.0;
    let width = (rect.width / FIELD_WIDTH) * 100.0;
    let height = (rect.height / FIELD_HEIGHT) * 100.0;
    let left = percent_length(left);
    let top = percent_length(top);
    let width = percent_length(width);
    let height = percent_length(height);
    format!("left:{left};top:{top};width:{width};height:{height}")
}

fn part_fill_of(id: ContextPartId) -> String {
    let fill = id.fill();
    let background = format!("background-color:color-mix(in oklab, {fill} 24%, var(--card))");
    let edge = format!(
        "box-shadow:inset 0 0 0 var(--hairline) color-mix(in oklab, {fill} 40%, transparent)"
    );
    format!("{background};{edge}")
}

fn tile_fill_of(kind: ContextSlot) -> Option<String> {
    match kind {
        ContextSlot::Reserve => Some(reserve_style()),
        ContextSlot::Free => None,
        ContextSlot::Part(id) => Some(part_fill_of(id)),
    }
}

fn room_of(rect: TreemapRect) -> TileRoom {
    let is_wide_enough = rect.width >= 20.0;
    let is_tall_enough = rect.height >= 13.0;
    if is_wide_enough && is_tall_enough {
        return TileRoom::Full;
    }
    let fits_name = rect.width >= 17.0;
    let fits_line = rect.height >= 8.0;
    if fits_name && fits_line {
        return TileRoom::Name;
    }
    TileRoom::None
}

fn selection_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "opacity-100";
    }
    "opacity-0"
}

fn box_shape_of(kind: ContextSlot) -> &'static str {
    if kind == ContextSlot::Free {
        return "hairline-border border-dashed border-foreground/25";
    }
    ""
}

fn label_tone_of(kind: ContextSlot) -> &'static str {
    if kind == ContextSlot::Free {
        return "text-muted-foreground";
    }
    "text-foreground"
}

fn is_turn(kind: ContextSlot) -> bool {
    kind == ContextSlot::Part(ContextPartId::Conversation)
}

/// Where a tile is drawn from its top left corner: a shift, then a scale.
#[derive(Clone, Debug, PartialEq)]
struct Placement {
    shift: String,
    scale: String,
}

impl Placement {
    /// The plate's transform: the shift and the scale.
    fn plate(&self) -> String {
        format!("{} {}", self.shift, self.scale)
    }
}

/// What draws a tile of rectangle `own` where the rectangle `other` is.
/// Both rectangles come from the layout, so nothing is measured in the
/// page.
fn placement_of(own: TreemapRect, other: TreemapRect) -> Placement {
    let left_gap = other.x - own.x;
    let top_gap = other.y - own.y;
    let shift_x = (left_gap / own.width) * 100.0;
    let shift_y = (top_gap / own.height) * 100.0;
    let scale_x = other.width / own.width;
    let scale_y = other.height / own.height;
    let shift_x = number_text(shift_x);
    let shift_y = number_text(shift_y);
    let scale_x = number_text(scale_x);
    let scale_y = number_text(scale_y);
    Placement {
        shift: format!("translate({shift_x}%, {shift_y}%)"),
        scale: format!("scale({scale_x}, {scale_y})"),
    }
}

/// Where the script takes the mark of the tile it plays.
const MARK_SLOT: &str = "__MARK__";

/// Plays a tile's plate and label from one transform to another with the
/// Web Animations API, along the travel curve. A play that lands keeps its
/// last frame. The script runs in the page, since Dioxus desktop and mobile
/// run Rust outside the webview.
const PLAY_TILE: &str = r#"
const tile = document.querySelector(`[data-ndekoui-tile="__MARK__"]`);
const plate = tile?.children[0];
const label = tile?.children[1];
if (!plate?.animate || !label?.animate) {
  return;
}
const options = { duration: 320, easing: "cubic-bezier(0.77, 0, 0.175, 1)", fill: "__FILL__" };
plate.animate([{ transform: "__PLATE_FROM__" }, { transform: "__PLATE_TO__" }], options);
label.animate([{ transform: "__LABEL_FROM__" }, { transform: "__LABEL_TO__" }], options);
"#;

/// The number of the next tile drawn.
static NEXT_TILE: AtomicU64 = AtomicU64::new(0);

fn next_tile_number() -> u64 {
    NEXT_TILE.fetch_add(1, Ordering::Relaxed)
}

/// The tile's mark, once it has mounted, so a server render has none.
fn tile_mark_of(is_mounted: bool, number: u64) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(number.to_string())
}

/// The script that plays the plate from `plate[0]` to `plate[1]` and the
/// label from `label[0]` to `label[1]` on the tile `number`.
fn tile_script_of(number: u64, plate: [&str; 2], label: [&str; 2], fill: &str) -> String {
    let mark = number.to_string();
    let script = PLAY_TILE.replace(MARK_SLOT, &mark);
    let script = script.replace("__FILL__", fill);
    let script = script.replace("__PLATE_FROM__", plate[0]);
    let script = script.replace("__PLATE_TO__", plate[1]);
    let script = script.replace("__LABEL_FROM__", label[0]);
    script.replace("__LABEL_TO__", label[1])
}

/// The plate plays the way back to rest from `start`, with its shift and
/// scale; the label only travels, so its text never stretches.
fn travel_script_of(number: u64, start: &Placement) -> String {
    let plate = start.plate();
    tile_script_of(number, [&plate, "none"], [&start.shift, "none"], "auto")
}

/// The plate and the label play from rest to `end`, and stay there.
fn landing_script_of(number: u64, end: &Placement) -> String {
    let plate = end.plate();
    tile_script_of(number, ["none", &plate], ["none", &end.shift], "forwards")
}

fn has_layout_id(tiles: &[Tile], layout_id: &str) -> bool {
    tiles.iter().any(|tile| tile.layout_id == layout_id)
}

/// A tile on the map: a button sized by its tokens. It sits at its new
/// rectangle at once, then its plate plays the way there from the old one;
/// a turn folded away flies into the summary while it fades.
#[component]
fn TileItem(
    tile: Tile,
    presence: PresenceRow,
    is_present: bool,
    selected_id: Option<String>,
    fold_target: Option<TreemapRect>,
    on_select: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = use_row_presence(presence, TILE_PRESENCE);
    let number = use_hook(next_tile_number);
    let mut is_mounted = use_signal(|| false);
    let mut previous_rect = use_hook(|| CopyValue::new(None::<TreemapRect>));
    let rect = tile.rect;
    let is_folded = !is_present && is_turn(tile.kind);
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive!(|rect| {
        let from = previous_rect.cloned();
        previous_rect.set(Some(rect));
        let Some(from) = from else {
            return;
        };
        let is_same = from == rect;
        if is_same || *should_reduce_motion.peek() {
            return;
        }
        let start = placement_of(rect, from);
        let script = travel_script_of(number, &start);
        let _ = document::eval(&script);
    }));
    use_effect(use_reactive!(|is_folded, fold_target, rect| {
        if !is_folded || *should_reduce_motion.peek() {
            return;
        }
        let Some(target) = fold_target else {
            return;
        };
        let end = placement_of(rect, target);
        let script = landing_script_of(number, &end);
        let _ = document::eval(&script);
    }));
    let lead = rect_style_of(rect);
    let look = presence.style();
    let style = format!("{lead};{look}");
    let is_selected = selected_id.as_deref() == Some(tile.id.as_str());
    let tokens = format_tokens(tile.tokens);
    let aria_label = format!("{}, {}, {tokens} tokens", tile.label, tile.group);
    let room = room_of(rect);
    let shows_name = room != TileRoom::None;
    let shows_tokens = room == TileRoom::Full;
    let box_class = cn(&[TILE_BOX, box_shape_of(tile.kind)]);
    let box_style = tile_fill_of(tile.kind);
    let ring_class = cn(&[TILE_RING, selection_of(is_selected)]);
    let label_class = cn(&[TILE_LABEL, label_tone_of(tile.kind)]);
    let mark = tile_mark_of(is_mounted(), number);
    let id = tile.id.clone();
    rsx! {
        li {
            class: "absolute p-px",
            style,
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                "aria-pressed": "{is_selected}",
                "aria-label": aria_label,
                "data-ndekoui-tile": mark,
                onmounted: move |_| is_mounted.set(true),
                onclick: move |_| on_select.call(id.clone()),
                class: TILE_BUTTON,
                span {
                    "aria-hidden": "true",
                    class: box_class,
                    style: box_style,
                    span { class: ring_class }
                }
                span { class: label_class,
                    if shows_name {
                        span { class: "w-full truncate text-[11px] leading-4 font-medium",
                            "{tile.label}"
                        }
                    }
                    if shows_tokens {
                        span { class: "text-muted-foreground text-[11px] leading-4 tabular-nums",
                            "{tokens}"
                        }
                    }
                }
            }
        }
    }
}

/// What the selected tile holds, or how to pick one.
#[component]
fn TileDetails(tile: Option<Tile>, budget: ContextBudget) -> Element {
    let Some(tile) = tile else {
        return rsx! {
            p { class: "text-muted-foreground text-xs leading-5",
                "Select a tile to see what it holds"
            }
        };
    };
    let share = percent_of(tile.tokens, &budget);
    let share_text = format!("{share:.1}%");
    let tokens = format_tokens(tile.tokens);
    rsx! {
        dl { class: "grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-xs",
            dt { class: "text-muted-foreground", "Holds" }
            dd { class: "truncate font-medium", "{tile.label}" }
            dt { class: "text-muted-foreground", "Part" }
            dd { "{tile.group}" }
            dt { class: "text-muted-foreground", "Tokens" }
            dd { class: "tabular-nums", "{tokens}, {share_text} of the window" }
        }
    }
}

fn shown_view_of(view: MapView, has_compaction: bool) -> MapView {
    if has_compaction {
        return view;
    }
    MapView::After
}

fn viewed_budget_of(
    view: MapView,
    budget: ContextBudget,
    budget_before: ContextBudget,
) -> ContextBudget {
    if view == MapView::Before {
        return budget_before;
    }
    budget
}

fn summary_rect_of(tiles: &[Tile]) -> Option<TreemapRect> {
    let summary = tiles
        .iter()
        .find(|tile| tile.kind == ContextSlot::Part(ContextPartId::Summary));
    summary.map(|tile| tile.rect)
}

fn selected_tile_of(tiles: &[Tile], selected_id: Option<&str>) -> Option<Tile> {
    let selected_id = selected_id?;
    let found = tiles.iter().find(|tile| tile.id == selected_id);
    found.cloned()
}

/// Selecting the selected tile again clears the selection.
fn toggled_selection(current: Option<String>, tile_id: String) -> Option<String> {
    if current.as_deref() == Some(tile_id.as_str()) {
        return None;
    }
    Some(tile_id)
}

fn layout_key_of(tile: &Tile) -> String {
    tile.layout_id.clone()
}

/// The context as a map of tiles sized by tokens: select one to see what it
/// holds. Once a compaction landed, Before and After compare the two maps,
/// and the folded turns fly into the summary.
#[component]
fn ContextTreemap(
    budget: ContextBudget,
    budget_before: ContextBudget,
    compaction: Option<Compaction>,
    can_compact: bool,
    compact_status: CompactStatus,
    on_compact: EventHandler<()>,
    is_compact_pressed: bool,
) -> Element {
    let mut chosen_view = use_signal(|| MapView::After);
    let mut selected_id = use_signal(|| None::<String>);
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = rise_presence_of(should_reduce_motion());
    let has_compaction = compaction.is_some();
    let shown_view = shown_view_of(chosen_view(), has_compaction);
    let shown_budget = viewed_budget_of(shown_view, budget.clone(), budget_before);
    let tiles = tiles_of(&shown_budget);
    let fold_target = summary_rect_of(&tiles);
    let selected = selected_id();
    let selected_tile = selected_tile_of(&tiles, selected.as_deref());
    let views = use_presence(has_compaction, rise);
    let list = use_presence_list(&tiles, layout_key_of, PresenceMode::Sync);
    let labelled_by = title_id.clone();
    let header_budget = shown_budget.clone();
    rsx! {
        section {
            "aria-labelledby": labelled_by,
            class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            ContextHeader { budget: header_budget, title_id }
            if views.is_mounted() {
                div {
                    class: "flex",
                    style: views.style(),
                    "data-ndekoui-presence": views.mark(),
                    onmounted: move |event| views.on_mounted(event),
                    Segments {
                        value: shown_view.name(),
                        segments: segments(),
                        on_value_change: move |name: String| chosen_view.set(view_named(&name)),
                        label: "Compare the context before and after the compaction",
                    }
                }
            }
            ul {
                "aria-label": "Tiles of the context, sized by tokens",
                class: "relative aspect-[4/3] w-full",
                for row in list.rows() {
                    TileItem {
                        key: "{row.key}",
                        is_present: has_layout_id(&tiles, &row.key),
                        selected_id: selected.clone(),
                        fold_target,
                        tile: row.item,
                        presence: row.presence,
                        on_select: move |tile_id: String| {
                            let current = selected_id();
                            selected_id.set(toggled_selection(current, tile_id));
                        },
                    }
                }
            }
            AnimatedSize {
                TileDetails { tile: selected_tile, budget: shown_budget }
            }
            CompactOffer {
                budget,
                can_compact,
                compact_status,
                compaction,
                on_compact,
                is_pressed: is_compact_pressed,
            }
        }
    }
}

/// How full a model context is, as a map of tiles sized by tokens: near the
/// limit, Compact folds the old turns into a summary, and Before and After
/// compare the two maps.
#[component]
pub fn Run08() -> Element {
    let demo = use_context_session(filling_session());
    let session = demo.session;
    let state = demo.state();
    let budget = demo.budget();
    let level = level_of(&budget);
    let announcement = context_announcement_of(level, level.word(), state.compaction);
    let spoken = spoken_unless(session.is_autoplaying(), &announcement).to_string();
    let is_compact_pressed = session.pressed() == Some("compact");
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[44.5rem] w-full max-w-[30rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                ContextTreemap {
                    budget,
                    budget_before: demo.budget_before(),
                    compaction: state.compaction,
                    can_compact: demo.can_compact(),
                    compact_status: state.compact_status,
                    on_compact: move |_: ()| demo.compact(),
                    is_compact_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: demo.can_replay(),
                    on_replay: move |_: ()| demo.replay(),
                    label: "Replay the conversation",
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

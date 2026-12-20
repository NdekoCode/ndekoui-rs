use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::progress::{number_text, percent_length};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::format_tokens;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::{EASE_IN_OUT_STRONG, FADE, rise_presence_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::compact_offer::{CompactOffer, context_announcement_of};
use super::parts::context::{
    Compaction, ContextBudget, ContextPartId, ContextSlot, free_tokens_of, level_of, percent_of,
    reserve_style,
};
use super::parts::context_header::ContextHeader;
use super::parts::treemap::{TreemapEntry, TreemapRect, squarify};
use super::parts::use_context_demo::{CompactStatus, filling_session, use_context_session};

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

const TRAVEL_MS: f64 = 320.0;

const TRAVEL_EASING: &str = "cubic-bezier(0.77, 0, 0.175, 1)";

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

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn transform_frame_of(transform: &str) -> Object {
    let frame = Object::new();
    let value = JsValue::from_str(transform);
    let _ = Reflect::set(&frame, &"transform".into(), &value);
    frame
}

/// Plays `from` to `to` on `element` along the travel curve, as
/// `element.animate([{ transform: from }, { transform: to }], options)`. A
/// play that lands keeps its last frame.
fn play_transform(element: &JsValue, from: &str, to: &str, lands: bool) {
    let Some(animate) = method_of(element, "animate") else {
        return;
    };
    let first = transform_frame_of(from);
    let last = transform_frame_of(to);
    let keyframes = Array::of2(&first, &last);
    let options = Object::new();
    let duration = JsValue::from_f64(TRAVEL_MS);
    let _ = Reflect::set(&options, &"duration".into(), &duration);
    let easing = JsValue::from_str(TRAVEL_EASING);
    let _ = Reflect::set(&options, &"easing".into(), &easing);
    if lands {
        let fill = JsValue::from_str("forwards");
        let _ = Reflect::set(&options, &"fill".into(), &fill);
    }
    let _ = animate.call2(element, &keyframes, &options);
}

fn play_on(node: NodeRef<Span>, from: &str, to: &str, lands: bool) {
    let Some(element) = node.get_untracked() else {
        return;
    };
    play_transform(&element, from, to, lands);
}

/// The plate plays the way back to rest from `start`, with its shift and
/// scale; the label only travels, so its text never stretches.
fn play_travel(plate: NodeRef<Span>, label: NodeRef<Span>, start: &Placement) {
    play_on(plate, &start.plate(), "none", false);
    play_on(label, &start.shift, "none", false);
}

/// The plate and the label play from rest to `end`, and stay there.
fn play_landing(plate: NodeRef<Span>, label: NodeRef<Span>, end: &Placement) {
    play_on(plate, "none", &end.plate(), true);
    play_on(label, "none", &end.shift, true);
}

/// The tile of the key `layout_id` among `tiles`, or the one it last had
/// while it leaves.
fn kept_tile(tiles: &[Tile], layout_id: &str, previous: Option<&Tile>, first: &Tile) -> Tile {
    let current = tiles.iter().find(|tile| tile.layout_id == layout_id);
    if let Some(current) = current {
        return current.clone();
    }
    let Some(previous) = previous else {
        return first.clone();
    };
    previous.clone()
}

fn has_layout_id(tiles: &[Tile], layout_id: &str) -> bool {
    tiles.iter().any(|tile| tile.layout_id == layout_id)
}

/// A tile on the map: a button sized by its tokens. It sits at its new
/// rectangle at once, then its plate plays the way there from the old one;
/// a turn folded away flies into the summary while it fades.
#[component]
fn TileItem(
    first: Tile,
    presence: PresenceRow,
    tiles: Signal<Vec<Tile>>,
    selected_id: Signal<Option<String>>,
    fold_target: Signal<Option<TreemapRect>>,
    on_select: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let layout_id = first.layout_id.clone();
    let kept_id = layout_id.clone();
    let tile = Memo::new(move |previous: Option<&Tile>| {
        tiles.with(|tiles| kept_tile(tiles, &kept_id, previous, &first))
    });
    let is_present = Signal::derive(move || tiles.with(|tiles| has_layout_id(tiles, &layout_id)));
    let presence = use_row_presence(presence, TILE_PRESENCE);
    let plate = NodeRef::<Span>::new();
    let label = NodeRef::<Span>::new();
    let previous_rect = StoredValue::new(None::<TreemapRect>);
    // Effects run after the page has the new layout, and never on the
    // server.
    Effect::new(move |_| {
        let to = tile.with(|tile| tile.rect);
        let from = previous_rect.get_value();
        previous_rect.set_value(Some(to));
        let Some(from) = from else {
            return;
        };
        let is_same = from == to;
        if is_same || should_reduce_motion.get_untracked() {
            return;
        }
        let start = placement_of(to, from);
        play_travel(plate, label, &start);
    });
    Effect::new(move |_| {
        let is_leaving = !is_present.get();
        let current = tile.get();
        let target = fold_target.get();
        let is_folded = is_leaving && is_turn(current.kind);
        if !is_folded || should_reduce_motion.get_untracked() {
            return;
        }
        let Some(target) = target else {
            return;
        };
        let end = placement_of(current.rect, target);
        play_landing(plate, label, &end);
    });
    let style = move || {
        let lead = rect_style_of(tile.with(|tile| tile.rect));
        let look = presence.style();
        format!("{lead};{look}")
    };
    let is_selected = move || {
        let id = tile.with(|tile| tile.id.clone());
        selected_id.with(|selected| selected.as_deref() == Some(id.as_str()))
    };
    let pressed = move || is_selected().to_string();
    let aria_label = move || {
        tile.with(|tile| {
            let tokens = format_tokens(tile.tokens);
            format!("{}, {}, {tokens} tokens", tile.label, tile.group)
        })
    };
    let select = move |_| {
        let id = tile.with(|tile| tile.id.clone());
        on_select.run(id);
    };
    let kind = Memo::new(move |_| tile.with(|tile| tile.kind));
    let box_class = move || cn(&[TILE_BOX, box_shape_of(kind.get())]);
    let box_style = move || tile_fill_of(kind.get());
    let ring_class = move || cn(&[TILE_RING, selection_of(is_selected())]);
    let label_class = move || cn(&[TILE_LABEL, label_tone_of(kind.get())]);
    let room = Memo::new(move |_| room_of(tile.with(|tile| tile.rect)));
    let name = move || {
        let shows_name = room.get() != TileRoom::None;
        let text = tile.with(|tile| tile.label.clone());
        shows_name.then(|| view! { <span class="w-full truncate text-[11px] leading-4 font-medium">{text}</span> })
    };
    let tokens = move || {
        let shows_tokens = room.get() == TileRoom::Full;
        let text = format_tokens(tile.with(|tile| tile.tokens));
        shows_tokens.then(|| view! { <span class="text-muted-foreground text-[11px] leading-4 tabular-nums">{text}</span> })
    };
    view! {
        <li class="absolute p-px" style=style node_ref=presence.node()>
            <button
                type="button"
                aria-pressed=pressed
                aria-label=aria_label
                on:click=select
                class=TILE_BUTTON
            >
                <span node_ref=plate aria-hidden="true" class=box_class style=box_style>
                    <span class=ring_class></span>
                </span>
                <span node_ref=label class=label_class>
                    {name}
                    {tokens}
                </span>
            </button>
        </li>
    }
    .into_any()
}

fn tile_details_of(tile: Option<Tile>, budget: &ContextBudget) -> AnyView {
    let Some(tile) = tile else {
        return view! { <p class="text-muted-foreground text-xs leading-5">"Select a tile to see what it holds"</p> }
            .into_any();
    };
    let share = percent_of(tile.tokens, budget);
    let share_text = format!("{share:.1}%");
    let tokens = format_tokens(tile.tokens);
    view! {
        <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-xs">
            <dt class="text-muted-foreground">"Holds"</dt>
            <dd class="truncate font-medium">{tile.label}</dd>
            <dt class="text-muted-foreground">"Part"</dt>
            <dd>{tile.group}</dd>
            <dt class="text-muted-foreground">"Tokens"</dt>
            <dd class="tabular-nums">{tokens} ", " {share_text} " of the window"</dd>
        </dl>
    }
    .into_any()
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
    budget: Signal<ContextBudget>,
    budget_before: Signal<ContextBudget>,
    compaction: Signal<Option<Compaction>>,
    can_compact: Signal<bool>,
    compact_status: Signal<CompactStatus>,
    on_compact: Callback<()>,
    is_compact_pressed: Signal<bool>,
) -> impl IntoView {
    let chosen_view = RwSignal::new(MapView::After);
    let selected_id = RwSignal::new(None::<String>);
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let has_compaction = Signal::derive(move || compaction.with(Option::is_some));
    let shown_view = Signal::derive(move || shown_view_of(chosen_view.get(), has_compaction.get()));
    let shown_budget =
        Memo::new(move |_| viewed_budget_of(shown_view.get(), budget.get(), budget_before.get()));
    let tiles = Memo::new(move |_| shown_budget.with(tiles_of));
    let fold_target = Signal::derive(move || tiles.with(|tiles| summary_rect_of(tiles)));
    let selected_tile = Memo::new(move |_| {
        let selected = selected_id.get();
        tiles.with(|tiles| selected_tile_of(tiles, selected.as_deref()))
    });
    let select = Callback::new(move |tile_id: String| {
        let current = selected_id.get_untracked();
        selected_id.set(toggled_selection(current, tile_id));
    });
    let view_name = Signal::derive(move || shown_view.get().name().to_string());
    let change_view = Callback::new(move |name: String| chosen_view.set(view_named(&name)));
    let views = use_presence(has_compaction, rise);
    let list = use_presence_list(tiles, layout_key_of, PresenceMode::Sync);
    let tiles = Signal::from(tiles);
    let selected_id = Signal::from(selected_id);
    let details = move || shown_budget.with(|budget| tile_details_of(selected_tile.get(), budget));
    let labelled_by = title_id.clone();
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <ContextHeader budget=Signal::from(shown_budget) title_id=title_id />
            <Show when=move || views.is_mounted()>
                <div class="flex" style=move || views.style() node_ref=views.node()>
                    <Segments
                        value=view_name
                        segments=segments()
                        on_value_change=change_view
                        label="Compare the context before and after the compaction"
                    />
                </div>
            </Show>
            <ul aria-label="Tiles of the context, sized by tokens" class="relative aspect-[4/3] w-full">
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    <TileItem
                        first=row.item
                        presence=row.presence
                        tiles=tiles
                        selected_id=selected_id
                        fold_target=fold_target
                        on_select=select
                    />
                </For>
            </ul>
            <AnimatedSize>{details}</AnimatedSize>
            <CompactOffer
                budget=budget
                can_compact=can_compact
                compact_status=compact_status
                compaction=compaction
                on_compact=on_compact
                is_pressed=is_compact_pressed
            />
        </section>
    }
    .into_any()
}

/// How full a model context is, as a map of tiles sized by tokens: near the
/// limit, Compact folds the old turns into a summary, and Before and After
/// compare the two maps.
#[component]
pub fn Run08() -> impl IntoView {
    let demo = use_context_session(filling_session());
    let session = demo.session;
    let budget = Signal::from(demo.budget);
    let budget_before = Signal::from(demo.budget_before);
    let is_autoplaying = session.is_autoplaying;
    let pressed = session.pressed;
    let can_replay = Signal::derive(move || demo.can_replay());
    let compaction = Signal::derive(move || demo.compaction());
    let compact_status = Signal::derive(move || demo.compact_status());
    let can_compact = Signal::from(demo.can_compact);
    let is_compact_pressed = Signal::derive(move || pressed.get() == Some("compact"));
    let spoken = Signal::derive(move || {
        let level = budget.with(level_of);
        let announcement = context_announcement_of(level, level.word(), compaction.get());
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let compact = Callback::new(move |()| demo.compact());
    let replay = Callback::new(move |()| demo.replay());
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[44.5rem] w-full max-w-[30rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <ContextTreemap
                    budget=budget
                    budget_before=budget_before
                    compaction=compaction
                    can_compact=can_compact
                    compact_status=compact_status
                    on_compact=compact
                    is_compact_pressed=is_compact_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay label="Replay the conversation" />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

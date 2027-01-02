use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone, Debug, PartialEq)]
struct Tile {
    id: String,
    layout_id: String,
    kind: ContextSlot,
    group: &'static str,
    label: String,
    tokens: f64,
    rect: TreemapRect,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TileRoom {
    None,
    Name,
    Full,
}

const FIELD_WIDTH: f64 = 100.0;

const FIELD_HEIGHT: f64 = 75.0;

const FIELD: TreemapRect = TreemapRect {
    x: 0.0,
    y: 0.0,
    width: FIELD_WIDTH,
    height: FIELD_HEIGHT,
};

const SUMMARY_LAYOUT_ID: &str = "turn-1";

const FREE_LABEL: &str = "Free";

const RESERVE_LABEL: &str = "Held for the answer";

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

fn tile_button_look() -> Look {
    Look::new()
        .relative()
        .block()
        .size_full()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

fn tile_box_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .origin(0.0, 0.0)
        .rounded(theme().radius_md)
}

fn tile_ring_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().foreground.opacity(0.6))
        .absolute()
        .inset_0()
        .rounded(theme().radius_md)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .ring_inset()
}

fn tile_label_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_full()
        .flex_col()
        .items_start()
        .justify_start()
        .overflow_hidden()
        .p_1p5()
}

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

fn rect_style_of(rect: TreemapRect) -> Look {
    let left = rect.x / FIELD_WIDTH;
    let top = rect.y / FIELD_HEIGHT;
    let width = rect.width / FIELD_WIDTH;
    let height = rect.height / FIELD_HEIGHT;
    Look::new()
        .left(relative(left as f32))
        .top(relative(top as f32))
        .w(relative(width as f32))
        .h(relative(height as f32))
}

fn travel_look() -> Look {
    Look::new()
        .transition(Moves::SIZE, 320, Curve::InOutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn is_turn(kind: ContextSlot) -> bool {
    kind == ContextSlot::Part(ContextPartId::Conversation)
}

/// A turn that leaves goes and joins the summary it was folded into.
fn place_of(
    tile: &Tile,
    is_present: bool,
    fold_target: Option<TreemapRect>,
    should_reduce_motion: bool,
) -> TreemapRect {
    let is_folded = !is_present && is_turn(tile.kind);
    if !is_folded || should_reduce_motion {
        return tile.rect;
    }
    fold_target.unwrap_or(tile.rect)
}

fn part_fill_of(id: ContextPartId) -> Look {
    let fill = css_color(id.fill());
    let background = theme().card.blend(fill.opacity(0.24));
    Look::new()
        .bg(background)
        .inset_ring(theme().hairline, fill.opacity(0.4))
}

fn tile_fill_of(kind: ContextSlot) -> Option<Look> {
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

fn selection_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn box_shape_of(kind: ContextSlot) -> Look {
    if kind == ContextSlot::Free {
        return Look::new()
            .hairline_border()
            .border_dashed()
            .border_color(theme().foreground.opacity(0.25));
    }
    Look::new()
}

fn label_tone_of(kind: ContextSlot) -> Look {
    if kind == ContextSlot::Free {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new().text_color(theme().foreground)
}

fn has_layout_id(tiles: &[Tile], layout_id: &str) -> bool {
    tiles.iter().any(|tile| tile.layout_id == layout_id)
}

struct TileItem {
    key: Key,
    tile: Tile,
    presence: PresenceRow,
    is_present: bool,
    selected_id: Option<String>,
    fold_target: Option<TreemapRect>,
    on_select: EventHandler<String>,
}

component!(TileItem);

impl TileItem {
    #[track_caller]
    pub fn new(tile: Tile, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            tile,
            presence,
            is_present: false,
            selected_id: None,
            fold_target: None,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn is_present(mut self, is_present: bool) -> Self {
        self.is_present = is_present;
        self
    }

    pub fn selected_id(mut self, selected_id: impl Into<String>) -> Self {
        self.selected_id = Some(selected_id.into());
        self
    }

    pub fn fold_target(mut self, fold_target: TreemapRect) -> Self {
        self.fold_target = Some(fold_target);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(String) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for TileItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tile,
            presence,
            is_present,
            selected_id,
            fold_target,
            on_select,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, TILE_PRESENCE);
        let rect = tile.rect;
        let is_still = prefers_reduced_motion(cx);
        let place = place_of(&tile, is_present, fold_target, is_still);
        let style = cn([rect_style_of(place), travel_look(), presence.look()]);
        let is_selected = selected_id.as_deref() == Some(tile.id.as_str());
        let tokens = format_tokens(tile.tokens);
        let aria_label = format!("{}, {}, {tokens} tokens", tile.label, tile.group);
        let room = room_of(rect);
        let shows_name = room != TileRoom::None;
        let shows_tokens = room == TileRoom::Full;
        let box_look = cn([tile_box_look(), box_shape_of(tile.kind)]);
        let box_style = tile_fill_of(tile.kind);
        let ring_look = cn([tile_ring_look(), selection_of(is_selected)]);
        let label_look = cn([tile_label_look(), label_tone_of(tile.kind)]);
        let id = tile.id.clone();
        div()
            .look(cn([Look::new().absolute().p_px(), style]))
            .child(
                html::button()
                    .look(tile_button_look())
                    .aria_pressed(is_selected)
                    .aria_label(aria_label)
                    .on_click(move |_| on_select.call(id.clone()))
                    .child(
                        div()
                            .look(cn([box_look, box_style.unwrap_or_default()]))
                            .data("aria-hidden", true)
                            .child(div().look(ring_look)),
                    )
                    .child(
                        div()
                            .look(label_look)
                            .when(shows_name, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .w_full()
                                                .truncate()
                                                .text_size(px(11.0))
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(tile.label.clone()),
                                )
                            })
                            .when(shows_tokens, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(11.0))
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(tokens),
                                )
                            }),
                    ),
            )
            .carried(presence)
    }
}

struct TileDetails {
    key: Key,
    tile: Option<Tile>,
    budget: ContextBudget,
}

component!(TileDetails);

impl TileDetails {
    #[track_caller]
    pub fn new(budget: ContextBudget) -> Self {
        Self {
            key: Key::here(),
            tile: None,
            budget,
        }
    }

    pub fn tile(mut self, tile: Tile) -> Self {
        self.tile = Some(tile);
        self
    }
}

impl RenderOnce for TileDetails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tile, budget, .. } = self;

        let Some(tile) = tile else {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.25)),
                )
                .child("Select a tile to see what it holds")
                .into_any_element();
        };
        let share = percent_of(tile.tokens, &budget);
        let share_text = format!("{share:.1}%");
        let tokens = format_tokens(tile.tokens);
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                    .gap_x_4()
                    .gap_y_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Holds"),
            )
            .child(
                div()
                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                    .child(tile.label.clone()),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Part"),
            )
            .child(div().child(tile.group))
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Tokens"),
            )
            .child(
                div()
                    .look(Look::new().tabular())
                    .child(format!("{tokens}, {share_text} of the window")),
            )
            .into_any_element()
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

fn toggled_selection(current: Option<String>, tile_id: String) -> Option<String> {
    if current.as_deref() == Some(tile_id.as_str()) {
        return None;
    }
    Some(tile_id)
}

fn layout_key_of(tile: &Tile) -> String {
    tile.layout_id.clone()
}

struct ContextTreemap {
    key: Key,
    budget: ContextBudget,
    budget_before: ContextBudget,
    compaction: Option<Compaction>,
    can_compact: bool,
    compact_status: CompactStatus,
    on_compact: EventHandler<()>,
    is_compact_pressed: bool,
}

component!(ContextTreemap);

impl ContextTreemap {
    #[track_caller]
    pub fn new(
        budget: ContextBudget,
        budget_before: ContextBudget,
        compact_status: CompactStatus,
    ) -> Self {
        Self {
            key: Key::here(),
            budget,
            budget_before,
            compaction: None,
            can_compact: false,
            compact_status,
            on_compact: Callback::new(|_| {}),
            is_compact_pressed: false,
        }
    }

    pub fn compaction(mut self, compaction: Compaction) -> Self {
        self.compaction = Some(compaction);
        self
    }

    pub fn can_compact(mut self, can_compact: bool) -> Self {
        self.can_compact = can_compact;
        self
    }

    pub fn on_compact(mut self, on_compact: impl Fn(()) + 'static) -> Self {
        self.on_compact = Callback::new(on_compact);
        self
    }

    pub fn is_compact_pressed(mut self, is_compact_pressed: bool) -> Self {
        self.is_compact_pressed = is_compact_pressed;
        self
    }
}

impl RenderOnce for ContextTreemap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            budget,
            budget_before,
            compaction,
            can_compact,
            compact_status,
            on_compact,
            is_compact_pressed,
            ..
        } = self;

        let chosen_view = use_signal(window, cx, || MapView::After);
        let selected_id = use_signal(window, cx, || None::<String>);
        let title_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let rise = rise_presence_of(should_reduce_motion());
        let has_compaction = compaction.is_some();
        let shown_view = shown_view_of(chosen_view(), has_compaction);
        let shown_budget = viewed_budget_of(shown_view, budget.clone(), budget_before);
        let tiles = tiles_of(&shown_budget);
        let fold_target = summary_rect_of(&tiles);
        let selected = selected_id();
        let selected_tile = selected_tile_of(&tiles, selected.as_deref());
        let views = use_presence(window, cx, has_compaction, rise);
        let list = use_presence_list(window, cx, &tiles, layout_key_of, PresenceMode::Sync);
        let header_budget = shown_budget.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(ContextHeader::new(header_budget).title_id(title_id))
            .when(views.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().flex(), views.look()]))
                        .child(
                            Segments::new()
                                .value(shown_view.name())
                                .segments(segments())
                                .on_value_change(move |name: String| {
                                    chosen_view.set(view_named(&name))
                                })
                                .label("Compare the context before and after the compaction"),
                        )
                        .carried(views),
                )
            })
            .child(
                div()
                    .look(Look::new().relative().aspect_ratio(4.0 / 3.0).w_full())
                    .role(Role::List)
                    .aria_label("Tiles of the context, sized by tokens")
                    .children(list.rows().into_iter().map(|row| {
                        TileItem::new(row.item, row.presence)
                            .key(row.key.clone())
                            .is_present(has_layout_id(&tiles, &row.key))
                            .when_some(selected.clone(), |parent, selected_id| {
                                parent.selected_id(selected_id)
                            })
                            .when_some(fold_target, |parent, fold_target| {
                                parent.fold_target(fold_target)
                            })
                            .on_select(move |tile_id: String| {
                                let current = selected_id();
                                selected_id.set(toggled_selection(current, tile_id));
                            })
                    })),
            )
            .child(
                AnimatedSize::new().child(
                    TileDetails::new(shown_budget)
                        .when_some(selected_tile, |parent, tile| parent.tile(tile)),
                ),
            )
            .child(
                CompactOffer::new(budget, compact_status)
                    .can_compact(can_compact)
                    .when_some(compaction, |parent, compaction| {
                        parent.compaction(compaction)
                    })
                    .on_compact(move |event| on_compact.call(event))
                    .is_pressed(is_compact_pressed),
            )
    }
}

pub struct Run08 {
    key: Key,
}

component!(Run08);
ndekoui_gpui::default_new!(Run08);

#[allow(dead_code)]
impl Run08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let demo = use_context_session(window, cx, filling_session());
        let session = demo.session;
        let state = demo.state();
        let budget = demo.budget();
        let level = level_of(&budget);
        let announcement = context_announcement_of(level, level.word(), state.compaction);
        let spoken = spoken_unless(session.is_autoplaying(), &announcement).to_string();
        let is_compact_pressed = session.pressed() == Some("compact");
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(44.5))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    ContextTreemap::new(budget, demo.budget_before(), state.compact_status)
                        .when_some(state.compaction, |parent, compaction| {
                            parent.compaction(compaction)
                        })
                        .can_compact(demo.can_compact())
                        .on_compact({
                            let demo = demo.clone();
                            move |_: ()| demo.compact()
                        })
                        .is_compact_pressed(is_compact_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        ReplayButton::new()
                            .is_shown(demo.can_replay())
                            .on_replay(move |_: ()| demo.replay())
                            .label("Replay the conversation"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

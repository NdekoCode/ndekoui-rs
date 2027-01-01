use std::collections::{HashMap, HashSet};

use gpui::{Pixels, canvas};
use ndekoui_gpui::motion::{InViewOptions, use_in_view_within, use_measured_size};
use ndekoui_gpui::prelude::*;

const DEFAULT_COLUMN_WIDTH: f64 = 220.0;

const DEFAULT_MAX_COLUMNS: usize = 4;

const DEFAULT_GAP: f64 = 16.0;

const REVEAL_MARGIN: &str = "0px 0px -8% 0px";

const REVEAL_MS: u64 = 320;

const COLUMN_STAGGER_MS: usize = 40;

const REVEAL_RISE: f32 = 12.0;

type Columns = Vec<Vec<usize>>;

type Heights = HashMap<String, Pixels>;

#[allow(dead_code, reason = "an app uses only some of the layouts")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MasonryGridLayout {
    #[default]
    Columns,
    Balanced,
}

pub struct MasonryGridItem {
    key: String,
    content: AnyElement,
}

impl MasonryGridItem {
    pub fn new(key: impl Into<String>, content: impl IntoElement) -> Self {
        Self {
            key: key.into(),
            content: content.into_any_element(),
        }
    }
}

fn column_count_of(width: f64, column_width: f64, gap: f64, max_columns: usize) -> usize {
    let room = width + gap;
    let track = column_width + gap;
    let fitting = room / track;
    let whole = fitting.floor();
    let at_least_one = whole.max(1.0);
    max_columns.min(at_least_one as usize)
}

fn index_of_shortest(totals: &[f64]) -> usize {
    let mut shortest = 0;
    for (index, total) in totals.iter().enumerate() {
        if *total < totals[shortest] {
            shortest = index;
        }
    }
    shortest
}

fn balanced_columns_of(heights: &[f64], column_count: usize) -> Columns {
    let mut columns: Columns = vec![Vec::new(); column_count];
    let mut totals = vec![0.0; column_count];
    for (index, height) in heights.iter().enumerate() {
        let shortest = index_of_shortest(&totals);
        columns[shortest].push(index);
        totals[shortest] += height;
    }
    columns
}

/// The cells in reading order down each column, none taller than `limit`.
fn columns_under(heights: &[f64], limit: f64) -> Columns {
    let mut columns: Columns = vec![Vec::new()];
    let mut total = 0.0;
    for (index, height) in heights.iter().enumerate() {
        let is_over = total + height > limit;
        let is_started = total > 0.0;
        if is_over && is_started {
            columns.push(Vec::new());
            total = 0.0;
        }
        total += height;
        let last = columns.len() - 1;
        columns[last].push(index);
    }
    columns
}

/// The shortest columns that hold every cell, as CSS columns balance them.
fn filled_columns_of(heights: &[f64], column_count: usize) -> Columns {
    let mut limits = Vec::new();
    for start in 0..heights.len() {
        let mut total = 0.0;
        for height in &heights[start..] {
            total += height;
            limits.push(total);
        }
    }
    limits.sort_by(f64::total_cmp);
    let place = limits.partition_point(|limit| {
        let columns = columns_under(heights, *limit);
        let tallest = heights.iter().copied().fold(0.0, f64::max);
        let is_too_short = tallest > *limit;
        is_too_short || columns.len() > column_count
    });
    let limit = limits.get(place).copied().unwrap_or_default();
    let mut columns = columns_under(heights, limit);
    columns.resize(column_count, Vec::new());
    columns
}

struct Cell {
    key: Key,
    item: MasonryGridItem,
    column_index: usize,
    gap: f64,
    reveal_on_view: bool,
    seen_keys: CopyValue<HashSet<String>>,
    heights: Signal<Heights>,
}

component!(Cell);

impl Cell {
    /// Tells the grid how tall the cell is, its gap included.
    fn probe(&self) -> impl IntoElement + use<> {
        let heights = self.heights;
        let key = self.item.key.clone();
        let gap = px(self.gap as f32);
        let probe = canvas(
            move |bounds, _, _| {
                let height = bounds.size.height + gap;
                let is_same = heights.peek().get(&key) == Some(&height);
                if !is_same {
                    heights.write().insert(key.clone(), height);
                }
            },
            |_, (), _, _| {},
        );
        probe.absolute().inset_0()
    }
}

fn reveal_look(is_in_view: bool, column_index: usize) -> Look {
    if !is_in_view {
        return Look::new().opacity(0.0).translate_y(px(REVEAL_RISE));
    }
    let delay = column_index * COLUMN_STAGGER_MS;
    Look::new()
        .opacity(1.0)
        .translate_y(px(0.0))
        .transition(Moves::OPACITY | Moves::MOVE, REVEAL_MS, Curve::OutStrong)
        .transition_delay(delay as u64)
}

impl RenderOnce for Cell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(cx);
        let seen_keys = self.seen_keys;
        let is_new = !seen_keys.peek().contains(&self.item.key);
        let is_first_entry = use_hook(window, cx, || is_new);
        let view = use_in_view_within(
            window,
            cx,
            InViewOptions {
                margin: Some(REVEAL_MARGIN),
                amount: 0.0,
                once: true,
            },
        );
        let wants_reveal = self.reveal_on_view && !is_still;
        let should_reveal = wants_reveal && is_first_entry;
        let is_in_view = view.is_in_view();
        if should_reveal && is_in_view {
            seen_keys.write().insert(self.item.key.clone());
        }
        let mut look = Look::new().relative();
        if should_reveal {
            look = cn([look, reveal_look(is_in_view, self.column_index)]);
        }
        let probe = self.probe();
        let cell = div().look(look).child(probe).child(self.item.content);
        div()
            .relative()
            .mb(px(self.gap as f32))
            .child(view.probe())
            .child(cell)
    }
}

pub struct MasonryGrid {
    key: Key,
    items: Vec<MasonryGridItem>,
    look: Look,
    layout: MasonryGridLayout,
    column_width: f64,
    max_columns: usize,
    gap: f64,
    reveal_on_view: bool,
}

component!(MasonryGrid);
ndekoui_gpui::default_new!(MasonryGrid);

impl MasonryGrid {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            look: Look::new(),
            layout: MasonryGridLayout::default(),
            column_width: DEFAULT_COLUMN_WIDTH,
            max_columns: DEFAULT_MAX_COLUMNS,
            gap: DEFAULT_GAP,
            reveal_on_view: false,
        }
    }

    pub fn items(mut self, items: Vec<MasonryGridItem>) -> Self {
        self.items = items;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn layout(mut self, layout: MasonryGridLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn column_width(mut self, column_width: f64) -> Self {
        self.column_width = column_width;
        self
    }

    pub fn max_columns(mut self, max_columns: usize) -> Self {
        self.max_columns = max_columns;
        self
    }

    pub fn gap(mut self, gap: f64) -> Self {
        self.gap = gap;
        self
    }

    pub fn reveal_on_view(mut self, reveal_on_view: bool) -> Self {
        self.reveal_on_view = reveal_on_view;
        self
    }
}

impl RenderOnce for MasonryGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let measured = use_measured_size(window, cx);
        let heights = use_signal(window, cx, Heights::new);
        let seen_keys = use_hook(window, cx, || CopyValue::new(HashSet::new()));
        let gap = self.gap;
        let width = measured.size().map(|size| size.width);
        let column_count = column_count_of(
            width.unwrap_or_default(),
            self.column_width,
            gap,
            self.max_columns,
        );
        let known = heights.get();
        let keys = self.items.iter().map(|item| &item.key);
        let known_heights = keys.map(|key| known.get(key).copied());
        let has_every_height = known_heights.clone().all(|height| height.is_some());
        let cell_heights: Vec<f64> = known_heights
            .map(|height| f64::from(height.unwrap_or_default()))
            .collect();
        let columns = match self.layout {
            MasonryGridLayout::Columns => filled_columns_of(&cell_heights, column_count),
            MasonryGridLayout::Balanced => balanced_columns_of(&cell_heights, column_count),
        };
        let mut items: Vec<Option<MasonryGridItem>> = self.items.into_iter().map(Some).collect();
        let columns = columns.into_iter().enumerate();
        let columns = columns.map(|(column_index, places)| {
            let cells = places.into_iter().filter_map(|place| items[place].take());
            let cells = cells.map(|item| Cell {
                key: Key::here().named(SharedString::from(item.key.clone())),
                item,
                column_index,
                gap,
                reveal_on_view: self.reveal_on_view,
                seen_keys,
                heights,
            });
            let cells: Vec<Cell> = cells.collect();
            div()
                .flex()
                .flex_col()
                .flex_1()
                .flex_basis(px(0.0))
                .min_w_0()
                .children(cells)
        });
        let columns: Vec<_> = columns.collect();
        let is_measured = width.is_some() && has_every_height;
        let grid = div()
            .relative()
            .flex()
            .items_start()
            .gap(px(gap as f32))
            .when(!is_measured, |grid| grid.opacity(0.0))
            .child(measured.probe())
            .children(columns);
        div().look(self.look).child(grid)
    }
}

//! A squarified treemap: entries laid out in a rectangle, each with an area
//! in proportion to its value.

use std::cmp::Ordering;

/// A rectangle of the layout, in the units of the field it is laid on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreemapRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// What to place: an id and a value.
#[derive(Clone, Debug, PartialEq)]
pub struct TreemapEntry {
    pub id: String,
    pub value: f64,
}

/// An entry and the rectangle it was given.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedEntry {
    pub id: String,
    pub value: f64,
    pub rect: TreemapRect,
}

/// An entry and the area it takes.
#[derive(Clone, Debug)]
struct SizedEntry {
    entry: TreemapEntry,
    area: f64,
}

fn by_value_then_id(first: &TreemapEntry, second: &TreemapEntry) -> Ordering {
    let by_value = second.value.partial_cmp(&first.value);
    let difference = by_value.unwrap_or(Ordering::Equal);
    if difference != Ordering::Equal {
        return difference;
    }
    first.id.cmp(&second.id)
}

fn total_area(row: &[SizedEntry]) -> f64 {
    let mut total = 0.0;
    for item in row {
        total += item.area;
    }
    total
}

/// The worst aspect ratio of a row laid along a side: the closer to 1, the
/// squarer its tiles.
fn worst_ratio(row: &[SizedEntry], side: f64) -> f64 {
    let mut max = 0.0_f64;
    let mut min = f64::INFINITY;
    for item in row {
        max = max.max(item.area);
        min = min.min(item.area);
    }
    let sum = total_area(row);
    let side_squared = side * side;
    let sum_squared = sum * sum;
    let wide = (side_squared * max) / sum_squared;
    let tall = sum_squared / (side_squared * min);
    wide.max(tall)
}

fn placed_of(item: &SizedEntry, rect: TreemapRect) -> PlacedEntry {
    PlacedEntry {
        id: item.entry.id.clone(),
        value: item.entry.value,
        rect,
    }
}

/// Lays a row along the shorter side of the free rectangle and returns what
/// is left of it.
fn layout_row(row: &[SizedEntry], rect: TreemapRect, placed: &mut Vec<PlacedEntry>) -> TreemapRect {
    let row_area = total_area(row);
    let is_wide = rect.width >= rect.height;
    if is_wide {
        let column_width = row_area / rect.height;
        let mut y = rect.y;
        for item in row {
            let height = item.area / column_width;
            let tile = TreemapRect {
                x: rect.x,
                y,
                width: column_width,
                height,
            };
            placed.push(placed_of(item, tile));
            y += height;
        }
        return TreemapRect {
            x: rect.x + column_width,
            y: rect.y,
            width: rect.width - column_width,
            height: rect.height,
        };
    }
    let row_height = row_area / rect.width;
    let mut x = rect.x;
    for item in row {
        let width = item.area / row_height;
        let tile = TreemapRect {
            x,
            y: rect.y,
            width,
            height: row_height,
        };
        placed.push(placed_of(item, tile));
        x += width;
    }
    TreemapRect {
        x: rect.x,
        y: rect.y + row_height,
        width: rect.width,
        height: rect.height - row_height,
    }
}

/// Squarified treemap (Bruls, Huizing and van Wijk): entries sorted by
/// value, then by id, so the same input always gives the same layout.
pub fn squarify(entries: &[TreemapEntry], rect: TreemapRect) -> Vec<PlacedEntry> {
    let positive = entries.iter().filter(|entry| entry.value > 0.0);
    let mut sorted: Vec<TreemapEntry> = positive.cloned().collect();
    sorted.sort_by(by_value_then_id);
    let mut total = 0.0;
    for entry in &sorted {
        total += entry.value;
    }
    if total == 0.0 {
        return Vec::new();
    }
    let rect_area = rect.width * rect.height;
    let mut placed = Vec::new();
    let mut remaining = rect;
    let mut row: Vec<SizedEntry> = Vec::new();
    for entry in sorted {
        let share = entry.value / total;
        let area = share * rect_area;
        let item = SizedEntry { entry, area };
        if row.is_empty() {
            row = vec![item];
            continue;
        }
        let side = remaining.width.min(remaining.height);
        let mut grown = row.clone();
        grown.push(item.clone());
        let keeps_square = worst_ratio(&grown, side) <= worst_ratio(&row, side);
        if keeps_square {
            row = grown;
            continue;
        }
        remaining = layout_row(&row, remaining, &mut placed);
        row = vec![item];
    }
    if !row.is_empty() {
        layout_row(&row, remaining, &mut placed);
    }
    placed
}

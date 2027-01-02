use std::cmp::Ordering;
use std::collections::HashMap;

use gpui::DefiniteLength;
use ndekoui_gpui::prelude::*;

use super::data::{DAY_END, DAY_START};

#[derive(Clone)]
pub struct Timed {
    pub id: String,
    pub start: i32,
    pub end: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub column: usize,
    pub columns: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlockBox {
    pub top: DefiniteLength,
    pub height: DefiniteLength,
    pub left: DefiniteLength,
    pub width: DefiniteLength,
}

const DAY_SPAN: i32 = DAY_END - DAY_START;

fn by_start(first: &&Timed, second: &&Timed) -> Ordering {
    if first.start != second.start {
        return first.start.cmp(&second.start);
    }
    second.end.cmp(&first.end)
}

fn free_column_of(column_ends: &[i32], start: i32) -> usize {
    let free = column_ends.iter().position(|end| *end <= start);
    free.unwrap_or(column_ends.len())
}

fn set_column_end(column_ends: &mut Vec<i32>, column: usize, end: i32) {
    let Some(slot) = column_ends.get_mut(column) else {
        column_ends.push(end);
        return;
    };
    *slot = end;
}

fn close_cluster(places: &mut HashMap<String, Place>, cluster: &[&str], columns: usize) {
    for id in cluster {
        if let Some(place) = places.get_mut(*id) {
            place.columns = columns;
        }
    }
}

pub fn places_of(items: &[Timed]) -> HashMap<String, Place> {
    let mut ordered: Vec<&Timed> = items.iter().collect();
    ordered.sort_by(by_start);
    let mut places = HashMap::new();
    let mut cluster: Vec<&str> = Vec::new();
    let mut column_ends: Vec<i32> = Vec::new();
    let mut cluster_end = 0;
    for item in ordered {
        let starts_after_cluster = item.start >= cluster_end;
        if starts_after_cluster {
            close_cluster(&mut places, &cluster, column_ends.len());
            cluster.clear();
            column_ends.clear();
        }
        let column = free_column_of(&column_ends, item.start);
        set_column_end(&mut column_ends, column, item.end);
        let place = Place { column, columns: 1 };
        places.insert(item.id.clone(), place);
        cluster.push(&item.id);
        cluster_end = cluster_end.max(item.end);
    }
    close_cluster(&mut places, &cluster, column_ends.len());
    places
}

fn share_of(part: f64, whole: f64) -> DefiniteLength {
    let share = part / whole;
    relative(share as f32)
}

fn column_of(place: Option<Place>) -> usize {
    let Some(place) = place else {
        return 0;
    };
    place.column
}

fn columns_of(place: Option<Place>) -> usize {
    let Some(place) = place else {
        return 1;
    };
    place.columns
}

pub fn box_of(start: i32, end: i32, place: Option<Place>) -> BlockBox {
    let span = f64::from(DAY_SPAN);
    let offset = start - DAY_START;
    let length = end - start;
    let column = column_of(place) as f64;
    let columns = columns_of(place) as f64;
    BlockBox {
        top: share_of(f64::from(offset), span),
        height: share_of(f64::from(length), span),
        left: share_of(column, columns),
        width: share_of(1.0, columns),
    }
}

pub fn box_style_of(frame: &BlockBox) -> Look {
    Look::new()
        .top(frame.top)
        .h(frame.height)
        .left(frame.left)
        .w(frame.width)
}

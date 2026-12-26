#![allow(dead_code, reason = "each item uses only some of the moves")]

use ndekoui_leptos::dnd::{
    Collision, CollisionArgs, DragEvent, Droppable, Over, array_move, closest_center,
    closest_corners, pointer_within,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub id: String,
    pub cards: Vec<String>,
}

impl Zone {
    pub fn new(id: &str, cards: &[&str]) -> Self {
        let cards = cards.iter().map(|card| card.to_string());
        Self {
            id: id.to_string(),
            cards: cards.collect(),
        }
    }
}

fn place_of(cards: &[String], id: &str) -> Option<usize> {
    cards.iter().position(|card| card == id)
}

fn zone_named(zones: &[Zone], id: &str) -> Option<usize> {
    zones.iter().position(|zone| zone.id == id)
}

pub fn zone_holding(zones: &[Zone], card: &str) -> Option<usize> {
    zones
        .iter()
        .position(|zone| place_of(&zone.cards, card).is_some())
}

pub fn zone_aimed(zones: &[Zone], over: &str) -> Option<usize> {
    zone_named(zones, over).or_else(|| zone_holding(zones, over))
}

pub fn cards_in(zones: &[Zone], id: &str) -> Vec<String> {
    let index = zone_named(zones, id);
    let zone = index.map(|index| zones[index].cards.clone());
    zone.unwrap_or_default()
}

pub fn without_card(zones: &[Zone], card: &str) -> Vec<Zone> {
    let mut next = zones.to_vec();
    for zone in &mut next {
        zone.cards.retain(|listed| listed != card);
    }
    next
}

pub fn sent_to(zones: &[Zone], card: &str, id: &str) -> Vec<Zone> {
    let mut next = without_card(zones, card);
    if let Some(index) = zone_named(zones, id) {
        next[index].cards.push(card.to_string());
    }
    next
}

fn is_at_corner(args: &CollisionArgs, droppable: &Droppable) -> bool {
    let across = droppable.rect.left - args.collision_rect.left;
    let down = droppable.rect.top - args.collision_rect.top;
    across.abs() < 1.0 && down.abs() < 1.0
}

fn collision_by_keys(args: &CollisionArgs) -> Vec<Collision> {
    let mut droppables = args.droppables.iter();
    let reached = droppables.find(|droppable| is_at_corner(args, droppable));
    let Some(reached) = reached else {
        return closest_corners(args);
    };
    vec![Collision {
        id: reached.id.clone(),
        value: 0.0,
    }]
}

pub fn detect_collision(args: &CollisionArgs, zones: &[Zone]) -> Vec<Collision> {
    if args.pointer.is_none() {
        return collision_by_keys(args);
    }
    let hits = pointer_within(args);
    let zone_hit = hits.iter().find_map(|hit| {
        let index = zone_named(zones, &hit.id)?;
        Some((index, hit))
    });
    let Some((index, hit)) = zone_hit else {
        return hits;
    };
    let cards = &zones[index].cards;
    let inside = args
        .droppables
        .iter()
        .filter(|droppable| cards.contains(&droppable.id));
    let inside: Vec<Droppable> = inside.cloned().collect();
    if inside.is_empty() {
        let id = hit.id.clone();
        let value = hit.value;
        return vec![Collision { id, value }];
    }
    let card_args = CollisionArgs {
        droppables: inside,
        ..args.clone()
    };
    closest_center(&card_args)
}

fn is_below(event: &DragEvent, over: &Over) -> bool {
    let half = over.rect.height / 2.0;
    let middle = over.rect.top + half;
    event.active_rect.top > middle
}

pub fn carried_across(zones: &[Zone], event: &DragEvent, over: &Over) -> Vec<Zone> {
    let from = zone_holding(zones, &event.active);
    let to = zone_aimed(zones, &over.id);
    let (Some(from), Some(to)) = (from, to) else {
        return zones.to_vec();
    };
    if from == to {
        return zones.to_vec();
    }
    let target_cards = &zones[to].cards;
    let mut insert_at = target_cards.len();
    if let Some(place) = place_of(target_cards, &over.id) {
        insert_at = place;
        if is_below(event, over) {
            insert_at = place + 1;
        }
    }
    let mut next = without_card(zones, &event.active);
    next[to].cards.insert(insert_at, event.active.clone());
    next
}

pub fn reordered(zones: &[Zone], card: &str, over: &str) -> Vec<Zone> {
    let mut next = zones.to_vec();
    let Some(index) = zone_holding(zones, card) else {
        return next;
    };
    let cards = &zones[index].cards;
    let old_place = place_of(cards, card);
    let new_place = place_of(cards, over);
    if let (Some(old_place), Some(new_place)) = (old_place, new_place) {
        next[index].cards = array_move(cards, old_place, new_place);
    }
    next
}

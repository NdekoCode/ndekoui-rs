use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::kanban::parts::board::{
    KanbanBoard, KanbanZone, Landing, lane_look, lanes_look,
};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in, sent_to};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::mesh_tile::MeshTile;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_h_11()
        .flex_wrap()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .px_3()
        .py_1p5()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Parcel {
    id: &'static str,
    item: &'static str,
    reason: &'static str,
}

const PARCELS: [Parcel; 8] = [
    Parcel {
        id: "return-1",
        item: "Pocket watch",
        reason: "Colour is darker than shown",
    },
    Parcel {
        id: "return-2",
        item: "Typewriter",
        reason: "Arrived with a bent key",
    },
    Parcel {
        id: "return-3",
        item: "Printed scarf",
        reason: "Too short",
    },
    Parcel {
        id: "return-4",
        item: "Enamel mug",
        reason: "The rim is chipped",
    },
    Parcel {
        id: "return-5",
        item: "Rain jacket, L",
        reason: "Too large",
    },
    Parcel {
        id: "return-6",
        item: "E-reader",
        reason: "Ordered twice",
    },
    Parcel {
        id: "return-7",
        item: "Wall clock",
        reason: "Does not start",
    },
    Parcel {
        id: "return-8",
        item: "Canvas backpack",
        reason: "Changed their mind",
    },
];

const STAGES: [(&str, &str, &str); 3] = [
    ("arrived", "Arrived", "var(--series-3)"),
    ("checked", "Checked", "var(--series-1)"),
    ("refunded", "Refunded", "var(--series-2)"),
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new(
            "arrived",
            &["return-1", "return-2", "return-3", "return-5", "return-8"],
        ),
        Zone::new("checked", &["return-4", "return-6"]),
        Zone::new("refunded", &["return-7"]),
    ]
}

fn first_picked() -> Vec<String> {
    vec!["return-3".to_string(), "return-5".to_string()]
}

fn parcel_of(id: &str) -> Parcel {
    let found = PARCELS.into_iter().find(|parcel| parcel.id == id);
    found.unwrap_or(PARCELS[0])
}

fn stage_label_of(id: &str) -> &'static str {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1).unwrap_or_default()
}

fn holds(picked: &[String], id: &str) -> bool {
    picked.iter().any(|listed| listed == id)
}

fn toggled(picked: &[String], id: &str) -> Vec<String> {
    let mut next = picked.to_vec();
    if holds(picked, id) {
        next.retain(|listed| listed != id);
        return next;
    }
    next.push(id.to_string());
    next
}

fn in_board_order(zones: &[Zone], picked: &[String]) -> Vec<String> {
    let cards = zones.iter().flat_map(|zone| zone.cards.clone());
    cards.filter(|card| holds(picked, card)).collect()
}

fn all_sent_to(zones: &[Zone], picked: &[String], id: &str) -> Vec<Zone> {
    let mut next = zones.to_vec();
    for card in in_board_order(zones, picked) {
        next = sent_to(&next, &card, id);
    }
    next
}

fn gathered(zones: &[Zone], picked: &[String], landing: &Landing) -> Vec<Zone> {
    let mut followers = in_board_order(&landing.before, picked);
    followers.retain(|card| *card != landing.card);
    let mut next = zones.to_vec();
    for zone in &mut next {
        zone.cards.retain(|card| !followers.contains(card));
    }
    let Some(zone) = next.iter_mut().find(|zone| zone.id == landing.to) else {
        return next;
    };
    let lead = zone.cards.iter().position(|card| *card == landing.card);
    let after = lead.map(|lead| lead + 1).unwrap_or_default();
    let rest = zone.cards.split_off(after);
    zone.cards.extend(followers);
    zone.cards.extend(rest);
    next
}

fn picked_text_of(count: usize) -> String {
    match count {
        0 => "Tick parcels to move several at once".to_string(),
        _ => format!("{} ticked", count_of(count, "parcel", None)),
    }
}

struct ParcelFace {
    key: Key,
    parcel: Parcel,
}

component!(ParcelFace);

impl ParcelFace {
    #[track_caller]
    pub fn new(parcel: Parcel) -> Self {
        Self {
            key: Key::here(),
            parcel,
        }
    }
}

impl RenderOnce for ParcelFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { parcel, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_2p5().pr_6())
            .child(
                MeshTile::new()
                    .look(
                        Look::new()
                            .size_8()
                            .flex_shrink_0()
                            .rounded(theme().radius_md),
                    )
                    .seed(parcel.item),
            )
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(parcel.item),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(parcel.reason),
                    ),
            )
    }
}

pub struct Kanban07 {
    key: Key,
}

component!(Kanban07);
ndekoui_gpui::default_new!(Kanban07);

#[allow(dead_code)]
impl Kanban07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, first_zones);
        let picked = use_signal(window, cx, first_picked);
        let news = use_signal(window, cx, String::new);
        let label_of = use_callback(window, cx, |id: String| parcel_of(&id).item.to_string());
        let zone_label_of = use_callback(window, cx, |id: String| stage_label_of(&id).to_string());
        let face = use_callback(window, cx, |id: String| {
            ParcelFace::new(parcel_of(&id)).into_any_element()
        });
        let tools = use_callback(window, cx, {
            let picked = picked.clone();
            move |id: String| {
                let label = format!("Tick {}", parcel_of(&id).item);
                let is_picked = holds(&picked.read(), &id);
                div()
                    .look(Look::new().absolute().right_2p5().top_2p5().flex())
                    .child(
                        Checkbox::new()
                            .checked(is_picked)
                            .aria_label(label)
                            .on_checked_change({
                                let picked = picked.clone();
                                move |_: bool| {
                                    let next = toggled(&picked.peek(), &id);
                                    picked.set(next);
                                }
                            }),
                    )
                    .into_any_element()
            }
        });
        let stack_of = use_callback(window, cx, {
            let picked = picked.clone();
            move |id: String| {
                let picked = picked.read();
                if holds(&picked, &id) {
                    return picked.len();
                }
                1
            }
        });
        let on_drop = use_callback(window, cx, {
            let news = news.clone();
            let picked = picked.clone();
            let zones = zones.clone();
            move |landing: Landing| {
                let is_group = holds(&picked.peek(), &landing.card);
                if !is_group {
                    return;
                }
                let next = gathered(&zones.peek(), &picked.peek(), &landing);
                let count = count_of(picked.peek().len(), "parcel", None);
                let stage = stage_label_of(&landing.to);
                zones.set(next);
                news.set(format!("{count} moved to {stage}"));
                picked.set(Vec::new());
            }
        });
        let send = {
            let news = news.clone();
            let picked = picked.clone();
            let zones = zones.clone();
            move |id: &'static str| {
                let next = all_sent_to(&zones.peek(), &picked.peek(), id);
                let count = count_of(picked.peek().len(), "parcel", None);
                let stage = stage_label_of(id);
                zones.set(next);
                news.set(format!("{count} moved to {stage}"));
                picked.set(Vec::new());
            }
        };
        let count = picked.read().len();
        let is_idle = count == 0;
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Returns board")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Returns, this morning"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(news.to_string()),
                    ),
            )
            .child(
                KanbanBoard::new(
                    zones,
                    move |event| label_of.call(event),
                    move |event| zone_label_of.call(event),
                    move |event| face.call(event),
                )
                .tools(move |event| tools.call(event))
                .stack_of(move |event| stack_of.call(event))
                .on_drop(move |event| on_drop.call(event))
                .child(div().look(lanes_look()).children(STAGES.into_iter().map(
                    |(id, title, color)| {
                        KanbanZone::new()
                            .key(id)
                            .look(lane_look())
                            .id(id)
                            .empty("No parcel here")
                            .header(
                                LaneHead::new()
                                    .title(title)
                                    .color(color)
                                    .count(cards_in(&zones.read(), id).len())
                                    .into_any_element(),
                            )
                    },
                ))),
            )
            .child(
                div()
                    .look(bar_look())
                    .role(Role::Group)
                    .aria_label("Ticked parcels")
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).tabular())
                            .child(picked_text_of(count)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .ml_auto()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_1(),
                            )
                            .children(STAGES.into_iter().map(|(id, title, _)| {
                                Button::new()
                                    .key(id)
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .disabled(is_idle)
                                    .on_click({
                                        let send = send.clone();
                                        move |_| send(id)
                                    })
                                    .child(format!("To {title}"))
                            }))
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(is_idle)
                                    .on_click(move |_| picked.set(Vec::new()))
                                    .child("Untick all"),
                            ),
                    ),
            )
    }
}

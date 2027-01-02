use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, Landing};
use crate::components::kanban::parts::moves::{Zone, cards_in};
use crate::components::ui::avatar::Avatar;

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

fn grid_look() -> Look {
    Look::new()
        .grid()
        .min_w(rems(42.0))
        .grid_columns(&[
            Track::Rem(8.5),
            Track::Fr(1.0),
            Track::Fr(1.0),
            Track::Fr(1.0),
        ])
        .items_stretch()
        .gap_2()
        .p_1()
}

const COOKS: [(&str, &str); 3] = [
    ("mira", "Mira Oduya"),
    ("idris", "Idris Vale"),
    ("sana", "Sana Koch"),
];

const STAGES: [(&str, &str); 3] = [
    ("prepare", "To prepare"),
    ("cook", "On the stove"),
    ("plate", "Plated"),
];

const EVENING_MINUTES: u32 = 90;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Dish {
    id: &'static str,
    name: &'static str,
    guests: u32,
    minutes: u32,
}

const DISHES: [Dish; 7] = [
    Dish {
        id: "dish-1",
        name: "Beetroot tartare",
        guests: 80,
        minutes: 40,
    },
    Dish {
        id: "dish-2",
        name: "Smoked trout",
        guests: 64,
        minutes: 35,
    },
    Dish {
        id: "dish-3",
        name: "Barley risotto",
        guests: 80,
        minutes: 55,
    },
    Dish {
        id: "dish-4",
        name: "Roast carrots",
        guests: 80,
        minutes: 30,
    },
    Dish {
        id: "dish-5",
        name: "Children's pasta",
        guests: 11,
        minutes: 15,
    },
    Dish {
        id: "dish-6",
        name: "Almond cake",
        guests: 80,
        minutes: 45,
    },
    Dish {
        id: "dish-7",
        name: "Poached pears",
        guests: 24,
        minutes: 25,
    },
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("mira:prepare", &["dish-4"]),
        Zone::new("mira:cook", &["dish-3"]),
        Zone::new("mira:plate", &["dish-1"]),
        Zone::new("idris:prepare", &["dish-5"]),
        Zone::new("idris:cook", &["dish-2"]),
        Zone::new("idris:plate", &[]),
        Zone::new("sana:prepare", &["dish-7"]),
        Zone::new("sana:cook", &["dish-6"]),
        Zone::new("sana:plate", &[]),
    ]
}

fn dish_of(id: &str) -> Dish {
    let found = DISHES.into_iter().find(|dish| dish.id == id);
    found.unwrap_or(DISHES[0])
}

fn cell_of(cook: &str, stage: &str) -> String {
    format!("{cook}:{stage}")
}

fn parts_of(cell: &str) -> (&'static str, &'static str) {
    let (cook, stage) = cell.split_once(':').unwrap_or_default();
    let cook = COOKS.into_iter().find(|listed| listed.0 == cook);
    let stage = STAGES.into_iter().find(|listed| listed.0 == stage);
    let cook = cook.map(|cook| cook.1).unwrap_or_default();
    let stage = stage.map(|stage| stage.1).unwrap_or_default();
    (cook, stage)
}

fn cell_label_of(cell: &str) -> String {
    let (cook, stage) = parts_of(cell);
    format!("{cook}, {stage}")
}

fn minutes_left_of(zones: &[Zone], cook: &str) -> u32 {
    let open = ["prepare", "cook"].map(|stage| cards_in(zones, &cell_of(cook, stage)));
    let dishes = open.concat();
    dishes.iter().map(|id| dish_of(id).minutes).sum()
}

fn load_text_of(minutes: u32) -> String {
    match minutes {
        0 => "Free now".to_string(),
        _ => format!("{minutes} min left"),
    }
}

fn load_tone_of(minutes: u32) -> Look {
    let is_late = minutes > EVENING_MINUTES;
    if is_late {
        return Look::new()
            .text_color(theme().warning_foreground)
            .text_xs()
            .line_height(rems(1.0))
            .tabular()
            .transition(Moves::COLORS, 150, Curve::Default);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn news_of(landing: Option<&Landing>) -> String {
    let Some(landing) = landing else {
        return "Move a dish down to hand it to another cook.".to_string();
    };
    let dish = dish_of(&landing.card).name;
    let (cook, stage) = parts_of(&landing.to);
    format!("{dish}: {cook}, {stage}")
}

fn dish_face(id: String) -> AnyElement {
    let dish = dish_of(&id);
    div()
        .child(
            div()
                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                .child(dish.name),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .justify_between()
                        .gap_2()
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(div().child(format!("{} plates", dish.guests)))
                .child(div().child(format!("{} min", dish.minutes))),
        )
        .into_any_element()
}

pub struct Kanban02 {
    key: Key,
}

component!(Kanban02);
ndekoui_gpui::default_new!(Kanban02);

#[allow(dead_code)]
impl Kanban02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, first_zones);
        let last = use_signal(window, cx, || None::<Landing>);
        let label_of = use_callback(window, cx, |id: String| dish_of(&id).name.to_string());
        let zone_label_of = use_callback(window, cx, |id: String| cell_label_of(&id));
        let face = use_callback(window, cx, dish_face);
        let on_drop = use_callback(window, cx, {
            let last = last.clone();
            move |landing: Landing| last.set(Some(landing))
        });
        let news = news_of(last.read().as_ref());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Kitchen board")
            .child(
                div()
                    .look(Look::new().px_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Saturday wedding, kitchen"),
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
                            .child(news),
                    ),
            )
            .child(
                KanbanBoard::new(
                    zones,
                    move |event| label_of.call(event),
                    move |event| zone_label_of.call(event),
                    move |event| face.call(event),
                )
                .on_drop(move |event| on_drop.call(event))
                .child(
                    div().look(Look::new().overflow_x_scroll()).child(
                        div()
                            .look(grid_look())
                            .child(div())
                            .children(STAGES.into_iter().map(|(id, title)| {
                                div()
                                    .id(id)
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title)
                            }))
                            .children(COOKS.into_iter().flat_map(|(cook, name)| {
                                Roots::new()
                                    .child(
                                        div()
                                            .id(cook)
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_col()
                                                    .gap_1p5()
                                                    .px_1()
                                                    .py_2(),
                                            )
                                            .child(
                                                Avatar::new().look(Look::new().size_7()).seed(name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(name),
                                            )
                                            .child(
                                                div()
                                                    .look(load_tone_of(minutes_left_of(
                                                        &zones.read(),
                                                        cook,
                                                    )))
                                                    .child(load_text_of(minutes_left_of(
                                                        &zones.read(),
                                                        cook,
                                                    ))),
                                            ),
                                    )
                                    .children(STAGES.into_iter().map(|(stage, title)| {
                                        KanbanZone::new()
                                            .key(cell_of(cook, stage))
                                            .id(cell_of(cook, stage))
                                            .empty(format!("Nothing {}", title.to_lowercase()))
                                    }))
                            })),
                    ),
                ),
            )
    }
}

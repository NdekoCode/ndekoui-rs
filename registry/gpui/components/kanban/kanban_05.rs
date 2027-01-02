use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronsLeftIcon, ChevronsRightIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::sideways;

use crate::components::kanban::parts::board::{
    KanbanBoard, KanbanZone, Landing, lane_look, lanes_look,
};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(64.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
}

fn folded_lane_look() -> Look {
    Look::new().min_h_64().w_11().flex_shrink_0().p_1()
}

fn unfold_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .min_h(rems(15.5))
        .w_full()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .py_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Person {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    since: &'static str,
}

const PEOPLE: [Person; 9] = [
    Person {
        id: "person-1",
        name: "Yara Conti",
        detail: "Ran a bakery for six years",
        since: "2 days",
    },
    Person {
        id: "person-2",
        name: "Bram Kessel",
        detail: "Night shifts are fine",
        since: "4 days",
    },
    Person {
        id: "person-3",
        name: "Adaeze Nwosu",
        detail: "Trial shift on Thursday",
        since: "1 day",
    },
    Person {
        id: "person-4",
        name: "Finn Aalto",
        detail: "Weekends only",
        since: "6 days",
    },
    Person {
        id: "person-5",
        name: "Rosa Iglesias",
        detail: "Offer sent, answers Friday",
        since: "3 days",
    },
    Person {
        id: "person-6",
        name: "Milo Petrov",
        detail: "Took another job",
        since: "2 weeks",
    },
    Person {
        id: "person-7",
        name: "Greta Holst",
        detail: "Starts on 1 June",
        since: "5 days",
    },
    Person {
        id: "person-8",
        name: "Sami Rahal",
        detail: "Ask again in autumn",
        since: "3 weeks",
    },
    Person {
        id: "person-9",
        name: "Wen Zhao",
        detail: "Second talk with the chef",
        since: "1 day",
    },
];

const STAGES: [(&str, &str, &str); 5] = [
    ("new", "New", "var(--series-3)"),
    ("talk", "Talking", "var(--series-1)"),
    ("offer", "Offer", "var(--series-4)"),
    ("hired", "Hired", "var(--series-2)"),
    ("later", "Not now", "var(--series-5)"),
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("new", &["person-1", "person-4", "person-2"]),
        Zone::new("talk", &["person-3", "person-9"]),
        Zone::new("offer", &["person-5"]),
        Zone::new("hired", &["person-7"]),
        Zone::new("later", &["person-6", "person-8"]),
    ]
}

fn first_folded() -> Vec<String> {
    vec!["hired".to_string(), "later".to_string()]
}

fn person_of(id: &str) -> Person {
    let found = PEOPLE.into_iter().find(|person| person.id == id);
    found.unwrap_or(PEOPLE[0])
}

fn stage_label_of(id: &str) -> &'static str {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1).unwrap_or_default()
}

fn holds(folded: &[String], id: &str) -> bool {
    folded.iter().any(|listed| listed == id)
}

fn lane_look_of(is_folded: bool) -> Look {
    if is_folded {
        return folded_lane_look();
    }
    lane_look()
}

fn news_of(landing: Option<&Landing>) -> String {
    let Some(landing) = landing else {
        return "A folded column opens when a card is dragged over it.".to_string();
    };
    let name = person_of(&landing.card).name;
    let stage = stage_label_of(&landing.to);
    format!("{name} is now in {stage}.")
}

fn person_face(id: String) -> AnyElement {
    let person = person_of(&id);
    div()
        .look(Look::new().flex().items_center().gap_2())
        .child(
            Avatar::new()
                .look(Look::new().size_7().flex_shrink_0())
                .seed(person.name),
        )
        .child(
            div()
                .look(Look::new().min_w_0().flex_1())
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_baseline()
                                .justify_between()
                                .gap_2(),
                        )
                        .child(
                            div()
                                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                .child(person.name),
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
                                .child(person.since),
                        ),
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
                        .child(person.detail),
                ),
        )
        .into_any_element()
}

fn fold_id_of(base: &str, id: &str) -> String {
    format!("{base}-{id}")
}

struct FoldingHead {
    key: Key,
    id: String,
    title: &'static str,
    color: &'static str,
    count: usize,
    is_folded: bool,
    on_fold: EventHandler<bool>,
}

component!(FoldingHead);

impl FoldingHead {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            title: "",
            color: "",
            count: 0,
            is_folded: false,
            on_fold: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_folded(mut self, is_folded: bool) -> Self {
        self.is_folded = is_folded;
        self
    }

    pub fn on_fold(mut self, on_fold: impl Fn(bool) + 'static) -> Self {
        self.on_fold = Callback::new(on_fold);
        self
    }
}

impl RenderOnce for FoldingHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            color,
            count,
            is_folded,
            on_fold,
            ..
        } = self;

        if is_folded {
            return html::button()
                .look(unfold_look())
                .id(id)
                .aria_expanded(false)
                .aria_label(format!("Open {title}, {count} inside"))
                .on_click(move |_| on_fold.call(false))
                .child(ChevronsRightIcon::new().look(Look::new().size_4().flex_shrink_0()))
                .child(
                    div()
                        .look(Look::new().text_xs().line_height(rems(1.0)).tabular())
                        .child(count.to_string()),
                )
                .child(
                    div()
                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                        .child(sideways::downward(title)),
                )
                .into_any_element();
        }
        LaneHead::new()
            .title(title)
            .color(color)
            .count(count)
            .child(
                Button::new()
                    .id(id)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_expanded(true)
                    .aria_label(format!("Fold {title}"))
                    .on_click(move |_| on_fold.call(true))
                    .child(ChevronsLeftIcon::new()),
            )
            .into_any_element()
    }
}

pub struct Kanban05 {
    key: Key,
}

component!(Kanban05);
ndekoui_gpui::default_new!(Kanban05);

#[allow(dead_code)]
impl Kanban05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let zones = use_signal(window, cx, first_zones);
        let folded = use_signal(window, cx, first_folded);
        let last = use_signal(window, cx, || None::<Landing>);
        let label_of = use_callback(window, cx, |id: String| person_of(&id).name.to_string());
        let zone_label_of = use_callback(window, cx, |id: String| stage_label_of(&id).to_string());
        let face = use_callback(window, cx, person_face);
        let on_target = use_callback(window, cx, {
            let folded = folded.clone();
            move |id: String| {
                if holds(&folded.peek(), &id) {
                    folded.write().retain(|listed| *listed != id);
                }
            }
        });
        let on_drop = use_callback(window, cx, {
            let last = last.clone();
            move |landing: Landing| last.set(Some(landing))
        });
        let fold = {
            let base = base.clone();
            let folded = folded.clone();
            move |id: &'static str, wants_fold: bool| {
                focus_on(&fold_id_of(&base.peek(), id));
                if wants_fold {
                    folded.write().push(id.to_string());
                    return;
                }
                folded.write().retain(|listed| listed != id);
            }
        };
        let news = news_of(last.read().as_ref());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Hiring board")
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
                            .child("Kitchen porter, two places"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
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
                .on_target(move |event| on_target.call(event))
                .on_drop(move |event| on_drop.call(event))
                .child(
                    div()
                        .look(cn([lanes_look(), Look::new().items_stretch()]))
                        .children(STAGES.into_iter().map(|(id, title, color)| {
                            KanbanZone::new()
                                .key(id)
                                .look(lane_look_of(holds(&folded.read(), id)))
                                .id(id)
                                .empty("Nobody here")
                                .is_folded(holds(&folded.read(), id))
                                .header(
                                    FoldingHead::new()
                                        .id(fold_id_of(&base.peek(), id))
                                        .title(title)
                                        .color(color)
                                        .count(cards_in(&zones.read(), id).len())
                                        .is_folded(holds(&folded.read(), id))
                                        .on_fold({
                                            let fold = fold.clone();
                                            move |wants_fold: bool| fold(id, wants_fold)
                                        })
                                        .into_any_element(),
                                )
                        })),
                ),
            )
    }
}

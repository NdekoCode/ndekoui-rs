use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, lane_look, lanes_look};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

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

fn person_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded_full()
        .p_0p5()
        .opacity(0.6)
        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-pressed", |look| look.bg(theme().primary).opacity(1.0))
}

fn label_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded_full()
        .opacity(0.6)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .hover(|look| look.opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-pressed", |look| look.opacity(1.0))
}

const PEOPLE: [&str; 4] = ["Edda Storm", "Jules Okafor", "Nils Weber", "Pia Lund"];

const LABELS: [(&str, &str); 4] = [
    ("Beds", "var(--series-2)"),
    ("Water", "var(--series-1)"),
    ("Tools", "var(--series-4)"),
    ("Visitors", "var(--series-5)"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Chore {
    id: &'static str,
    title: &'static str,
    who: &'static str,
    label: &'static str,
}

const fn chore(
    id: &'static str,
    title: &'static str,
    who: &'static str,
    label: &'static str,
) -> Chore {
    Chore {
        id,
        title,
        who,
        label,
    }
}

const CHORES: [Chore; 9] = [
    chore("chore-1", "Thin the carrots", "Edda Storm", "Beds"),
    chore("chore-2", "Fix the drip line", "Nils Weber", "Water"),
    chore("chore-3", "Sharpen the hoes", "Jules Okafor", "Tools"),
    chore("chore-4", "Tour for the school", "Pia Lund", "Visitors"),
    chore("chore-5", "Empty the rain barrel", "Edda Storm", "Water"),
    chore("chore-6", "Compost on bed four", "Jules Okafor", "Beds"),
    chore("chore-7", "Paint the visitor sign", "Pia Lund", "Visitors"),
    chore("chore-8", "Order a new spade", "Nils Weber", "Tools"),
    chore("chore-9", "Sow the late beans", "Edda Storm", "Beds"),
];

const STAGES: [(&str, &str, &str); 3] = [
    ("open", "This week", "var(--series-3)"),
    ("doing", "Started", "var(--series-1)"),
    ("done", "Done", "var(--series-2)"),
];

#[derive(Clone, Debug, Default, PartialEq)]
struct Filter {
    people: Vec<&'static str>,
    labels: Vec<&'static str>,
}

impl Filter {
    fn is_empty(&self) -> bool {
        self.people.is_empty() && self.labels.is_empty()
    }

    fn shows(&self, chore: Chore) -> bool {
        let fits_person = self.people.is_empty() || self.people.contains(&chore.who);
        let fits_label = self.labels.is_empty() || self.labels.contains(&chore.label);
        fits_person && fits_label
    }
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("open", &["chore-1", "chore-2", "chore-4", "chore-8"]),
        Zone::new("doing", &["chore-3", "chore-6", "chore-7"]),
        Zone::new("done", &["chore-5", "chore-9"]),
    ]
}

fn chore_of(id: &str) -> Chore {
    let found = CHORES.into_iter().find(|chore| chore.id == id);
    found.unwrap_or(CHORES[0])
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn colour_of(label: &str) -> &'static str {
    let found = LABELS.into_iter().find(|listed| listed.0 == label);
    found.map(|listed| listed.1).unwrap_or_default()
}

fn toggle_in(list: &mut Vec<&'static str>, value: &'static str) {
    if list.contains(&value) {
        list.retain(|listed| *listed != value);
        return;
    }
    list.push(value);
}

fn shown_in(zones: &[Zone], id: &str, filter: &Filter) -> Vec<String> {
    let mut cards = cards_in(zones, id);
    cards.retain(|card| filter.shows(chore_of(card)));
    cards
}

fn empty_text_of(zones: &[Zone], id: &str) -> String {
    let hidden = cards_in(zones, id).len();
    match hidden {
        0 => "Nothing here".to_string(),
        _ => format!("{} hidden by the filter", count_of(hidden, "chore", None)),
    }
}

fn shown_text_of(filter: &Filter) -> String {
    let whole = CHORES.len();
    let shown = CHORES.into_iter().filter(|chore| filter.shows(*chore));
    let count = shown.count();
    if filter.is_empty() {
        return format!("All {whole} chores");
    }
    format!("{count} of {whole} chores")
}

struct ChoreFace {
    key: Key,
    chore: Chore,
}

roots!(ChoreFace);

impl ChoreFace {
    #[track_caller]
    pub fn new(chore: Chore) -> Self {
        Self {
            key: Key::here(),
            chore,
        }
    }
}

impl RenderRoots for ChoreFace {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { chore, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child(chore.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        Chip::new()
                            .color(css_color(colour_of(chore.label)))
                            .child(chore.label),
                    )
                    .child(Avatar::new().look(Look::new().size_5()).seed(chore.who)),
            )
    }
}

pub struct Kanban08 {
    key: Key,
}

component!(Kanban08);
ndekoui_gpui::default_new!(Kanban08);

#[allow(dead_code)]
impl Kanban08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, first_zones);
        let filter = use_signal(window, cx, Filter::default);
        let label_of = use_callback(window, cx, |id: String| {
            let chore = chore_of(&id);
            format!("{}, {}, {}", chore.title, chore.label, chore.who)
        });
        let zone_label_of = use_callback(window, cx, |id: String| stage_label_of(&id));
        let face = use_callback(window, cx, |id: String| {
            ChoreFace::new(chore_of(&id)).into_any_element()
        });
        let shown_text = shown_text_of(&filter.read());
        let has_filter = !filter.read().is_empty();
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Garden board")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Mill Lane garden"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center())
                            .role(Role::Group)
                            .aria_label("Filter by person")
                            .children(PEOPLE.into_iter().map(|name| {
                                html::button()
                                    .key(name)
                                    .look(person_look())
                                    .title(name)
                                    .aria_label(name)
                                    .aria_pressed(filter.read().people.contains(&name))
                                    .on_click({
                                        let filter = filter.clone();
                                        let name = name;
                                        move |_| toggle_in(&mut filter.write().people, name)
                                    })
                                    .child(Avatar::new().look(Look::new().size_6()).seed(name))
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_1())
                            .role(Role::Group)
                            .aria_label("Filter by label")
                            .children(LABELS.into_iter().map(|(name, color)| {
                                html::button()
                                    .key(name)
                                    .look(label_look())
                                    .aria_pressed(filter.read().labels.contains(&name))
                                    .on_click({
                                        let filter = filter.clone();
                                        let name = name;
                                        move |_| toggle_in(&mut filter.write().labels, name)
                                    })
                                    .child(Chip::new().color(css_color(color)).child(name))
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().h_7().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(shown_text),
                            )
                            .when(has_filter, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let filter = filter.clone();
                                            move |_| filter.set(Filter::default())
                                        })
                                        .child("Show all"),
                                )
                            }),
                    ),
            )
            .child(
                KanbanBoard::new(
                    zones,
                    move |event| label_of.call(event),
                    move |event| zone_label_of.call(event),
                    move |event| face.call(event),
                )
                .child(
                    div()
                        .look(cn([lanes_look(), Look::new().min_h_72()]))
                        .children(STAGES.into_iter().map(|(id, title, color)| {
                            KanbanZone::new()
                                .key(id)
                                .look(lane_look())
                                .id(id)
                                .empty(empty_text_of(&zones.read(), id))
                                .cards(shown_in(&zones.read(), id, &filter.read()))
                                .header(
                                    LaneHead::new()
                                        .title(title)
                                        .color(color)
                                        .count(shown_in(&zones.read(), id, &filter.read()).len())
                                        .into_any_element(),
                                )
                        })),
                ),
            )
    }
}

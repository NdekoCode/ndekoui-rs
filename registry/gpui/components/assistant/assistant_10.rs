use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BookmarkIcon, CalendarCheckIcon, CheckIcon, MapPinIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::bubble::Bubble;
use super::parts::panel::{PanelCard, enter_look, hint_look, well_look};
use super::parts::picture::Picture;

fn fact_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .flex_col()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
}

#[derive(Clone)]
struct Home {
    name: &'static str,
    place: &'static str,
    price: u32,
    rooms: u32,
    size: u32,
    walk: u32,
    seed: u32,
    reason: &'static str,
}

static HOMES: [Home; 3] = [
    Home {
        name: "Harbour loft",
        place: "Quay Street",
        price: 1_480,
        rooms: 2,
        size: 64,
        walk: 6,
        seed: 11,
        reason: "Closest to the station",
    },
    Home {
        name: "Garden flat",
        place: "Elm Row",
        price: 1_320,
        rooms: 3,
        size: 71,
        walk: 14,
        seed: 24,
        reason: "Has the garden you asked for",
    },
    Home {
        name: "Top floor studio",
        place: "Mill Lane",
        price: 990,
        rooms: 1,
        size: 38,
        walk: 9,
        seed: 37,
        reason: "Well below your limit",
    },
];

const REFINES: [(&str, &str); 3] = [
    ("cheap", "Under 1,400"),
    ("rooms", "Two rooms or more"),
    ("near", "Ten minutes to the station"),
];

fn fits(home: &Home, refine: &str) -> bool {
    match refine {
        "cheap" => home.price < 1_400,
        "rooms" => home.rooms >= 2,
        "near" => home.walk <= 10,
        _ => true,
    }
}

fn homes_for(refine: Option<&'static str>) -> Vec<usize> {
    let wanted = refine.unwrap_or_default();
    let indexes = 0..HOMES.len();
    indexes
        .filter(|index| fits(&HOMES[*index], wanted))
        .collect()
}

fn reply_of(refine: Option<&'static str>) -> String {
    let count = homes_for(refine).len();
    let homes = count_of(count, "home", None);
    if refine.is_none() {
        return format!("I found {homes} near the harbour that are free in August.");
    }
    format!("That leaves {homes}.")
}

fn label_of(refine: &str) -> &'static str {
    let found = REFINES.iter().find(|(value, _)| *value == refine);
    found.map_or("", |(_, label)| label)
}

fn price_of(amount: u32) -> String {
    let thousands = amount / 1_000;
    let rest = amount % 1_000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn visits_line_of(count: usize) -> String {
    if count == 0 {
        return "No visit asked yet".to_string();
    }
    let visits = count_of(count, "visit", None);
    format!("{visits} asked, the agency confirms by email")
}

fn save_label_of(name: &str, is_saved: bool) -> String {
    if is_saved {
        return format!("Remove {name} from saved");
    }
    format!("Save {name}")
}

fn save_look_of(is_saved: bool) -> Look {
    if is_saved {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground)
            .absolute()
            .top_2()
            .right_2()
            .hover(|look| look.bg(theme().primary.opacity(0.9)));
    }
    Look::new()
        .bg(theme().card.opacity(0.9))
        .absolute()
        .top_2()
        .right_2()
        .hover(|look| look.bg(theme().card))
}

fn visit_label_of(is_asked: bool) -> &'static str {
    if is_asked {
        return "Visit asked";
    }
    "Ask for a visit"
}

fn visit_variant_of(is_asked: bool) -> ButtonVariant {
    if is_asked {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Outline
}

fn toggled(marks: [bool; 3], index: usize) -> [bool; 3] {
    let mut next = marks;
    next[index] = !next[index];
    next
}

fn marked(marks: [bool; 3]) -> usize {
    marks.into_iter().filter(|is_marked| *is_marked).count()
}

struct HomeCard {
    key: Key,
    index: usize,
    is_saved: bool,
    is_asked: bool,
    on_save: EventHandler<usize>,
    on_visit: EventHandler<usize>,
}

component!(HomeCard);

impl HomeCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            is_saved: false,
            is_asked: false,
            on_save: Callback::new(|_| {}),
            on_visit: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_saved(mut self, is_saved: bool) -> Self {
        self.is_saved = is_saved;
        self
    }

    pub fn is_asked(mut self, is_asked: bool) -> Self {
        self.is_asked = is_asked;
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(usize) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_visit(mut self, on_visit: impl Fn(usize) + 'static) -> Self {
        self.on_visit = Callback::new(on_visit);
        self
    }
}

impl RenderOnce for HomeCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            is_saved,
            is_asked,
            on_save,
            on_visit,
            ..
        } = self;

        let home = &HOMES[index];
        div()
            .look(cn([
                well_look(),
                enter_look(),
                Look::new()
                    .flex()
                    .w(rems(15.0))
                    .flex_shrink_0()
                    .flex_col()
                    .overflow_hidden(),
            ]))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Picture::new()
                            .look(Look::new().aspect_ratio(16.0 / 10.0).w_full())
                            .seed(home.seed)
                            .label(home.name),
                    )
                    .child(
                        Button::new()
                            .look(save_look_of(is_saved))
                            .size(ButtonSize::IconSm)
                            .variant(ButtonVariant::Ghost)
                            .aria_pressed(is_saved)
                            .aria_label(save_label_of(home.name, is_saved))
                            .on_click({
                                let index = index.clone();
                                move |_| on_save.call(index)
                            })
                            .child(BookmarkIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_1().flex_col().gap_2p5().p_3())
                    .child(
                        div()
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
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(home.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_size(px(13.0)).tabular())
                                            .child(price_of(home.price)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        hint_look(),
                                        Look::new().flex().items_center().gap_1(),
                                    ]))
                                    .child(MapPinIcon::new().look(Look::new().size_3()))
                                    .child(home.place),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(fact_look())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Rooms"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(home.rooms.to_string()),
                                    ),
                            )
                            .child(
                                div()
                                    .look(fact_look())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Size"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(format!("{} m²", home.size)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(fact_look())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Station"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(format!("{} min", home.walk)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .child(home.reason),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().mt_auto().w_full())
                            .variant(visit_variant_of(is_asked))
                            .aria_pressed(is_asked)
                            .on_click(move |_| on_visit.call(index))
                            .map(|parent| {
                                if is_asked {
                                    return parent.child(CheckIcon::new());
                                }
                                parent.child(CalendarCheckIcon::new())
                            })
                            .child(visit_label_of(is_asked)),
                    ),
            )
    }
}

pub struct Assistant10 {
    key: Key,
}

component!(Assistant10);
ndekoui_gpui::default_new!(Assistant10);

#[allow(dead_code)]
impl Assistant10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let refine = use_signal(window, cx, || None::<&'static str>);
        let saved = use_signal(window, cx, || [false; 3]);
        let asked = use_signal(window, cx, || [false; 3]);
        let current = refine();
        let save = {
            let saved = saved.clone();
            move |index: usize| {
                let next = toggled(saved(), index);
                saved.set(next);
            }
        };
        let visit = {
            let asked = asked.clone();
            move |index: usize| {
                let next = toggled(asked(), index);
                asked.set(next);
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Find a home")
            .note("Fictional homes and drawn pictures.")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        Bubble::new().is_mine(true).child(
                            "Something near the harbour, free in August, up to 1,500 a month.",
                        ),
                    )
                    .when_some(current, |parent, value| {
                        parent.child(
                            Bubble::new()
                                .key(value)
                                .is_mine(true)
                                .child(label_of(value)),
                        )
                    })
                    .child(
                        Bubble::new()
                            .key(format!("reply-{}", current.unwrap_or_default()))
                            .child(reply_of(current)),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .mx_neg_4()
                            .flex()
                            .gap_3()
                            .overflow_x_scroll()
                            .px_4()
                            .pb_1()
                            .sm(|look| look.mx_neg_5().px_5()),
                    )
                    .tabindex(0)
                    .role(Role::Group)
                    .aria_label("Homes found")
                    .children(homes_for(current).into_iter().map(|index| {
                        HomeCard::new()
                            .key(index)
                            .index(index)
                            .is_saved(saved()[index])
                            .is_asked(asked()[index])
                            .on_save(save)
                            .on_visit(visit)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                    .when(current.is_some(), |parent| {
                        parent.child(
                            Button::new()
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_click({
                                    let refine = refine.clone();
                                    move |_| refine.set(None)
                                })
                                .child("Show all three"),
                        )
                    })
                    .children(REFINES.into_iter().filter_map(|(value, label)| {
                        (current != Some(value)).then(|| {
                            Button::new()
                                .key(value)
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let refine = refine.clone();
                                    move |_| refine.set(Some(value))
                                })
                                .child(label)
                        })
                    })),
            )
            .child(div().look(hint_look()).child(format!(
                "{} saved. {}.",
                marked(saved()),
                visits_line_of(marked(asked()))
            )))
    }
}

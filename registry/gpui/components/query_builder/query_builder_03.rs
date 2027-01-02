use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::parts::fields::{CUSTOMERS, Customer};

fn word_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .bg(theme().primary.opacity(0.1))
        .mx_0p5()
        .flex()
        .cursor_pointer()
        .items_center()
        .rounded(theme().radius_md)
        .px_1p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().primary.opacity(0.15)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("popup-open", |look| look.bg(theme().primary.opacity(0.2)))
}

fn sentence_look() -> Look {
    Look::new()
        .text_xl()
        .line_height(rems(2.5))
        .font_weight(FontWeight::MEDIUM)
        .sm(|look| look.text_2xl().line_height(rems(2.75)))
}

const ANY_TOWN: &str = "any town";

const TOWNS: [&str; 5] = [
    ANY_TOWN,
    "Harbor Row",
    "Mill Bridge",
    "Pinecrest",
    "Saltmarsh",
];

const ANY_PLAN: &str = "with or without a plan";

const PLANS: [&str; 4] = [
    ANY_PLAN,
    "on a weekly plan",
    "on a monthly plan",
    "without a plan",
];

const VISITS: [(&str, u32); 4] = [
    ("this week", 7),
    ("this month", 31),
    ("this season", 92),
    ("at any time", u32::MAX),
];

const ORDERS: [(&str, u32); 4] = [
    ("at least once", 1),
    ("more than 10 times", 11),
    ("more than 30 times", 31),
    ("more than 100 times", 101),
];

#[derive(Clone, Debug, PartialEq)]
struct Phrase {
    plan: &'static str,
    town: &'static str,
    orders: &'static str,
    visit: &'static str,
}

impl Phrase {
    fn new() -> Self {
        Self {
            plan: PLANS[1],
            town: ANY_TOWN,
            orders: ORDERS[2].0,
            visit: VISITS[0].0,
        }
    }

    fn widest() -> Self {
        Self {
            plan: ANY_PLAN,
            town: ANY_TOWN,
            orders: ORDERS[0].0,
            visit: VISITS[3].0,
        }
    }

    fn accepts(&self, customer: &Customer) -> bool {
        let has_town = self.town == ANY_TOWN || self.town == customer.town;
        let has_plan = self.plan == ANY_PLAN || self.plan == plan_words_of(customer.plan);
        let has_orders = customer.orders >= limit_in(&ORDERS, self.orders);
        let has_visit = customer.last_visit <= limit_in(&VISITS, self.visit);
        [has_town, has_plan, has_orders, has_visit]
            .into_iter()
            .all(|holds| holds)
    }

    fn matching(&self) -> Vec<Customer> {
        let customers = CUSTOMERS.into_iter();
        customers
            .filter(|customer| self.accepts(customer))
            .collect()
    }
}

fn plan_words_of(plan: &str) -> &'static str {
    match plan {
        "Weekly" => PLANS[1],
        "Monthly" => PLANS[2],
        _ => PLANS[3],
    }
}

fn limit_in(choices: &[(&str, u32)], words: &str) -> u32 {
    let mut choices = choices.iter();
    let found = choices.find(|(label, _)| *label == words);
    found.map(|(_, limit)| *limit).unwrap_or_default()
}

fn labels_of(choices: &[(&'static str, u32)]) -> Vec<&'static str> {
    choices.iter().map(|(label, _)| *label).collect()
}

fn known_word(words: &[&'static str], wanted: &str) -> &'static str {
    let mut candidates = words.iter();
    let found = candidates.find(|word| **word == wanted);
    found.copied().unwrap_or_default()
}

struct PhraseWord {
    key: Key,
    label: String,
    value: String,
    words: Vec<&'static str>,
    on_choose: EventHandler<&'static str>,
}

component!(PhraseWord);

impl PhraseWord {
    #[track_caller]
    pub fn new(words: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            words,
            on_choose: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_choose(mut self, on_choose: impl Fn(&'static str) + 'static) -> Self {
        self.on_choose = Callback::new(on_choose);
        self
    }
}

impl RenderOnce for PhraseWord {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            words,
            on_choose,
            ..
        } = self;

        let words = use_signal(window, cx, || words);
        let choose = {
            let words = words.clone();
            move |next: String| on_choose.call(known_word(&words.peek(), &next))
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(word_look())
                    .aria_label(format!("{label}: {}", value.clone()))
                    .child(value.clone()),
            )
            .child(
                DropdownMenuContent::new().child(
                    DropdownMenuRadioGroup::new()
                        .value(value.clone())
                        .on_value_change(choose)
                        .children(words.read().clone().into_iter().map(|word| {
                            DropdownMenuRadioItem::new()
                                .key(word)
                                .value(word)
                                .close_on_click(true)
                                .child(word)
                        })),
                ),
            )
    }
}

pub struct QueryBuilder03 {
    key: Key,
}

component!(QueryBuilder03);
ndekoui_gpui::default_new!(QueryBuilder03);

#[allow(dead_code)]
impl QueryBuilder03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for QueryBuilder03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phrase = use_signal(window, cx, Phrase::new);
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .gap_6(),
            )
            .role(Role::Region)
            .aria_label("Customers in a sentence")
            .child(
                div()
                    .look(sentence_look())
                    .child("Show me customers ")
                    .child(
                        PhraseWord::new(PLANS.to_vec())
                            .label("Plan".to_string())
                            .value(phrase.read().plan.to_string())
                            .on_choose({
                                let phrase = phrase.clone();
                                move |next: &'static str| phrase.write().plan = next
                            }),
                    )
                    .child(" from ")
                    .child(
                        PhraseWord::new(TOWNS.to_vec())
                            .label("Town".to_string())
                            .value(phrase.read().town.to_string())
                            .on_choose({
                                let phrase = phrase.clone();
                                move |next: &'static str| phrase.write().town = next
                            }),
                    )
                    .child(" who ordered ")
                    .child(
                        PhraseWord::new(labels_of(&ORDERS))
                            .label("Orders".to_string())
                            .value(phrase.read().orders.to_string())
                            .on_choose({
                                let phrase = phrase.clone();
                                move |next: &'static str| phrase.write().orders = next
                            }),
                    )
                    .child(" and came by ")
                    .child(
                        PhraseWord::new(labels_of(&VISITS))
                            .label("Last visit".to_string())
                            .value(phrase.read().visit.to_string())
                            .on_choose({
                                let phrase = phrase.clone();
                                move |next: &'static str| phrase.write().visit = next
                            }),
                    )
                    .child("."),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(count_of(phrase.read().matching().len(), "customer", None)),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(*phrase.read() == Phrase::widest())
                            .on_click({
                                let phrase = phrase.clone();
                                move |_| phrase.set(Phrase::widest())
                            })
                            .child("Show everyone"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .min_h_40()
                            .content_start()
                            .gap_2()
                            .sm(|look| look.grid_cols(2)),
                    )
                    .role(Role::List)
                    .aria_label("Matching customers")
                    .children(phrase.read().matching().into_iter().map(|customer| {
                        div()
                            .id(customer.name)
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .rounded(theme().radius_xl)
                                    .p_3()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))])
                                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
                                    .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
                                    .starting(|look| look.scale(0.98).opacity(0.0)),
                            )
                            .child(Avatar::new().look(Look::new().size_8()).seed(customer.name))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(customer.name),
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
                                            .child(customer.town),
                                    ),
                            )
                    }))
                    .when(phrase.read().matching().is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .py_10()
                                        .text_center()
                                        .text_size(px(13.0))
                                        .sm(|look| look.col_span(2)),
                                )
                                .child("Nobody fits this sentence. Change one of the words above."),
                        )
                    }),
            )
    }
}

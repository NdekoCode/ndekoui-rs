use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::spinner::Spinner;

use super::parts::controls::{RuleRow, card_look};
use super::parts::fields::{CUSTOMERS, Customer, Field, Rule};
use super::parts::query::{Query, ROOT};

const COUNT_MS: u64 = 500;

const SEGMENT_NAME: &str = "Autumn letter";

fn dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .block()
        .aspect_square()
        .rounded_full()
        .transition(Moves::COLORS, 300, Curve::Default)
        .when_data("in", |look| look.bg(theme().primary))
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Letter {
    Draft,
    Sending,
    Sent(usize),
}

fn first_query() -> Query {
    Query::of(vec![
        Rule::with(Field::LastVisit, "is under", "30"),
        Rule::with(Field::Spent, "is over", "400"),
    ])
}

fn share_text_of(count: usize) -> String {
    let share = count * 100 / CUSTOMERS.len();
    format!("{share}% of all customers")
}

fn towns_in(customers: &[Customer]) -> Vec<(&'static str, usize)> {
    let mut towns: Vec<(&'static str, usize)> = Vec::new();
    for customer in customers {
        let known = towns.iter_mut().find(|(town, _)| *town == customer.town);
        match known {
            Some((_, count)) => *count += 1,
            None => towns.push((customer.town, 1)),
        }
    }
    towns.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    towns
}

fn town_text_of(town: &(&'static str, usize)) -> String {
    let (name, count) = town;
    format!("{name} {count}")
}

fn is_in(customers: &[Customer], index: usize) -> bool {
    let name = CUSTOMERS[index].name;
    customers.iter().any(|customer| customer.name == name)
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn send_label_of(count: usize) -> String {
    format!("Send to {}", count_of(count, "customer", None))
}

pub struct QueryBuilder04 {
    key: Key,
}

component!(QueryBuilder04);
ndekoui_gpui::default_new!(QueryBuilder04);

#[allow(dead_code)]
impl QueryBuilder04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for QueryBuilder04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, first_query);
        let first_matching = first_query().matching();
        let counted = use_signal(window, cx, || first_matching);
        let is_counting = use_signal(window, cx, || false);
        let letter = use_signal(window, cx, || Letter::Draft);
        use_cleanup_effect(window, cx, {
            let counted = counted.clone();
            let is_counting = is_counting.clone();
            let query = query.clone();
            move || {
                let next = query.read().matching();
                if next == *counted.peek() {
                    is_counting.set(false);
                    return;
                }
                is_counting.set(true);
                let finish = {
                    let counted = counted.clone();
                    let is_counting = is_counting.clone();
                    move || {
                        counted.set(next);
                        is_counting.set(false);
                    }
                };
                let timer = start_timeout(finish, COUNT_MS);
                on_cleanup(move || timer.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let counted = counted.clone();
            let letter = letter.clone();
            move || {
                if *letter.read() != Letter::Sending {
                    return;
                }
                let finish = {
                    let counted = counted.clone();
                    let letter = letter.clone();
                    move || {
                        let count = counted.peek().len();
                        letter.set(Letter::Sent(count));
                    }
                };
                let timer = start_timeout(finish, COUNT_MS * 2);
                on_cleanup(move || timer.clear());
            }
        });
        let cannot_send = {
            let counted = counted.clone();
            let is_counting = is_counting.clone();
            let letter = letter.clone();
            let query = query.clone();
            move || {
                let is_busy = *is_counting.read() || *letter.read() == Letter::Sending;
                let is_wrong = !query.read().is_ready() || counted.read().is_empty();
                is_busy || is_wrong
            }
        };
        let sent_text = {
            let letter = letter.clone();
            move || match *letter.read() {
                Letter::Sent(count) => {
                    format!("The letter went to {}", count_of(count, "customer", None))
                }
                _ => String::new(),
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new().max_w(rems(48.0)).md(|look| look.flex_row()),
            ]))
            .role(Role::Region)
            .aria_label("Who gets the letter")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .p_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(SEGMENT_NAME),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Everyone who meets every rule gets the letter."),
                            ),
                    )
                    .children(
                        query
                            .read()
                            .children_of(ROOT)
                            .into_iter()
                            .map(|id| RuleRow::new(query).key(id).id(id)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_fit())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| query.write().add_rule(ROOT, Rule::new(Field::Town)))
                            .child(PlusIcon::new())
                            .child("Rule"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p_4()
                            .md(|look| look.hairline_l().w_64().flex_shrink_0().border_t_0()),
                    )
                    .role(Role::Complementary)
                    .aria_label("Size of the group")
                    .child(
                        div()
                            .look(Look::new().flex().items_end().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(rems(2.25))
                                            .line_height(rems(2.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(counted.read().len().to_string()),
                            )
                            .map(|parent| {
                                if *is_counting.read() {
                                    return parent.child(
                                        Spinner::new()
                                            .look(Look::new().mb_1p5().size_4())
                                            .label("Counting"),
                                    );
                                }
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .mb_1()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(share_text_of(counted.read().len())),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(12)
                                    .gap_1()
                                    .md(|look| look.grid_cols(6).gap_2()),
                            )
                            .data("aria-hidden", true)
                            .children((0..CUSTOMERS.len()).map(|index| {
                                div()
                                    .id(index)
                                    .look(dot_look())
                                    .data("in", present_if(is_in(&counted.read(), index)).is_some())
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_1())
                            .role(Role::List)
                            .aria_label("Towns")
                            .children(towns_in(&counted.read()).into_iter().map(|town| {
                                div()
                                    .id(town_text_of(&town))
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.05))
                                            .rounded_full()
                                            .px_2()
                                            .py_0p5()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(town_text_of(&town))
                            }))
                            .when(counted.read().is_empty(), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Nobody meets every rule. Remove one to go on."),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_auto().flex().flex_col().gap_2())
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .disabled(cannot_send())
                                    .on_click({
                                        let letter = letter.clone();
                                        move |_| letter.set(Letter::Sending)
                                    })
                                    .when(*letter.read() == Letter::Sending, |parent| {
                                        parent.child(
                                            Spinner::new()
                                                .look(Look::new().size_4())
                                                .label("Sending"),
                                        )
                                    })
                                    .child(send_label_of(counted.read().len())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .min_h_4()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .role(Role::Status)
                                    .child(sent_text()),
                            ),
                    ),
            )
    }
}

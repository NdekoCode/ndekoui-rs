use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::payment::parts::money::{
    cents_of, money_of_cents, money_text_of, number_from,
};
use crate::components::payment::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::status_orb::StatusOrbTone;

const SEND_MS: u64 = 1100;

const TOTAL_CENTS: i64 = 18_640;

const PEOPLE: [&str; 4] = ["You", "Ines Varga", "Tomas Lindqvist", "Mara Oduya"];

fn row_look() -> Look {
    Look::new().flex().items_center().gap_3().py_1p5()
}

type Joined = [bool; 4];

type Custom = [String; 4];

fn joined_count(joined: Joined) -> usize {
    joined.into_iter().filter(|is_in| *is_in).count()
}

fn equal_share_of(joined: Joined, index: usize) -> i64 {
    if !joined[index] {
        return 0;
    }
    let count = joined_count(joined) as i64;
    let base = TOTAL_CENTS / count;
    let left_over = TOTAL_CENTS % count;
    let place = joined[..index].iter().filter(|is_in| **is_in).count() as i64;
    let extra = i64::from(place < left_over);
    base + extra
}

fn share_of(is_custom: bool, joined: Joined, custom: &Custom, index: usize) -> i64 {
    if !joined[index] {
        return 0;
    }
    if is_custom {
        return cents_of(number_from(&custom[index]));
    }
    equal_share_of(joined, index)
}

fn left_of(is_custom: bool, joined: Joined, custom: &Custom) -> i64 {
    let shared: i64 = (0..PEOPLE.len())
        .map(|index| share_of(is_custom, joined, custom, index))
        .sum();
    TOTAL_CENTS - shared
}

fn equal_texts(joined: Joined) -> Custom {
    std::array::from_fn(|index| {
        let share = equal_share_of(joined, index);
        let value = share as f64 / 100.0;
        format!("{value:.2}")
    })
}

fn left_words_of(left: i64) -> String {
    if left == 0 {
        return "Everything is covered.".to_string();
    }
    let amount = money_of_cents(left.abs());
    if left > 0 {
        return format!("{amount} is still not covered.");
    }
    format!("That is {amount} too much.")
}

fn left_ink_of(left: i64) -> Look {
    if left == 0 {
        return Look::new().text_color(theme().success_foreground);
    }
    Look::new().text_color(theme().warning_foreground)
}

fn asked_count(joined: Joined) -> usize {
    let mine = usize::from(joined[0]);
    joined_count(joined) - mine
}

fn ask_label_of(joined: Joined) -> String {
    let count = asked_count(joined);
    if count == 0 {
        return "Choose who pays with you".to_string();
    }
    let people = count_of(count, "person", Some("people"));
    format!("Ask {people}")
}

fn with_joined(joined: Joined, index: usize, is_in: bool) -> Joined {
    let mut next = joined;
    next[index] = is_in;
    if joined_count(next) == 0 {
        return joined;
    }
    next
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("equal", "Equal parts"),
        Segment::new("custom", "Own amounts"),
    ]
}

pub struct Payment04 {
    key: Key,
}

component!(Payment04);
ndekoui_gpui::default_new!(Payment04);

#[allow(dead_code)]
impl Payment04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || "equal".to_string());
        let joined = use_signal(window, cx, || [true, true, true, false]);
        let custom = use_signal(window, cx, Custom::default);
        let is_sending = use_signal(window, cx, || false);
        let is_sent = use_signal(window, cx, || false);
        let is_custom = mode() == "custom";
        let left = left_of(is_custom, joined(), &custom());
        let is_ready = left == 0 && asked_count(joined()) > 0;

        use_work(window, cx, is_sending, SEND_MS, {
            let is_sent = is_sent.clone();
            move || is_sent.set(true)
        });

        if is_sent() {
            return Panel::new()
                .title("Split the bill")
                .child(
                    Outcome::new(StatusOrbTone::Success)
                        .title("Requests sent")
                        .text("You will see each payment here as soon as it lands.")
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| is_sent.set(false))
                                .child("Change the split"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Split the bill")
            .hint("Dinner at The Copper Pot")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(money_of_cents(TOTAL_CENTS)),
                    )
                    .child(
                        Segments::new()
                            .value(mode())
                            .segments(segments())
                            .label("How to split")
                            .on_value_change({
                                let custom = custom.clone();
                                let joined = joined.clone();
                                move |next: String| {
                                    custom.set(equal_texts(joined()));
                                    mode.set(next);
                                }
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(PEOPLE.into_iter().enumerate().map(|(index, name)| {
                        div()
                            .id(name)
                            .look(row_look())
                            .child(
                                Checkbox::new()
                                    .aria_label(format!("Include {name}"))
                                    .checked(joined()[index])
                                    .on_checked_change({
                                        let custom = custom.clone();
                                        let index = index.clone();
                                        let joined = joined.clone();
                                        move |next: bool| {
                                            let changed = with_joined(joined(), index, next);
                                            joined.set(changed);
                                            custom.set(equal_texts(changed));
                                        }
                                    }),
                            )
                            .child(Avatar::new().look(Look::new().size_7()).seed(name))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                            .map(|parent| {
                                if is_custom && joined()[index] {
                                    return parent.child(
                                        Input::new()
                                            .look(Look::new().w_24().text_right().tabular())
                                            .aria_label(format!("Amount for {name}"))
                                            .value(custom()[index].clone())
                                            .on_value_change({
                                                let custom = custom.clone();
                                                move |typed: String| {
                                                    let text = money_text_of(&typed);
                                                    custom.write()[index] = text;
                                                }
                                            }),
                                    );
                                }
                                parent.child(
                                    div().look(Look::new().text_size(px(13.0)).tabular()).child(
                                        money_of_cents(share_of(
                                            is_custom,
                                            joined(),
                                            &custom(),
                                            index,
                                        )),
                                    ),
                                )
                            })
                    })),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().text_xs().line_height(rems(1.0)).tabular(),
                        left_ink_of(left),
                    ]))
                    .child(left_words_of(left)),
            )
            .child(
                MorphButton::new()
                    .look(Look::new().w_full())
                    .state(morph_state_of(is_sending()))
                    .labels(MorphLabels::new(
                        ask_label_of(joined()),
                        "Sending the requests",
                        "Sent",
                    ))
                    .size(ButtonSize::Lg)
                    .disabled(!is_ready)
                    .on_click(move |_| is_sending.set(true)),
            )
            .into_any_element()
    }
}

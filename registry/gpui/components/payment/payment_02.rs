use gpui::Role;
use ndekoui_gpui::date::{CalendarDate, use_today};
use ndekoui_gpui::icons::{CircleCheckIcon, CircleDashedIcon, CircleXIcon};
use ndekoui_gpui::payment_card::{CardType, card_number_error, expiry_date_error};
use ndekoui_gpui::prelude::*;

use crate::components::payment::parts::card::{CardMark, card_of, expiry_after, number_after};
use crate::components::payment::parts::panel::Panel;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const BRANDS: [CardType; 3] = [
    CardType::Visa,
    CardType::Mastercard,
    CardType::AmericanExpress,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    Waiting,
    Passed,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
struct CheckLine {
    state: Check,
    text: String,
}

#[derive(Clone)]
struct Example {
    label: &'static str,
    number: &'static str,
    expiry: &'static str,
}

const EXAMPLES: [Example; 3] = [
    Example {
        label: "Good card",
        number: "4242 4242 4242 4242",
        expiry: "11 / 31",
    },
    Example {
        label: "Typing mistake",
        number: "4242 4242 4242 4241",
        expiry: "11 / 31",
    },
    Example {
        label: "Expired card",
        number: "5555 5555 5555 4444",
        expiry: "03 / 21",
    },
];

fn is_accepted(card: Option<CardType>) -> bool {
    card.is_some_and(|card| BRANDS.contains(&card))
}

fn brand_line_of(number: &str) -> CheckLine {
    if number.is_empty() {
        return CheckLine {
            state: Check::Waiting,
            text: "Card brand".to_string(),
        };
    }
    let card = card_of(number);
    let Some(card) = card.filter(|card| is_accepted(Some(*card))) else {
        return CheckLine {
            state: Check::Failed,
            text: "This brand is not accepted here".to_string(),
        };
    };
    CheckLine {
        state: Check::Passed,
        text: format!("{} is accepted", card.display_name()),
    }
}

fn line_of(is_empty: bool, error: Option<&'static str>, idle: &str, good: &str) -> CheckLine {
    if is_empty {
        return CheckLine {
            state: Check::Waiting,
            text: idle.to_string(),
        };
    }
    if let Some(error) = error {
        return CheckLine {
            state: Check::Failed,
            text: error.to_string(),
        };
    }
    CheckLine {
        state: Check::Passed,
        text: good.to_string(),
    }
}

fn lines_of(number: &str, expiry: &str, today: Option<CalendarDate>) -> [CheckLine; 3] {
    let number_error = card_number_error(number);
    let expiry_error = today.and_then(|today| expiry_date_error(expiry, today));
    [
        brand_line_of(number),
        line_of(
            number.is_empty(),
            number_error,
            "Number without a typing mistake",
            "The number is complete",
        ),
        line_of(
            expiry.is_empty(),
            expiry_error,
            "Date in the future",
            "The card is still valid",
        ),
    ]
}

fn check_ink_of(state: Check) -> Look {
    match state {
        Check::Waiting => Look::new().text_color(theme().muted_foreground),
        Check::Passed => Look::new().text_color(theme().success_foreground),
        Check::Failed => Look::new().text_color(theme().destructive_ink),
    }
}

fn brand_look_of(card: Option<CardType>, brand: CardType) -> Look {
    let is_other = card.is_some_and(|card| card != brand);
    if is_other {
        return Look::new()
            .opacity(0.25)
            .transition(Moves::OPACITY, 200, Curve::Default);
    }
    Look::new().transition(Moves::OPACITY, 200, Curve::Default)
}

fn line_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn check_icon(state: Check) -> AnyElement {
    match state {
        Check::Waiting => CircleDashedIcon::new().into_any_element(),
        Check::Passed => CircleCheckIcon::new().into_any_element(),
        Check::Failed => CircleXIcon::new().into_any_element(),
    }
}

pub struct Payment02 {
    key: Key,
}

component!(Payment02);
ndekoui_gpui::default_new!(Payment02);

#[allow(dead_code)]
impl Payment02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let number = use_signal(window, cx, String::new);
        let expiry = use_signal(window, cx, String::new);
        let today = use_today(window, cx);
        let card = card_of(&number());
        let lines = lines_of(&number(), &expiry(), today());

        Panel::new()
            .title("Card check")
            .hint("Each rule is checked while you type.")
            .action(
                div()
                    .look(Look::new().flex().gap_1p5())
                    .children(BRANDS.into_iter().map(|brand| {
                        CardMark::new(brand)
                            .key(brand.display_name())
                            .look(brand_look_of(card, brand))
                    }))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Fr(1.0), Track::Rem(6.0)])
                            .gap_3()
                            .sm(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(7.0)])),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_1p5())
                            .child(FieldLabel::new().child("Card number"))
                            .child(
                                Input::new()
                                    .look(Look::new().tabular())
                                    .placeholder("1234 1234 1234 1234")
                                    .value(number())
                                    .on_value_change({
                                        let number = number.clone();
                                        move |typed: String| number.set(number_after(&typed))
                                    }),
                            ),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_1p5())
                            .child(FieldLabel::new().child("Expiry"))
                            .child(
                                Input::new()
                                    .look(Look::new().tabular())
                                    .placeholder("MM / YY")
                                    .value(expiry())
                                    .on_value_change({
                                        let expiry = expiry.clone();
                                        move |typed: String| {
                                            let next = expiry_after(&typed, &expiry());
                                            expiry.set(next);
                                        }
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .role(Role::List)
                    .children(lines.into_iter().enumerate().map(|(index, line)| {
                        div()
                            .id(index)
                            .look(cn([line_look(), check_ink_of(line.state)]))
                            .child(check_icon(line.state))
                            .child(line.text.clone())
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mr_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Try"),
                    )
                    .children(EXAMPLES.into_iter().map(|example| {
                        Button::new()
                            .key(example.label)
                            .look(Look::new().rounded(theme().radius_md))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let example = example.clone();
                                let expiry = expiry.clone();
                                let number = number.clone();
                                move |_| {
                                    number.set(example.number.to_string());
                                    expiry.set(example.expiry.to_string());
                                }
                            })
                            .child(example.label)
                    })),
            )
    }
}

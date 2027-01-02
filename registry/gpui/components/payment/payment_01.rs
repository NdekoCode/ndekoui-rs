use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::date::{CalendarDate, use_today};
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::payment_card::{card_number_error, expiry_date_error, without_whitespace};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::payment::parts::card::{
    CardGlyph, CardMark, EXAMPLE_CARD, card_of, code_after, code_error_of, expiry_after,
    number_after,
};
use crate::components::payment::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::status_orb::StatusOrbTone;

const SAVE_MS: u64 = 1200;

const FLIP: Transition = Transition::tween(0.5, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const HALF_TURN_DEG: f64 = 180.0;

const EDGE_ON_DEG: f64 = 90.0;

fn face_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_5()
        .inset_ring(px(1.0), white().opacity(0.1))
}

fn card_look() -> Look {
    Look::new().relative().aspect_ratio(1.586).w_full()
}

#[derive(Clone, Debug, PartialEq)]
struct Errors {
    number: Option<String>,
    name: Option<String>,
    expiry: Option<String>,
    code: Option<String>,
}

impl Errors {
    fn is_clear(&self) -> bool {
        let is_card_clear = self.number.is_none() && self.name.is_none();
        let is_rest_clear = self.expiry.is_none() && self.code.is_none();
        is_card_clear && is_rest_clear
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Draft {
    number: String,
    name: String,
    expiry: String,
    code: String,
}

fn errors_of(draft: &Draft, today: Option<CalendarDate>) -> Errors {
    let is_nameless = draft.name.trim().is_empty();
    let expiry_error = today.and_then(|today| expiry_date_error(&draft.expiry, today));
    Errors {
        number: card_number_error(&draft.number).map(str::to_string),
        name: is_nameless.then(|| "Enter the name on the card".to_string()),
        expiry: expiry_error.map(str::to_string),
        code: code_error_of(&draft.code, &draft.number),
    }
}

fn shown_error(error: Option<String>, has_tried: bool) -> Option<String> {
    error.filter(|_| has_tried)
}

fn padded_number_of(number: &str) -> String {
    let mut shown: Vec<char> = "•••• •••• •••• ••••".chars().collect();
    for (index, character) in number.chars().enumerate() {
        if index < shown.len() {
            shown[index] = character;
            continue;
        }
        shown.push(character);
    }
    shown.into_iter().collect()
}

fn text_or(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    trimmed.to_string()
}

/// How far the card is turned around its height, in degrees.
#[track_caller]
fn use_turn(window: &mut Window, cx: &mut App, is_turned: bool) -> f64 {
    let is_still = prefers_reduced_motion(cx);
    let motion = if is_still { Transition::Instant } else { FLIP };
    let target = if is_turned { HALF_TURN_DEG } else { 0.0 };
    use_moving_value(window, cx, target, &motion, 0.0)
}

fn ending_of(number: &str) -> String {
    let digits = without_whitespace(number);
    let skipped = digits.chars().count().saturating_sub(4);
    digits.chars().skip(skipped).collect()
}

fn front_face(draft: &Draft) -> Boxed {
    let number = padded_number_of(&draft.number);
    let name = text_or(&draft.name, "Name on card");
    let expiry = text_or(&draft.expiry, "MM / YY");
    div()
        .look(face_look())
        .child(
            div()
                .look(Look::new().flex().items_start().justify_between())
                .child(
                    div().look(
                        Look::new()
                            .h_7()
                            .w_9()
                            .rounded(theme().radius_md)
                            .bg(white().opacity(0.25))
                            .inset_ring(px(1.0), white().opacity(0.2)),
                    ),
                )
                .when_some(card_of(&draft.number), |parent, card| {
                    parent.child(CardMark::new(card).look(Look::new().h_6().w_9()))
                }),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .mt_auto()
                        .font_family(MONO)
                        .text_base()
                        .line_height(rems(1.5))
                        .whitespace_nowrap()
                        .tabular()
                        .sm(|look| look.text_lg().line_height(rems(1.75))),
                )
                .child(number),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .mt_3()
                        .flex()
                        .items_end()
                        .justify_between()
                        .gap_4()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(div().look(Look::new().min_w_0().truncate()).child(name))
                .child(
                    div()
                        .look(Look::new().flex_shrink_0().tabular())
                        .child(expiry),
                ),
        )
}

fn back_face(draft: &Draft) -> Boxed {
    let code = text_or(&draft.code, "•••");
    div()
        .look(cn([face_look(), Look::new().px_0()]))
        .child(div().look(Look::new().h_9().w_full().bg(black().opacity(0.4))))
        .child(
            div()
                .look(
                    Look::new()
                        .mt_4()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap_3()
                        .px_5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(div().look(Look::new().opacity(0.8)).child("Security code"))
                .child(
                    div()
                        .look(
                            Look::new()
                                .rounded(theme().radius_md)
                                .bg(white())
                                .px_2p5()
                                .py_1()
                                .font_family(MONO)
                                .text_color(black())
                                .tabular(),
                        )
                        .child(code),
                ),
        )
}

struct CardPreview {
    key: Key,
    draft: Draft,
    is_turned: bool,
}

component!(CardPreview);

impl CardPreview {
    #[track_caller]
    pub fn new(draft: Draft) -> Self {
        Self {
            key: Key::here(),
            draft,
            is_turned: false,
        }
    }

    pub fn is_turned(mut self, is_turned: bool) -> Self {
        self.is_turned = is_turned;
        self
    }
}

impl RenderOnce for CardPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            draft, is_turned, ..
        } = self;

        let turn = use_turn(window, cx, is_turned);
        let is_back = turn > EDGE_ON_DEG;
        // Edge on, the card is a line: each side is as wide as its angle leaves it.
        let width = turn.to_radians().cos().abs();
        let face = if is_back {
            back_face(&draft)
        } else {
            front_face(&draft)
        };
        div()
            .look(Look::new().mx_auto().w_full().max_w_80())
            .child(div().look(card_look().scale_x(width as f32)).child(face))
    }
}

pub struct Payment01 {
    key: Key,
}

component!(Payment01);
ndekoui_gpui::default_new!(Payment01);

#[allow(dead_code)]
impl Payment01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, Draft::default);
        let is_turned = use_signal(window, cx, || false);
        let has_tried = use_signal(window, cx, || false);
        let is_saving = use_signal(window, cx, || false);
        let is_saved = use_signal(window, cx, || false);
        let today = use_today(window, cx);
        let current = draft();
        let errors = errors_of(&current, today());
        let number_error = shown_error(errors.number, has_tried());
        let name_error = shown_error(errors.name, has_tried());
        let expiry_error = shown_error(errors.expiry, has_tried());
        let code_error = shown_error(errors.code, has_tried());
        let card = card_of(&current.number);

        use_work(window, cx, is_saving, SAVE_MS, {
            let is_saved = is_saved.clone();
            move || is_saved.set(true)
        });

        let submit = {
            let draft = draft.clone();
            let has_tried = has_tried.clone();
            let is_saving = is_saving.clone();
            move |_: FormEvent| {
                prevent_default();
                has_tried.set(true);
                let errors = errors_of(&draft(), today());
                if errors.is_clear() {
                    is_saving.set(true);
                }
            }
        };
        let restart = {
            let draft = draft.clone();
            let is_saved = is_saved.clone();
            move |_| {
                draft.set(Draft::default());
                has_tried.set(false);
                is_saved.set(false);
            }
        };

        if is_saved() {
            return Panel::new()
                .title("Add a card")
                .child(
                    Outcome::new(StatusOrbTone::Success)
                        .title("Card added")
                        .text(format!(
                            "The card ending in {} is ready to use.",
                            ending_of(&current.number)
                        ))
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(restart)
                                .child("Add another card"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Add a card")
            .hint(format!("Try {EXAMPLE_CARD}, any future date and any code."))
            .child(CardPreview::new(current.clone()).is_turned(is_turned()))
            .child(control::form(
                submit,
                div()
                    .look(Look::new().flex().flex_col().gap_3p5())
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(number_error.is_some())
                            .child(
                                FieldLabel::new()
                                    .look(Look::new().mb_1p5())
                                    .child("Card number"),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative())
                                    .child(
                                        Input::new()
                                            .look(Look::new().pr_10().tabular())
                                            .placeholder("1234 1234 1234 1234")
                                            .value(current.number.clone())
                                            .on_value_change({
                                                let draft = draft.clone();
                                                move |typed: String| {
                                                    let number = number_after(&typed);
                                                    draft.write().number = number;
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .pointer_events_none()
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .right_3()
                                                    .flex()
                                                    .items_center(),
                                            )
                                            .child(
                                                CardGlyph::new().when_some(card, |parent, card| {
                                                    parent.card(card)
                                                }),
                                            ),
                                    ),
                            )
                            .child(ErrorPresence::new().error(number_error)),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(name_error.is_some())
                            .child(
                                FieldLabel::new()
                                    .look(Look::new().mb_1p5())
                                    .child("Name on card"),
                            )
                            .child(
                                Input::new()
                                    .placeholder("Ines Varga")
                                    .value(current.name.clone())
                                    .on_value_change({
                                        let draft = draft.clone();
                                        move |typed: String| draft.write().name = typed
                                    }),
                            )
                            .child(ErrorPresence::new().error(name_error)),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(2).items_start().gap_3())
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(expiry_error.is_some())
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Expiry date"),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().tabular())
                                            .placeholder("MM / YY")
                                            .value(current.expiry.clone())
                                            .on_value_change({
                                                let draft = draft.clone();
                                                move |typed: String| {
                                                    let expiry =
                                                        expiry_after(&typed, &draft().expiry);
                                                    draft.write().expiry = expiry;
                                                }
                                            }),
                                    )
                                    .child(ErrorPresence::new().error(expiry_error)),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(code_error.is_some())
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Security code"),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().tabular())
                                            .placeholder("123")
                                            .value(current.code.clone())
                                            .on_focus({
                                                let is_turned = is_turned.clone();
                                                move |_| is_turned.set(true)
                                            })
                                            .on_blur(move |_| is_turned.set(false))
                                            .on_value_change(move |typed: String| {
                                                let code = code_after(&typed, &draft().number);
                                                draft.write().code = code;
                                            }),
                                    )
                                    .child(ErrorPresence::new().error(code_error)),
                            ),
                    )
                    .child(
                        MorphButton::new()
                            .look(Look::new().w_full())
                            .r#type("submit")
                            .state(morph_state_of(is_saving()))
                            .labels(MorphLabels::new(
                                "Add card",
                                "Checking the card",
                                "Card added",
                            ))
                            .size(ButtonSize::Lg),
                    ),
            ))
            .into_any_element()
    }
}

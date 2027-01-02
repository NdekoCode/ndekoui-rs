use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::mesh::mesh_of;
use crate::components::lib::words::count_of;
use crate::components::payment::parts::money::money_of_cents;
use crate::components::payment::parts::panel::{
    Callout, CalloutTone, Outcome, inset_look, morph_state_of, surface_look, use_work,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::status_orb::StatusOrbTone;

const PAY_MS: u64 = 1500;

const TICKET_CENTS: i64 = 4_800;

const MOST_SEATS: i64 = 6;

fn frame_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .min_h(rems(34.0))
        .w_full()
        .max_w_96()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
}

fn art_look() -> Look {
    Look::new()
        .using(|look, vars| look.mesh_fill(vars.color_or("mesh", theme().primary)))
        .block()
        .h_40()
        .w_full()
        .flex_shrink_0()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Ready,
    Refused,
    Paid,
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("card", "Card"),
        Segment::new("bank", "Bank"),
        Segment::new("credit", "Credit"),
    ]
}

fn method_name_of(method: &str) -> &'static str {
    match method {
        "bank" => "Alderbank, ends in 0871",
        "credit" => "Harbor credit, $20.00 left",
        _ => "Visa, ends in 4242",
    }
}

fn method_note_of(method: &str) -> &'static str {
    match method {
        "bank" => "Taken from your account in 2 days",
        "credit" => "Your credit does not cover this order",
        _ => "Taken right away",
    }
}

fn stage_after(method: &str) -> Stage {
    if method == "credit" {
        return Stage::Refused;
    }
    Stage::Paid
}

fn seats_words_of(seats: i64) -> String {
    let count = usize::try_from(seats).unwrap_or(1);
    count_of(count, "seat", None)
}

const TOUR: &str = "harbor kayak tour";

fn art_style() -> Look {
    mesh_of(TOUR).look()
}

pub struct Payment05 {
    key: Key,
}

component!(Payment05);
ndekoui_gpui::default_new!(Payment05);

#[allow(dead_code)]
impl Payment05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let seats = use_signal(window, cx, || 2_i64);
        let method = use_signal(window, cx, || "card".to_string());
        let stage = use_signal(window, cx, || Stage::Ready);
        let is_paying = use_signal(window, cx, || false);
        let title_id = use_id(window, cx);
        let total = money_of_cents(TICKET_CENTS * seats());
        let is_paid = stage() == Stage::Paid;

        use_work(window, cx, is_paying, PAY_MS, {
            let method = method.clone();
            let stage = stage.clone();
            move || stage.set(stage_after(&method()))
        });

        let close = {
            let is_open = is_open.clone();
            let is_paying = is_paying.clone();
            let stage = stage.clone();
            move || {
                is_open.set(false);
                is_paying.set(false);
                if stage() == Stage::Refused {
                    stage.set(Stage::Ready);
                }
            }
        };

        div()
            .look(cn([surface_look(), frame_look()]))
            .child(
                html::tag()
                    .look(cn([art_look(), art_style()]))
                    .data("aria-hidden", true)
                    .data("slot=mesh-tile", true),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_1().flex_col().gap_4().p_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child("Kayak tour of the old harbor"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        "Saturday at 9:00, two hours on calm water with a guide.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new().flex().items_center().justify_between().gap_3(),
                            )
                            .child(
                                div().look(Look::new().text_size(px(13.0))).child("Seats"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        Button::new()
                                            .look(Look::new().rounded(theme().radius_md))
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("One seat less")
                                            .disabled(seats() <= 1 || is_paid)
                                            .on_click({
                                                let seats = seats.clone();
                                                move |_| *seats.write() -= 1
                                            })
                                            .child(MinusIcon::new().look(Look::new().size_3p5())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .w_5()
                                                    .text_center()
                                                    .text_size(px(13.0))
                                                    .tabular(),
                                            )
                                            .child(seats.to_string()),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().rounded(theme().radius_md))
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("One seat more")
                                            .disabled(seats() >= MOST_SEATS || is_paid)
                                            .on_click({
                                                let seats = seats.clone();
                                                move |_| *seats.write() += 1
                                            })
                                            .child(PlusIcon::new().look(Look::new().size_3p5())),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_auto()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(total.clone()),
                            )
                            .map(|parent| {
                                if is_paid {
                                    return parent
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Lg)
                                                .on_click(move |_| is_open.set(true))
                                                .child(CheckIcon::new())
                                                .child("See the receipt"),
                                        );
                                }
                                parent
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Lg)
                                            .on_click({
                                                let is_open = is_open.clone();
                                                move |_| is_open.set(true)
                                            })
                                            .child("Book now"),
                                    )
                            }),
                    ),
            )
            .child(
                InlineSheet::new()
                    .side(InlineSheetSide::Bottom)
                    .is_open(is_open())
                    .on_close({
                        let close = close.clone();
                        move |_| close()
                    })
                    .labelled_by(title_id.clone())
                    .close_label("Close the payment")
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4().p_5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Pay Harbor Tours"),
                            )
                            .map(|parent| {
                                if is_paid {
                                    return parent
                                        .child(
                                            Outcome::new(StatusOrbTone::Success)
                                                .title("Your seats are booked")
                                                .text(
                                                    format!(
                                                        "{}, {total}. The receipt is in your inbox.",
                                                        seats_words_of(seats())
                                                    ),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Outline)
                                                        .on_click(move |_| {
                                                            close();
                                                            stage.set(Stage::Ready);
                                                        })
                                                        .child("Book again"),
                                                ),
                                        );
                                }
                                parent
                                    .child(
                                        Segments::new()
                                            .look(Look::new().w_full())
                                            .value(method())
                                            .segments(segments())
                                            .label("Pay with")
                                            .item_look(Look::new().flex_1())
                                            .on_value_change({
                                                let is_paying = is_paying.clone();
                                                let method = method.clone();
                                                let stage = stage.clone();
                                                move |next: String| {
                                                    if is_paying() {
                                                        return;
                                                    }
                                                    stage.set(Stage::Ready);
                                                    method.set(next);
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_col()
                                                    .items_center()
                                                    .gap_0p5()
                                                    .py_2(),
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
                                                    .child(total.clone()),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(seats_words_of(seats())),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(inset_look())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(method_name_of(&method())),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(method_note_of(&method())),
                                            ),
                                    )
                                    .child(
                                        Fold::new()
                                            .open(stage() == Stage::Refused)
                                            .child(
                                                div()
                                                    .look(Look::new())
                                                    .role(Role::Alert)
                                                    .child(
                                                        Callout::new()
                                                            .tone(CalloutTone::Danger)
                                                            .child(
                                                                "The payment was refused and nothing was taken. Choose another way to pay.",
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        MorphButton::new()
                                            .look(Look::new().w_full())
                                            .state(morph_state_of(is_paying()))
                                            .labels(
                                                MorphLabels::new(format!("Pay {total}"), "Paying", "Paid"),
                                            )
                                            .size(ButtonSize::Lg)
                                            .on_click(move |_| {
                                                stage.set(Stage::Ready);
                                                is_paying.set(true);
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_center()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Free to cancel until the day before."),
                                    )
                            }),
                    ),
            )
    }
}

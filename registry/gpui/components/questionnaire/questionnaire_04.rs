use gpui::Role;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;
use crate::components::ui::sortable::Sortable;

use super::parts::looks::card_look;

const WISHES: [&str; 5] = [
    "Open on Mondays",
    "Smaller loaves",
    "A coffee counter",
    "Order from your phone",
    "Bread for the dog",
];

const KEPT: usize = 3;

const PLACES: [&str; 5] = ["First", "Second", "Third", "", ""];

fn first_wishes() -> Vec<&'static str> {
    WISHES.to_vec()
}

fn place_in(wishes: &[&'static str], wish: &str) -> usize {
    let mut places = wishes.iter();
    let found = places.position(|kept| *kept == wish);
    found.unwrap_or_default()
}

fn place_look_of(place: usize) -> Look {
    if place < KEPT {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
}

fn text_look_of(place: usize) -> Look {
    if place < KEPT {
        return Look::new().font_weight(FontWeight::MEDIUM);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn number_of(place: usize) -> String {
    (place + 1).to_string()
}

fn summary_of(wishes: &[&'static str]) -> String {
    let top = &wishes[..KEPT];
    format!("Your top three: {}.", top.join(", "))
}

fn number_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn wish_row(wish: &'static str, wishes: Signal<Vec<&'static str>>) -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .h_11()
                .min_w_0()
                .flex_1()
                .items_center()
                .gap_3()
                .pr_3(),
        )
        .child(
            div()
                .look(cn([
                    number_look(),
                    place_look_of(place_in(&wishes.read(), wish)),
                ]))
                .child(number_of(place_in(&wishes.read(), wish))),
        )
        .child(
            div()
                .look(cn([
                    Look::new()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_size(px(13.0)),
                    text_look_of(place_in(&wishes.read(), wish)),
                ]))
                .child(wish),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(PLACES[place_in(&wishes.read(), wish)]),
        )
        .into_any_element()
}

pub struct Questionnaire04 {
    key: Key,
}

component!(Questionnaire04);
ndekoui_gpui::default_new!(Questionnaire04);

#[allow(dead_code)]
impl Questionnaire04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Questionnaire04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wishes = use_signal(window, cx, first_wishes);
        let is_sent = use_signal(window, cx, || false);
        let reorder = {
            let is_sent = is_sent.clone();
            let wishes = wishes.clone();
            move |next: Vec<&'static str>| {
                wishes.set(next);
                is_sent.set(false);
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(28.0)).gap_4().p_5()]))
            .role(Role::Region)
            .aria_label("Put the wishes in order")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("What should we do first?"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(
                                "Drag the lines, or focus a handle and use the arrow keys. Only the first three count.",
                            ),
                    ),
            )
            .child(
                Sortable::new()
                    .items(wishes())
                    .aria_label("Wishes in order")
                    .has_handle(true)
                    .on_reorder(move |next: Vec<&'static str>| reorder(next))
                    .get_key(move |wish: &'static str| wish.to_string())
                    .get_label(move |wish: &'static str| wish.to_string())
                    .render_item({
                        let wishes = wishes.clone();
                        move |wish: &'static str| wish_row(wish, wishes)
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Status)
                            .child(summary_of(&wishes.read())),
                    )
                    .map(|parent| {
                        if *is_sent.read() {
                            return parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().success_foreground)
                                                .flex()
                                                .h_9()
                                                .items_center()
                                                .gap_1p5()
                                                .text_size(px(13.0)),
                                        )
                                        .child(CheckIcon::new().look(Look::new().size_4()))
                                        .child("Sent"),
                                );
                        }
                        parent
                            .child(
                                Button::new()
                                    .on_click(move |_| is_sent.set(true))
                                    .child("Send my order"),
                            )
                    }),
            )
    }
}

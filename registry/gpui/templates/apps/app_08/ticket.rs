use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::looks::panel_title_look;
use super::model::{Desk, OrderKind, Side};

const SHARES_OF_MOST: [i64; 4] = [25, 50, 75, 100];

fn side_segments() -> Vec<Segment> {
    vec![
        Segment::new(Side::Buy.id(), Side::Buy.label()),
        Segment::new(Side::Sell.id(), Side::Sell.label()),
    ]
}

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new(OrderKind::Market.id(), "Market"),
        Segment::new(OrderKind::Limit.id(), "Limit"),
    ]
}

pub struct Ticket {
    key: Key,
    desk: Signal<Desk>,
}

roots!(Ticket);

#[allow(dead_code)]
impl Ticket {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderRoots for Ticket {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { desk, .. } = self;

        let desk = desk;
        let side = desk.read().side;
        let kind = desk.read().kind;
        let shares = desk.read().shares.clone();
        let shares_error = desk.read().shares_error.clone();
        let limit = desk.read().limit.clone();
        let limit_error = desk.read().limit_error.clone();
        let hint = desk.read().ticket_hint();
        let estimate = desk.read().estimate();
        let submit_label = desk.read().submit_label();
        let submit = {
            let desk = desk.clone();
            move |_: FormEvent| {
                prevent_default();
                desk.write().submit();
            }
        };
        Roots::new()
            .child(div().look(panel_title_look()).child("Order ticket"))
            .child(control::form(
                submit,
                div()
                    .look(Look::new().flex().flex_col().gap_3().px_3().pb_3())
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(2).gap_2())
                            .child(
                                Segments::new()
                                    .look(Look::new().w_full())
                                    .label("Side")
                                    .value(side.id())
                                    .segments(side_segments())
                                    .on_value_change({
                                        let desk = desk.clone();
                                        move |id: String| desk.write().change_side(&id)
                                    })
                                    .item_look(Look::new().flex_1()),
                            )
                            .child(
                                Segments::new()
                                    .look(Look::new().w_full())
                                    .label("Order type")
                                    .value(kind.id())
                                    .segments(kind_segments())
                                    .on_value_change({
                                        let desk = desk.clone();
                                        move |id: String| desk.write().change_kind(&id)
                                    })
                                    .item_look(Look::new().flex_1()),
                            ),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(shares_error.is_some())
                            .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Shares"))
                            .child(
                                Input::new()
                                    .look(Look::new().tabular())
                                    .value(shares)
                                    .on_value_change({
                                        let desk = desk.clone();
                                        move |text: String| desk.write().change_shares(text)
                                    }),
                            )
                            .child(ErrorPresence::new().error(shares_error)),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(4).gap_1())
                            .role(Role::Group)
                            .aria_label("Part of what you can trade")
                            .children(SHARES_OF_MOST.into_iter().map(|percent| {
                                Button::new()
                                    .key(percent.to_string())
                                    .r#type("button")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let desk = desk.clone();
                                        let percent = percent.clone();
                                        move |_| desk.write().use_share(percent)
                                    })
                                    .child(format!("{percent}%"))
                            })),
                    )
                    .when(kind == OrderKind::Limit, |parent| {
                        parent.child(
                            Field::new()
                                .look(Look::new().gap_0())
                                .invalid(limit_error.is_some())
                                .child(
                                    FieldLabel::new()
                                        .look(Look::new().mb_1p5())
                                        .child("Limit price"),
                                )
                                .child(
                                    Input::new()
                                        .look(Look::new().tabular())
                                        .value(limit)
                                        .on_value_change(move |text: String| {
                                            desk.write().change_limit(text)
                                        }),
                                )
                                .child(ErrorPresence::new().error(limit_error)),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().justify_between())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Estimated total"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(estimate),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(hint),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .r#type("submit")
                            .child(submit_label),
                    ),
            ))
    }
}

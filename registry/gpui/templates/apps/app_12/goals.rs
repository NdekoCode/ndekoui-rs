use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::format::money_of;
use super::model::{GoalRow, Ledger};
use super::parts::{Meter, PageTitle, card_look};

struct GoalForm {
    key: Key,
    ledger: Signal<Ledger>,
}

component!(GoalForm);

impl GoalForm {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderOnce for GoalForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let amount = ledger.read().goal_amount.clone();
        let error = ledger.read().goal_error.clone();
        let submit = {
            let ledger = ledger.clone();
            move |_: FormEvent| {
                prevent_default();
                ledger.write().add_to_goal();
            }
        };
        control::form(
            submit,
            div()
                .look(Look::new().flex().flex_col().gap_3())
                .child(
                    Field::new()
                        .look(Look::new().gap_0())
                        .invalid(error.is_some())
                        .child(
                            FieldLabel::new()
                                .look(Look::new().mb_1p5())
                                .child("Amount from Everyday"),
                        )
                        .child(
                            Input::new()
                                .value(amount)
                                .placeholder("50")
                                .on_value_change({
                                    let ledger = ledger.clone();
                                    move |text: String| ledger.write().change_goal_amount(text)
                                }),
                        )
                        .child(ErrorPresence::new().error(error)),
                )
                .child(
                    div()
                        .look(Look::new().flex().gap_2())
                        .child(Button::new().r#type("submit").child("Set aside"))
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| ledger.write().close_goal())
                                .child("Cancel"),
                        ),
                ),
        )
    }
}

struct GoalCard {
    key: Key,
    row: GoalRow,
    is_open: bool,
    ledger: Signal<Ledger>,
}

component!(GoalCard);

impl GoalCard {
    #[track_caller]
    pub fn new(row: GoalRow, ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            row,
            is_open: false,
            ledger,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }
}

impl RenderOnce for GoalCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            is_open,
            ledger,
            ..
        } = self;

        let ledger = ledger;
        let id = row.id;
        div()
            .look(cn([
                card_look(),
                Look::new().flex().flex_col().gap_4().p_4(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(row.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("For {}", row.due)),
                            ),
                    )
                    .when(row.is_reached, |parent| {
                        parent.child(Badge::new().variant(BadgeVariant::Success).child("Reached"))
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(Meter::new().share(row.share))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .justify_between()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child(row.saved.clone()))
                            .child(div().child(row.left.clone())),
                    ),
            )
            .map(|parent| {
                if is_open {
                    return parent.child(GoalForm::new(ledger));
                }
                parent.child(
                    Button::new()
                        .look(Look::new().self_start())
                        .variant(ButtonVariant::Outline)
                        .data(format!("goal={id}"), true)
                        .disabled(row.is_reached)
                        .on_click(move |_| ledger.write().open_goal(id))
                        .child("Set money aside"),
                )
            })
    }
}

pub struct GoalsPage {
    key: Key,
    ledger: Signal<Ledger>,
}

roots!(GoalsPage);

#[allow(dead_code)]
impl GoalsPage {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderRoots for GoalsPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { ledger, .. } = self;

        let rows = ledger.read().goal_rows();
        let open = ledger.read().open_goal;
        let free = money_of(ledger.read().free_money());
        Roots::new()
            .child(
                PageTitle::new()
                    .title("Goals")
                    .line(format!("Everyday holds {free} today")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .items_start()
                            .gap_4()
                            .at_container(px(672.0), |look| look.grid_cols(2))
                            .at_container(px(1024.0), |look| look.grid_cols(3)),
                    )
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        GoalCard::new(row.clone(), ledger)
                            .key(row.id)
                            .is_open(open == Some(row.id))
                    })),
            )
    }
}

use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::data::PLACES;
use super::model::{Fleet, MissionRow, Plan};

fn row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

fn row_look_of(is_done: bool) -> Look {
    if is_done {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new().text_color(theme().foreground)
}

fn place_choices() -> Vec<Choice> {
    let places = PLACES.iter().skip(1);
    let choices = places.map(|place| Choice::new(place.name, place.name));
    choices.collect()
}

struct PlanForm {
    key: Key,
    plan: Plan,
    fleet: Signal<Fleet>,
}

component!(PlanForm);

impl PlanForm {
    #[track_caller]
    pub fn new(plan: Plan, fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            plan,
            fleet,
        }
    }
}

impl RenderOnce for PlanForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { plan, fleet, .. } = self;

        let fleet = fleet;
        let has_error = plan.error.is_some();
        let submit = {
            let fleet = fleet.clone();
            move |_: FormEvent| {
                prevent_default();
                fleet.write().save_plan();
            }
        };
        control::form(
            submit,
            div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.03))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .rounded(theme().radius_lg)
                        .p_3(),
                )
                .aria_label("New mission")
                .child(
                    Input::new()
                        .aria_label("Cargo")
                        .aria_invalid(has_error)
                        .placeholder("What has to be carried")
                        .value(plan.cargo.clone())
                        .on_value_change({
                            let fleet = fleet.clone();
                            move |text: String| fleet.write().change_plan_cargo(text)
                        }),
                )
                .child(
                    div()
                        .look(Look::new().grid().grid_cols(2).gap_2())
                        .child(
                            ChoiceMenu::new(place_choices())
                                .look(Look::new().w_full())
                                .label("From")
                                .value(PLACES[plan.from].name)
                                .on_change({
                                    let fleet = fleet.clone();
                                    move |id: String| fleet.write().change_plan_from(&id)
                                }),
                        )
                        .child(
                            ChoiceMenu::new(place_choices())
                                .look(Look::new().w_full())
                                .label("To")
                                .value(PLACES[plan.to].name)
                                .on_change({
                                    let fleet = fleet.clone();
                                    move |id: String| fleet.write().change_plan_to(&id)
                                }),
                        ),
                )
                .child(ErrorPresence::new().error(plan.error))
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| fleet.write().drop_plan())
                                .child("Cancel"),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .child("Add mission"),
                        ),
                ),
        )
    }
}

struct MissionItem {
    key: Key,
    row: MissionRow,
    can_send: bool,
    on_send: EventHandler<u32>,
}

component!(MissionItem);

impl MissionItem {
    #[track_caller]
    pub fn new(row: MissionRow) -> Self {
        Self {
            key: Key::here(),
            row,
            can_send: false,
            on_send: Callback::new(|_| {}),
        }
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(u32) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }
}

impl RenderOnce for MissionItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            can_send,
            on_send,
            ..
        } = self;

        let id = row.id;
        div()
            .look(cn([row_look(), row_look_of(row.is_done)]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .line_height(relative(1.375)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(row.cargo.clone()),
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
                            .child(row.route.clone()),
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
                            .child(row.line.clone()),
                    ),
            )
            .when(row.is_waiting, |parent| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .disabled(!can_send)
                        .aria_label(format!("Send the nearest vehicle for {}", row.cargo))
                        .on_click(move |_| on_send.call(id))
                        .child("Send nearest"),
                )
            })
    }
}

pub struct Missions {
    key: Key,
    fleet: Signal<Fleet>,
}

component!(Missions);

#[allow(dead_code)]
impl Missions {
    #[track_caller]
    pub fn new(fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            fleet,
        }
    }
}

impl RenderOnce for Missions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { fleet, .. } = self;

        let fleet = fleet;
        let rows = fleet.read().mission_rows();
        let can_send = fleet.read().has_ready();
        let plan = fleet.read().plan.clone();
        let is_planning = plan.is_some();
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .when_some(plan, |parent, plan| {
                parent.child(PlanForm::new(plan, fleet))
            })
            .when(!is_planning, |parent| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .data("plan-open", true)
                        .on_click({
                            let fleet = fleet.clone();
                            move |_| fleet.write().start_plan()
                        })
                        .child(PlusIcon::new())
                        .child("New mission"),
                )
            })
            .when(!can_send, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_1()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("No vehicle is ready. Wait for one to finish or charge."),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        MissionItem::new(row.clone())
                            .key(row.id.to_string())
                            .can_send(can_send)
                            .on_send({
                                let fleet = fleet.clone();
                                move |id: u32| fleet.write().send_nearest(id)
                            })
                    })),
            )
    }
}

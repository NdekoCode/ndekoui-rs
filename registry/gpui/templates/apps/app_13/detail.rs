use gpui::Role;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Fleet, VehicleView};
use super::parts::{BatteryMeter, StatusBadge};

struct Fact {
    key: Key,
    label: &'static str,
    value: String,
}

component!(Fact);

impl Fact {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for Fact {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .justify_between()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(value),
            )
    }
}

struct Offers {
    key: Key,
    id: u32,
    fleet: Signal<Fleet>,
}

component!(Offers);

impl Offers {
    #[track_caller]
    pub fn new(fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            id: 0,
            fleet,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for Offers {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, fleet, .. } = self;

        let fleet = fleet;
        let rows = fleet.read().waiting_rows();
        if rows.is_empty() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("No mission is waiting.")
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Give it a mission"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        div()
                            .id(row.id.to_string())
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .flex_col()
                                            .line_height(relative(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().truncate().text_size(px(13.0)))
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
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .aria_label(format!("Send for {}", row.cargo))
                                    .on_click({
                                        let fleet = fleet.clone();
                                        let id = id.clone();
                                        move |_| fleet.write().send(id, row.id)
                                    })
                                    .child("Send"),
                            )
                    })),
            )
            .into_any_element()
    }
}

pub struct Detail {
    key: Key,
    vehicle: VehicleView,
    fleet: Signal<Fleet>,
}

component!(Detail);

#[allow(dead_code)]
impl Detail {
    #[track_caller]
    pub fn new(vehicle: VehicleView, fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            vehicle,
            fleet,
        }
    }
}

impl RenderOnce for Detail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { vehicle, fleet, .. } = self;

        let fleet = fleet;
        let id = vehicle.id;
        div()
            .look(Look::new().flex().flex_col().gap_4().p_4())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(vehicle.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("{} {id}", vehicle.kind)),
                            ),
                    )
                    .child(StatusBadge::new(vehicle.status))
                    .child(
                        Button::new()
                            .look(Look::new().mr_neg_1p5().mt_neg_1p5())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Close the vehicle")
                            .on_click({
                                let fleet = fleet.clone();
                                move |_| fleet.write().selected = None
                            })
                            .child(XIcon::new()),
                    ),
            )
            .child(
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
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Battery"),
                            )
                            .child(div().child(BatteryMeter::new().battery(vehicle.battery))),
                    )
                    .child(Fact::new().label("Mission").value(vehicle.mission.clone()))
                    .child(
                        Fact::new()
                            .label("To next stop")
                            .value(vehicle.left.clone()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .map(|parent| {
                        if vehicle.is_stopped {
                            return parent.child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| fleet.write().resume(id))
                                    .child("Resume"),
                            );
                        }
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .disabled(!vehicle.can_hold)
                                .on_click({
                                    let fleet = fleet.clone();
                                    let id = id.clone();
                                    move |_| fleet.write().hold(id)
                                })
                                .child("Hold"),
                        )
                    })
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(!vehicle.can_return)
                            .on_click({
                                let fleet = fleet.clone();
                                let id = id.clone();
                                move |_| fleet.write().recall(id)
                            })
                            .child("Return to dock"),
                    ),
            )
            .when(vehicle.can_take, |parent| {
                parent.child(Offers::new(fleet).id(id))
            })
    }
}

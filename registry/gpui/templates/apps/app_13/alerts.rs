use gpui::Role;
use ndekoui_gpui::icons::TriangleAlertIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{AlertRow, Fleet};
use super::parts::EmptyList;

struct AlertItem {
    key: Key,
    row: AlertRow,
    on_locate: EventHandler<u32>,
    on_acknowledge: EventHandler<u32>,
}

component!(AlertItem);

impl AlertItem {
    #[track_caller]
    pub fn new(row: AlertRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_locate: Callback::new(|_| {}),
            on_acknowledge: Callback::new(|_| {}),
        }
    }

    pub fn on_locate(mut self, on_locate: impl Fn(u32) + 'static) -> Self {
        self.on_locate = Callback::new(on_locate);
        self
    }

    pub fn on_acknowledge(mut self, on_acknowledge: impl Fn(u32) + 'static) -> Self {
        self.on_acknowledge = Callback::new(on_acknowledge);
        self
    }
}

impl RenderOnce for AlertItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            on_locate,
            on_acknowledge,
            ..
        } = self;

        let id = row.id;
        let vehicle = row.vehicle;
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
                    .look(Look::new().flex().gap_2p5())
                    .child(
                        TriangleAlertIcon::new().look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .mt_0p5()
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .line_height(relative(1.375)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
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
                                    .child(row.text.clone()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().pl(rems(1.625)))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .aria_label(format!("Show {}", row.name))
                            .on_click(move |_| on_locate.call(vehicle))
                            .child("Show vehicle"),
                    )
                    .map(|parent| {
                        if row.is_read {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Acknowledged"),
                            );
                        }
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_acknowledge.call(id))
                                .child("Acknowledge"),
                        )
                    }),
            )
    }
}

pub struct Alerts {
    key: Key,
    fleet: Signal<Fleet>,
}

component!(Alerts);

#[allow(dead_code)]
impl Alerts {
    #[track_caller]
    pub fn new(fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            fleet,
        }
    }
}

impl RenderOnce for Alerts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { fleet, .. } = self;

        let fleet = fleet;
        let rows = fleet.read().alert_rows();
        if rows.is_empty() {
            return EmptyList::new()
                .title("No alert")
                .line("A blocked vehicle or a low battery shows up here.")
                .action("See the fleet")
                .on_action(move |()| fleet.write().show_panel("fleet"))
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .role(Role::List)
            .children(rows.into_iter().map(|row| {
                AlertItem::new(row.clone())
                    .key(row.id.to_string())
                    .on_locate({
                        let fleet = fleet.clone();
                        move |id: u32| fleet.write().selected = Some(id)
                    })
                    .on_acknowledge({
                        let fleet = fleet.clone();
                        move |id: u32| fleet.write().acknowledge(id)
                    })
            }))
            .into_any_element()
    }
}

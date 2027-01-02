use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, TriangleAlertIcon, UnlinkIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::model::{Account, Health, Hub, service_named};

fn chevron_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

fn turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new()
}

fn detail_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide the details of";
    }
    "Show the details of"
}

pub struct AccountRow {
    key: Key,
    account: Account,
    hub: Signal<Hub>,
}

component!(AccountRow);

#[allow(dead_code)]
impl AccountRow {
    #[track_caller]
    pub fn new(account: Account, hub: Signal<Hub>) -> Self {
        Self {
            key: Key::here(),
            account,
            hub,
        }
    }
}

impl RenderOnce for AccountRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { account, hub, .. } = self;

        let hub = hub;
        let name = account.name;
        let service = service_named(name);
        let is_open = hub.read().opened == Some(name);
        let is_broken = account.health == Health::Broken;
        div()
            .look(Look::new().flex().flex_col().py_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(BrandTile::new().brand(service.brand))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                            .map(|parent| {
                                if is_broken {
                                    return parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().warning_foreground)
                                                    .flex()
                                                    .items_center()
                                                    .gap_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                TriangleAlertIcon::new()
                                                    .look(Look::new().size_3p5().flex_shrink_0()),
                                            )
                                            .child(account.synced),
                                    );
                                }
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(account.synced),
                                )
                            }),
                    )
                    .when(is_broken, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let hub = hub.clone();
                                    let name = name;
                                    move |_| hub.write().ask(name)
                                })
                                .child("Renew access"),
                        )
                    })
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_expanded(is_open)
                            .aria_label(format!("{} {name}", detail_label_of(is_open)))
                            .on_click({
                                let hub = hub.clone();
                                let name = name;
                                move |_| hub.write().toggle_open(name)
                            })
                            .child(
                                ChevronDownIcon::new().look(cn([chevron_look(), turn_of(is_open)])),
                            ),
                    ),
            )
            .child(
                Fold::new().open(is_open).child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3().pt_3().pb_1().pl_12())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(format!("Connected as {}. It can:", account.owner)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .role(Role::List)
                                .children(service.rights.iter().map(|right| {
                                    div()
                                        .id(*right)
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            CheckIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().success_foreground)
                                                    .size_3p5()
                                                    .flex_shrink_0(),
                                            ),
                                        )
                                        .child(*right)
                                })),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().text_color(theme().destructive_ink).self_start())
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| hub.write().ask_to_leave(name))
                                .child(UnlinkIcon::new())
                                .child("Disconnect"),
                        ),
                ),
            )
    }
}

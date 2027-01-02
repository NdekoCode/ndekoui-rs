use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, UnlinkIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};

use super::model::{Hub, service_named};

pub struct ConsentDialog {
    key: Key,
    hub: Signal<Hub>,
}

component!(ConsentDialog);

#[allow(dead_code)]
impl ConsentDialog {
    #[track_caller]
    pub fn new(hub: Signal<Hub>) -> Self {
        Self {
            key: Key::here(),
            hub,
        }
    }
}

impl RenderOnce for ConsentDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { hub, .. } = self;

        let hub = hub;
        let asked = hub.read().consent;
        let is_working = hub.read().working.is_some();
        let service = service_named(hub.read().asked);
        Dialog::new()
            .open(asked.is_some())
            .on_open_change({
                let hub = hub.clone();
                move |next: bool| {
                    if !next {
                        hub.write().stop_asking();
                    }
                }
            })
            .child(
                DialogContent::new()
                    .look(Look::new().max_w_96())
                    .child(
                        DialogHeader::new()
                            .child(BrandTile::new().brand(service.brand))
                            .child(DialogTitle::new().child(format!("Connect {}", service.name)))
                            .child(
                                DialogDescription::new()
                                    .child("Loom will be able to do this, and nothing else."),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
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
                                                .size_4()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                    .child(*right)
                            })),
                    )
                    .child(
                        DialogFooter::new()
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .disabled(is_working)
                                    .on_click({
                                        let hub = hub.clone();
                                        move |_| hub.write().stop_asking()
                                    })
                                    .child("Not now"),
                            )
                            .child(
                                Button::new()
                                    .disabled(is_working)
                                    .aria_busy(is_working)
                                    .on_click(move |_| hub.write().allow())
                                    .map(|parent| {
                                        if is_working {
                                            return parent.child("Connecting");
                                        }
                                        parent.child("Allow and connect")
                                    }),
                            ),
                    ),
            )
    }
}

pub struct DisconnectDialog {
    key: Key,
    hub: Signal<Hub>,
}

component!(DisconnectDialog);

#[allow(dead_code)]
impl DisconnectDialog {
    #[track_caller]
    pub fn new(hub: Signal<Hub>) -> Self {
        Self {
            key: Key::here(),
            hub,
        }
    }
}

impl RenderOnce for DisconnectDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { hub, .. } = self;

        let hub = hub;
        let leaving = hub.read().leaving;
        let name = hub.read().asked;
        AlertDialog::new()
            .open(leaving.is_some())
            .on_open_change({
                let hub = hub.clone();
                move |next: bool| {
                    if !next {
                        hub.write().leaving = None;
                    }
                }
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(
                                AlertDialogTitle::new().child(format!("Disconnect {name}")),
                            )
                            .child(
                                AlertDialogDescription::new()
                                    .child(
                                        "Links already in your tasks stay, but they stop updating for everyone.",
                                    ),
                            ),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Stay connected"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| hub.write().disconnect())
                                    .child(UnlinkIcon::new())
                                    .child("Disconnect"),
                            ),
                    ),
            )
    }
}

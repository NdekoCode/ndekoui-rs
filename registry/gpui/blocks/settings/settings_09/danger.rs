use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftRightIcon, CheckIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;

use super::card_look;
use super::model::{Danger, HEIRS, Organization};

fn row_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .items_start()
        .gap_3()
        .at_container(px(512.0), |look| {
            look.flex_row().items_center().justify_between()
        })
}

fn heir_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn heir_look_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

struct TransferDialog {
    key: Key,
    organization: Signal<Organization>,
}

component!(TransferDialog);

impl TransferDialog {
    #[track_caller]
    pub fn new(organization: Signal<Organization>) -> Self {
        Self {
            key: Key::here(),
            organization,
        }
    }
}

impl RenderOnce for TransferDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { organization, .. } = self;

        let organization = organization;
        let is_open = organization.read().is_asking(Danger::Transfer);
        let heir = organization.read().heir;
        Dialog::new()
            .open(is_open)
            .on_open_change({
                let organization = organization.clone();
                move |next: bool| {
                    if !next {
                        organization.write().stop_asking();
                    }
                }
            })
            .child(
                DialogContent::new()
                    .look(Look::new().max_w_96())
                    .child(
                        DialogHeader::new()
                            .child(DialogTitle::new().child("Choose the next owner"))
                            .child(
                                DialogDescription::new()
                                    .child("You stay in the organization as an admin."),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .role(Role::Group)
                            .aria_label("Admins")
                            .children(HEIRS.into_iter().map(|(name, hint)| {
                                html::button()
                                    .key(name)
                                    .look(cn([heir_look(), heir_look_of(heir == Some(name))]))
                                    .aria_pressed(heir == Some(name))
                                    .on_click({
                                        let name = name;
                                        let organization = organization.clone();
                                        move |_| organization.write().heir = Some(name)
                                    })
                                    .child(Avatar::new().look(Look::new().size_8()).seed(name))
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .block()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .block()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(hint),
                                            ),
                                    )
                                    .when(heir == Some(name), |parent| {
                                        parent.child(CheckIcon::new().look(
                                            Look::new().text_color(theme().primary_ink).size_4(),
                                        ))
                                    })
                            })),
                    )
                    .child(
                        DialogFooter::new()
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .on_click({
                                        let organization = organization.clone();
                                        move |_| organization.write().stop_asking()
                                    })
                                    .child("Cancel"),
                            )
                            .child(
                                Button::new()
                                    .disabled(heir.is_none())
                                    .on_click(move |_| organization.write().transfer())
                                    .child("Transfer ownership"),
                            ),
                    ),
            )
    }
}

struct DeleteDialog {
    key: Key,
    organization: Signal<Organization>,
}

component!(DeleteDialog);

impl DeleteDialog {
    #[track_caller]
    pub fn new(organization: Signal<Organization>) -> Self {
        Self {
            key: Key::here(),
            organization,
        }
    }
}

impl RenderOnce for DeleteDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { organization, .. } = self;

        let organization = organization;
        let is_open = organization.read().is_asking(Danger::Delete);
        let name = organization.read().name();
        let typed = organization.read().typed.clone();
        let can_delete = organization.read().can_delete();
        AlertDialog::new()
            .open(is_open)
            .on_open_change({
                let organization = organization.clone();
                move |next: bool| {
                    if !next {
                        organization.write().stop_asking();
                    }
                }
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(
                                AlertDialogTitle::new().child(format!("Delete {name}")),
                            )
                            .child(
                                AlertDialogDescription::new()
                                    .child(
                                        format!(
                                            "Everyone loses access in 14 days. Until then you can change your mind. Type {name} to go on."
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        Input::new()
                            .aria_label("Type the name of the organization")
                            .placeholder(name)
                            .value(typed)
                            .on_value_change({
                                let organization = organization.clone();
                                move |text: String| organization.write().typed = text
                            }),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Keep it"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .disabled(!can_delete)
                                    .on_click(move |_| organization.write().delete())
                                    .child(Trash2Icon::new())
                                    .child("Delete organization"),
                            ),
                    ),
            )
    }
}

pub struct DangerZone {
    key: Key,
    organization: Signal<Organization>,
}

component!(DangerZone);

#[allow(dead_code)]
impl DangerZone {
    #[track_caller]
    pub fn new(organization: Signal<Organization>) -> Self {
        Self {
            key: Key::here(),
            organization,
        }
    }
}

impl RenderOnce for DangerZone {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { organization, .. } = self;

        let organization = organization;
        let is_deleting = organization.read().is_deleting;
        div()
            .look(cn([
                card_look(),
                Look::new().flex().flex_col().gap_6().p_5(),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Hard to undo"),
            )
            .child(
                div()
                    .look(row_look())
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Give the organization to someone else"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Only an admin can become the owner."),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().flex_shrink_0())
                            .variant(ButtonVariant::Outline)
                            .disabled(is_deleting)
                            .on_click({
                                let organization = organization.clone();
                                move |_| organization.write().ask(Danger::Transfer)
                            })
                            .child(ArrowLeftRightIcon::new())
                            .child("Transfer ownership"),
                    ),
            )
            .child(
                div()
                    .look(row_look())
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Delete the organization"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Projects, files and members go away after 14 days."),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .flex_shrink_0(),
                            )
                            .variant(ButtonVariant::Outline)
                            .disabled(is_deleting)
                            .on_click({
                                let organization = organization.clone();
                                move |_| organization.write().ask(Danger::Delete)
                            })
                            .child(Trash2Icon::new())
                            .child("Delete organization"),
                    ),
            )
            .child(TransferDialog::new(organization))
            .child(DeleteDialog::new(organization))
    }
}

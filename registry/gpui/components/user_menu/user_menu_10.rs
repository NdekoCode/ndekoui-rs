use ndekoui_gpui::icons::{ChevronsUpDownIcon, FileTextIcon, LogInIcon, LogOutIcon, SettingsIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look, notice,
};

const DRAFTS: u32 = 2;

fn signed_out_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .px_3()
        .py_5()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn drafts_text(count: u32) -> String {
    if count == 1 {
        return "1 draft is not sent yet. It stays on this computer until you come back."
            .to_string();
    }
    format!("{count} drafts are not sent yet. They stay on this computer until you come back.")
}

pub struct UserMenu10 {
    key: Key,
}

component!(UserMenu10);
ndekoui_gpui::default_new!(UserMenu10);

#[allow(dead_code)]
impl UserMenu10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_asking = use_signal(window, cx, || false);
        let is_signed_in = use_signal(window, cx, || true);
        FaceStage::new()
            .map(|parent| {
                if is_signed_in() {
                    return parent.child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(face_trigger_look())
                                    .child(Face::new().name("Rosa Lind").hint("2 drafts waiting"))
                                    .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                            )
                            .child(
                                DropdownMenuContent::new()
                                    .look(Look::new().w(rems(15.25)))
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(notice("Your drafts would open here"))
                                            .child(FileTextIcon::new())
                                            .child("Drafts")
                                            .child(
                                                DropdownMenuShortcut::new()
                                                    .child(DRAFTS.to_string()),
                                            ),
                                    )
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(notice("The preferences would open here"))
                                            .child(SettingsIcon::new())
                                            .child("Preferences"),
                                    )
                                    .child(DropdownMenuSeparator::new())
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(move |_| is_asking.set(true))
                                            .child(LogOutIcon::new())
                                            .child("Sign out"),
                                    ),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(signed_out_look())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("You are signed out"),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let is_signed_in = is_signed_in.clone();
                                    move |_| is_signed_in.set(true)
                                })
                                .child(LogInIcon::new())
                                .child("Sign back in"),
                        ),
                )
            })
            .child(
                AlertDialog::new()
                    .open(is_asking())
                    .on_open_change({
                        let is_asking = is_asking.clone();
                        move |next: bool| is_asking.set(next)
                    })
                    .child(
                        AlertDialogContent::new()
                            .child(
                                AlertDialogHeader::new()
                                    .child(AlertDialogTitle::new().child("Sign out of Halden"))
                                    .child(
                                        AlertDialogDescription::new().child(drafts_text(DRAFTS)),
                                    ),
                            )
                            .child(
                                AlertDialogFooter::new()
                                    .child(AlertDialogCancel::new().child("Stay signed in"))
                                    .child(
                                        AlertDialogAction::new()
                                            .on_click(move |_| {
                                                is_asking.set(false);
                                                is_signed_in.set(false);
                                            })
                                            .child("Sign out"),
                                    ),
                            ),
                    ),
            )
    }
}

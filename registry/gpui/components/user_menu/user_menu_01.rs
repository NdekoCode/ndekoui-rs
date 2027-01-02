use ndekoui_gpui::icons::{
    ChevronsUpDownIcon, LifeBuoyIcon, LogOutIcon, SettingsIcon, UserIcon, UserRoundPlusIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look, notice,
};

pub struct UserMenu01 {
    key: Key,
}

component!(UserMenu01);
ndekoui_gpui::default_new!(UserMenu01);

#[allow(dead_code)]
impl UserMenu01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        FaceStage::new().child(
            DropdownMenu::new()
                .child(
                    DropdownMenuTrigger::new()
                        .look(face_trigger_look())
                        .child(Face::new().name("Naomi Adler").hint("Business plan"))
                        .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                )
                .child(
                    DropdownMenuContent::new()
                        .look(Look::new().w(rems(15.25)))
                        .child(
                            DropdownMenuLabel::new()
                                .look(Look::new().truncate())
                                .child("naomi@halden.example"),
                        )
                        .child(
                            DropdownMenuItem::new()
                                .on_click(notice("Your profile would open here"))
                                .child(UserIcon::new())
                                .child("Profile"),
                        )
                        .child(
                            DropdownMenuItem::new()
                                .on_click(notice("The preferences would open here"))
                                .child(SettingsIcon::new())
                                .child("Preferences"),
                        )
                        .child(
                            DropdownMenuItem::new()
                                .on_click(notice("The invitation form would open here"))
                                .child(UserRoundPlusIcon::new())
                                .child("Invite a colleague"),
                        )
                        .child(DropdownMenuSeparator::new())
                        .child(
                            DropdownMenuItem::new()
                                .on_click(notice("The help center would open here"))
                                .child(LifeBuoyIcon::new())
                                .child("Help center"),
                        )
                        .child(
                            DropdownMenuItem::new()
                                .on_click(notice("You would be signed out here"))
                                .child(LogOutIcon::new())
                                .child("Sign out"),
                        ),
                ),
        )
    }
}

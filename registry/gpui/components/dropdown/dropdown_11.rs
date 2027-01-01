use ndekoui_gpui::icons::{
    BoltIcon, BookOpenIcon, CircleUserRoundIcon, Layers2Icon, LogOutIcon, PinIcon, UserPenIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

pub struct Dropdown11 {
    key: Key,
}

component!(Dropdown11);
ndekoui_gpui::default_new!(Dropdown11);

#[allow(dead_code)]
impl Dropdown11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label("Open account menu")
                    .child(CircleUserRoundIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().max_w_64())
                    .child(
                        DropdownMenuLabel::new()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(
                                Avatar::new()
                                    .data("aria-hidden", true)
                                    .seed("Keith Kennedy"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .truncate()
                                                    .text_size(px(13.0)),
                                            )
                                            .child("Keith Kennedy"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child("keith.kennedy@example.com"),
                                    ),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuItem::new()
                                    .child(BoltIcon::new())
                                    .child("Preferences"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .child(Layers2Icon::new())
                                    .child("Workspaces"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .child(BookOpenIcon::new())
                                    .child("Documentation"),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuItem::new()
                                    .child(PinIcon::new())
                                    .child("Pinned items"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .child(UserPenIcon::new())
                                    .child("Edit profile"),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .child(LogOutIcon::new())
                            .child("Log out"),
                    ),
            )
    }
}

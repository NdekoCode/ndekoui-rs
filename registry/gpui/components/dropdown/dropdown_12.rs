use ndekoui_gpui::icons::{
    BoltIcon, BookOpenIcon, ChevronDownIcon, Layers2Icon, LogOutIcon, PinIcon, UserPenIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

pub struct Dropdown12 {
    key: Key,
}

component!(Dropdown12);
ndekoui_gpui::default_new!(Dropdown12);

#[allow(dead_code)]
impl Dropdown12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::Default),
            Look::new()
                .h_auto()
                .p_0()
                .hover(|look| look.bg(transparent_black()))
                .when_data("popup-open", |look| look.bg(transparent_black())),
        ]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label("Open account menu")
                    .child(Avatar::new().seed("Keith Kennedy"))
                    .child(ChevronDownIcon::new().look(Look::new().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().max_w_64())
                    .child(
                        DropdownMenuLabel::new()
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
                                    .look(Look::new().truncate().font_weight(FontWeight::NORMAL))
                                    .child("keith.kennedy@example.com"),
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

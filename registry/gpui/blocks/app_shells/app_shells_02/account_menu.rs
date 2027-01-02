use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{
    ChevronsUpDownIcon, CommandIcon, LifeBuoyIcon, LogOutIcon, SettingsIcon, UserIcon,
};
use ndekoui_gpui::position::{Align, Side};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Person;
use super::sidebar_parts::PersonAvatar;

fn trigger_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

struct AccountMenuItems {
    key: Key,
    person: &'static Person,
}

roots!(AccountMenuItems);

impl AccountMenuItems {
    #[track_caller]
    pub fn new(person: &'static Person) -> Self {
        Self {
            key: Key::here(),
            person,
        }
    }
}

impl RenderRoots for AccountMenuItems {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { person, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5().px_2().py_2())
                    .child(PersonAvatar::new(person))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(person.name),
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
                                    .child(person.role),
                            ),
                    ),
            )
            .child(DropdownMenuSeparator::new())
            .child(
                DropdownMenuItem::new()
                    .child(UserIcon::new())
                    .child("Profile"),
            )
            .child(
                DropdownMenuItem::new()
                    .child(SettingsIcon::new())
                    .child("Preferences"),
            )
            .child(
                DropdownMenuItem::new()
                    .child(CommandIcon::new())
                    .child("Keyboard shortcuts")
                    .child(Kbd::new().look(Look::new().ml_auto()).child("?")),
            )
            .child(
                DropdownMenuItem::new()
                    .child(LifeBuoyIcon::new())
                    .child("Help and docs"),
            )
            .child(DropdownMenuSeparator::new())
            .child(
                DropdownMenuItem::new()
                    .variant(DropdownMenuItemVariant::Destructive)
                    .child(LogOutIcon::new())
                    .child("Log out"),
            )
    }
}

pub struct AccountMenu {
    key: Key,
    person: &'static Person,
    is_collapsed: bool,
}

component!(AccountMenu);

#[allow(dead_code)]
impl AccountMenu {
    #[track_caller]
    pub fn new(person: &'static Person) -> Self {
        Self {
            key: Key::here(),
            person,
            is_collapsed: false,
        }
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }
}

impl RenderOnce for AccountMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            person,
            is_collapsed,
            ..
        } = self;

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look())
                    .aria_label(format!("Account: {}", person.name))
                    .child(PersonAvatar::new(person).look(Look::new().size_6().text_size(px(10.0))))
                    .when(!is_collapsed, |parent| {
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(person.name),
                            )
                            .child(
                                ChevronsUpDownIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_3p5()
                                        .flex_shrink_0(),
                                ),
                            )
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(15.0)))
                    .side(Side::Top)
                    .align(Align::Start)
                    .children(AccountMenuItems::new(person).roots(window, cx)),
            )
    }
}

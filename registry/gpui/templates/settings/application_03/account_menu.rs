use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{
    BellIcon, ChevronsUpDownIcon, CommandIcon, LifeBuoyIcon, LogOutIcon, UserIcon,
};
use ndekoui_gpui::position::{Align, Side};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::{PageId, Person};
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
        .px_1p5()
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
    name: String,
    role: String,
    photo: String,
    on_open_settings: EventHandler<PageId>,
}

roots!(AccountMenuItems);

impl AccountMenuItems {
    #[track_caller]
    pub fn new(person: &'static Person) -> Self {
        Self {
            key: Key::here(),
            person,
            name: String::new(),
            role: String::new(),
            photo: String::new(),
            on_open_settings: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = role.into();
        self
    }

    pub fn photo(mut self, photo: impl Into<String>) -> Self {
        self.photo = photo.into();
        self
    }

    pub fn on_open_settings(mut self, on_open_settings: impl Fn(PageId) + 'static) -> Self {
        self.on_open_settings = Callback::new(on_open_settings);
        self
    }
}

impl RenderRoots for AccountMenuItems {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            person,
            name,
            role,
            photo,
            on_open_settings,
            ..
        } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5().px_2().py_2())
                    .child(PersonAvatar::new(person).photo(photo))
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
                                    .child(name),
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
                                    .child(role),
                            ),
                    ),
            )
            .child(DropdownMenuSeparator::new())
            .child(
                DropdownMenuItem::new()
                    .on_click({
                        let on_open_settings = on_open_settings.clone();
                        move |_| on_open_settings.call(PageId::Profile)
                    })
                    .child(UserIcon::new())
                    .child("Profile"),
            )
            .child(
                DropdownMenuItem::new()
                    .on_click(move |_| on_open_settings.call(PageId::Notifications))
                    .child(BellIcon::new())
                    .child("Notifications"),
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
    name: String,
    role: String,
    photo: String,
    on_open_settings: EventHandler<PageId>,
}

component!(AccountMenu);

#[allow(dead_code)]
impl AccountMenu {
    #[track_caller]
    pub fn new(person: &'static Person) -> Self {
        Self {
            key: Key::here(),
            person,
            name: String::new(),
            role: String::new(),
            photo: String::new(),
            on_open_settings: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = role.into();
        self
    }

    pub fn photo(mut self, photo: impl Into<String>) -> Self {
        self.photo = photo.into();
        self
    }

    pub fn on_open_settings(mut self, on_open_settings: impl Fn(PageId) + 'static) -> Self {
        self.on_open_settings = Callback::new(on_open_settings);
        self
    }
}

impl RenderOnce for AccountMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            person,
            name,
            role,
            photo,
            on_open_settings,
            ..
        } = self;

        let shown_name = name.clone();
        let trigger_photo = photo.clone();
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look())
                    .aria_label(format!("Account: {name}"))
                    .child(
                        PersonAvatar::new(person)
                            .look(Look::new().size_6().text_size(px(10.0)))
                            .photo(trigger_photo),
                    )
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
                            .child(name),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(15.0)))
                    .side(Side::Top)
                    .align(Align::Start)
                    .children(
                        AccountMenuItems::new(person)
                            .name(shown_name)
                            .role(role)
                            .photo(photo)
                            .on_open_settings(move |event| on_open_settings.call(event))
                            .roots(window, cx),
                    ),
            )
    }
}

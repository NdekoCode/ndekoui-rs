use ndekoui_gpui::icons::{LayoutGridIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

use super::parts::info_menu::InfoMenu;
use super::parts::notification_menu::NotificationMenu;
use super::parts::search_field::SearchField;
use super::parts::settings_menu::SettingsMenu;

pub struct Navbar16 {
    key: Key,
}

component!(Navbar16);
ndekoui_gpui::default_new!(Navbar16);

#[allow(dead_code)]
impl Navbar16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar16 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        SearchField::new()
                            .look(Look::new().max_w_80())
                            .container_look(Look::new().flex_1()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_4())
                            .child(
                                Label::new()
                                    .look(Look::new().max_md(|look| look.hidden()))
                                    .child("Test mode")
                                    .child(Switch::new().default_checked(true)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .child(
                                        Button::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Icon)
                                            .aria_label("Open apps")
                                            .child(LayoutGridIcon::new()),
                                    )
                                    .child(InfoMenu::new())
                                    .child(NotificationMenu::new())
                                    .child(SettingsMenu::new()),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Icon)
                                    .aria_label("Create item")
                                    .child(PlusIcon::new()),
                            ),
                    ),
            )
    }
}

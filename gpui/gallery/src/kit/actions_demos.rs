use ndekoui_gpui::icons::{ArrowRightIcon, PlusIcon, SearchIcon, SettingsIcon, TrashIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct ButtonDemo {
    key: Key,
}

component!(ButtonDemo);
ndekoui_gpui::default_new!(ButtonDemo);

#[allow(dead_code)]
impl ButtonDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ButtonDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().items_center().gap_4())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_center()
                            .gap_2(),
                    )
                    .child(Button::new().child("Create project"))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .child("Invite people"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Secondary)
                            .child("Duplicate"),
                    )
                    .child(Button::new().variant(ButtonVariant::Ghost).child("Cancel"))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Destructive)
                            .child(TrashIcon::new())
                            .child("Delete project"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Link)
                            .href("#button-guide")
                            .child("Read the guide"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_center()
                            .gap_2(),
                    )
                    .child(Button::new().size(ButtonSize::Sm).child("Add task"))
                    .child(Button::new().child("Save changes"))
                    .child(
                        Button::new()
                            .size(ButtonSize::Lg)
                            .child("Start a trial")
                            .child(ArrowRightIcon::new()),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::IconSm)
                            .variant(ButtonVariant::Ghost)
                            .aria_label("Open settings")
                            .child(SettingsIcon::new()),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Icon)
                            .variant(ButtonVariant::Outline)
                            .aria_label("Search tasks")
                            .child(SearchIcon::new()),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::IconLg)
                            .aria_label("New task")
                            .child(PlusIcon::new()),
                    )
                    .child(Button::new().disabled(true).child("Publish")),
            )
    }
}

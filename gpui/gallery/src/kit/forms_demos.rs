use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;
use crate::components::ui::textarea::Textarea;

const PROJECT_DESCRIPTION: &str = concat!(
    "New pages for pricing, docs and the changelog.",
    "\n",
    "The hero shows a live demo instead of a screenshot.",
);

pub struct InputDemo {
    key: Key,
}

component!(InputDemo);
ndekoui_gpui::default_new!(InputDemo);

#[allow(dead_code)]
impl InputDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InputDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                Input::new()
                    .r#type("email")
                    .placeholder("you@example.com")
                    .aria_label("Email"),
            )
            .child(
                Input::new()
                    .r#type("search")
                    .size(ControlSize::Sm)
                    .placeholder("Search tasks")
                    .aria_label("Search tasks"),
            )
            .child(
                Input::new()
                    .size(ControlSize::Lg)
                    .default_value("Atlas Studio")
                    .aria_label("Workspace name"),
            )
            .child(
                Input::new()
                    .disabled(true)
                    .default_value("atlas.example.com")
                    .aria_label("Workspace address"),
            )
    }
}

pub struct TextareaDemo {
    key: Key,
}

component!(TextareaDemo);
ndekoui_gpui::default_new!(TextareaDemo);

#[allow(dead_code)]
impl TextareaDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextareaDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Textarea::new()
            .look(Look::new().max_w_80())
            .aria_label("Project description")
            .default_value(PROJECT_DESCRIPTION)
    }
}

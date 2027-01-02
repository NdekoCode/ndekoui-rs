use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_steps::{Steps, StepsContent, StepsItem, StepsTrigger};

pub struct StepsDemo {
    key: Key,
}

component!(StepsDemo);
ndekoui_gpui::default_new!(StepsDemo);

#[allow(dead_code)]
impl StepsDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StepsDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Steps::new()
            .look(Look::new().w_full().max_w_80())
            .child(
                StepsTrigger::new()
                    .left_icon(SearchIcon::new().into_any_element())
                    .child("Searched 3 sources"),
            )
            .child(
                StepsContent::new()
                    .child(StepsItem::new().child("The API reference, pagination section"))
                    .child(StepsItem::new().child("The 2.4 entry of the changelog"))
                    .child(StepsItem::new().child("An issue about cursor pagination")),
            )
    }
}

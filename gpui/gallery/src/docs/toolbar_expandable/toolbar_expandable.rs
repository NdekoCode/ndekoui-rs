use ndekoui_gpui::prelude::*;

use crate::components::core::toolbar_expandable::ToolbarExpandable as Toolbar;

pub struct ToolbarExpandable {
    key: Key,
}

component!(ToolbarExpandable);
ndekoui_gpui::default_new!(ToolbarExpandable);

#[allow(dead_code)]
impl ToolbarExpandable {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToolbarExpandable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Toolbar::new()
    }
}

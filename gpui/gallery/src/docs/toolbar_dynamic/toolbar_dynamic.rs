use ndekoui_gpui::prelude::*;

use crate::components::core::toolbar_dynamic::ToolbarDynamic as Toolbar;

pub struct ToolbarDynamic {
    key: Key,
}

component!(ToolbarDynamic);
ndekoui_gpui::default_new!(ToolbarDynamic);

#[allow(dead_code)]
impl ToolbarDynamic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToolbarDynamic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Toolbar::new()
    }
}

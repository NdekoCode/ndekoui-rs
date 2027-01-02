pub mod data;
pub mod work_split;

use ndekoui_gpui::prelude::*;

use self::work_split::WorkSplit;

pub struct AiProduct05 {
    key: Key,
}

component!(AiProduct05);
ndekoui_gpui::default_new!(AiProduct05);

#[allow(dead_code)]
impl AiProduct05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiProduct05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        WorkSplit::new()
    }
}

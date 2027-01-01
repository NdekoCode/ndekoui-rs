use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox04 {
    key: Key,
}

component!(Checkbox04);
ndekoui_gpui::default_new!(Checkbox04);

#[allow(dead_code)]
impl Checkbox04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(Checkbox::new().id(id.clone()).disabled(true))
            .child(
                Label::new()
                    .look(Look::new().peer_data("peer", "disabled", |look| {
                        look.cursor_not_allowed().opacity(0.5)
                    }))
                    .r#for(id)
                    .child("Sync with calendar"),
            )
    }
}

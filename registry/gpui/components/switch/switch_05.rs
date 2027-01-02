use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

fn square_switch_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .descendants("slot=switch-thumb", |look| look.rounded(px(4.0)))
}

pub struct Switch05 {
    key: Key,
}

component!(Switch05);
ndekoui_gpui::default_new!(Switch05);

#[allow(dead_code)]
impl Switch05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(Switch::new().look(square_switch_look()).id(id.clone()))
            .child(
                Label::new()
                    .look(Look::new().sr_only())
                    .r#for(id)
                    .child("Snap to grid"),
            )
    }
}

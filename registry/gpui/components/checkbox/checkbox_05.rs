use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

fn struck_label_look() -> Look {
    Look::new()
        .line_through()
        .text_decoration_color(transparent_black())
        .transition(Moves::COLORS, 150, Curve::OutStrong)
        .peer_data("peer", "checked", |look| {
            look.using(|look, vars| look.text_decoration_color(vars.current()))
        })
}

pub struct Checkbox05 {
    key: Key,
}

component!(Checkbox05);
ndekoui_gpui::default_new!(Checkbox05);

#[allow(dead_code)]
impl Checkbox05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(Checkbox::new().id(id.clone()).default_checked(true))
            .child(
                Label::new()
                    .look(struck_label_look())
                    .r#for(id)
                    .child("Draft the release notes"),
            )
    }
}

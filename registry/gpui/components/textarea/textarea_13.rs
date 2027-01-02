use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea13 {
    key: Key,
}

component!(Textarea13);
ndekoui_gpui::default_new!(Textarea13);

#[allow(dead_code)]
impl Textarea13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().group("group").relative().w_full().max_w_80())
            .child(
                Label::new()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .absolute()
                            .left_1p5()
                            .top_0()
                            .z(10)
                            .translate_y(relative(-0.5))
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .group_data("group", "has-disabled", |look| look.opacity(0.5)),
                    )
                    .r#for(id.clone())
                    .child("Cover letter"),
            )
            .child(Textarea::new().id(id))
    }
}

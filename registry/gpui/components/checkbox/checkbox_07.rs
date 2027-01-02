use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox07 {
    key: Key,
}

component!(Checkbox07);
ndekoui_gpui::default_new!(Checkbox07);

#[allow(dead_code)]
impl Checkbox07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(Checkbox::new().id(id.clone()))
            .child(
                Label::new().r#for(id).child(
                    html::inline().child("I agree to the").child(" ").child(
                        html::anchor()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_ink)
                                    .rounded(theme().radius_sm)
                                    .underline()
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                            )
                            .href("#")
                            .child("terms of service"),
                    ),
                ),
            )
    }
}

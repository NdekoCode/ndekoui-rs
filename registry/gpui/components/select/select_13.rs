use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select13 {
    key: Key,
}

component!(Select13);
ndekoui_gpui::default_new!(Select13);

#[allow(dead_code)]
impl Select13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select13 {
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
                    .child("Framework"),
            )
            .child(
                SelectNative::new()
                    .id(id)
                    .child(
                        SelectOption::new()
                            .value("")
                            .disabled(true)
                            .selected(true)
                            .child("Pick a framework"),
                    )
                    .child(SelectOption::new().value("react").child("React"))
                    .child(SelectOption::new().value("nextjs").child("Next.js"))
                    .child(SelectOption::new().value("astro").child("Astro"))
                    .child(SelectOption::new().value("gatsby").child("Gatsby")),
            )
    }
}

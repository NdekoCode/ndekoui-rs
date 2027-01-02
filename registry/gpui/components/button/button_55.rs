use ndekoui_gpui::icons::DownloadIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

fn slide_look() -> Look {
    Look::new().transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
}

fn label_slide_look() -> Look {
    Look::new()
        .transition_duration(200)
        .group_hover("button", |look| {
            look.translate_x(rems(-0.75))
                .opacity(0.0)
                .transition_duration(150)
        })
}

fn icon_slide_look() -> Look {
    Look::new()
        .translate_x(rems(0.75))
        .opacity(0.0)
        .transition_duration(150)
        .group_hover("button", |look| {
            look.translate_x(px(0.0))
                .opacity(1.0)
                .transition_duration(200)
        })
}

pub struct Button55 {
    key: Key,
}

component!(Button55);
ndekoui_gpui::default_new!(Button55);

#[allow(dead_code)]
impl Button55 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button55 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([slide_look(), label_slide_look()]);
        let look_2 = cn([
            slide_look(),
            icon_slide_look(),
            Look::new()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center(),
        ]);
        Button::new()
            .look(Look::new().overflow_hidden())
            .child(div().look(look).child("Download"))
            .child(
                div()
                    .look(look_2)
                    .data("aria-hidden", true)
                    .child(DownloadIcon::new()),
            )
    }
}

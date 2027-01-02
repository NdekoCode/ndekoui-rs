use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

fn requirement(text: &'static str) -> impl IntoElement {
    let dot = Look::new()
        .absolute()
        .left_0()
        .top_2()
        .size_1()
        .rounded_full()
        .using(|look, vars| look.bg(vars.current()));
    div()
        .look(Look::new().relative().pl(px(18.0)))
        .child(div().look(dot))
        .child(text)
}

pub struct Alert11 {
    key: Key,
}

component!(Alert11);
ndekoui_gpui::default_new!(Alert11);

#[allow(dead_code)]
impl Alert11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Alert11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .items_start()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Alert)
            .child(
                StatusOrb::new()
                    .tone(StatusOrbTone::Error)
                    .size(StatusOrbSize::Sm),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_grow_1()
                            .flex_col()
                            .gap_1()
                            .py_0p5()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("Password does not meet the requirements:"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .role(Role::List)
                            .child(requirement("At least 8 characters"))
                            .child(requirement("At least one special character")),
                    ),
            )
    }
}

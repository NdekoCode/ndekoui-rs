use ndekoui_gpui::motion::SpringOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::spotlight::Spotlight;
use crate::docs::logo::NdekoUiLogo;

const QUICK_SPRING: SpringOptions = SpringOptions::timed(0.01, 0.3);

pub struct SpotlightBasic {
    key: Key,
}

component!(SpotlightBasic);
ndekoui_gpui::default_new!(SpotlightBasic);

#[allow(dead_code)]
impl SpotlightBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpotlightBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .bg(theme().card)
                    .relative()
                    .aspect_ratio(16.0 / 9.0)
                    .h(px(200.0))
                    .rounded(theme().radius_xl),
            )
            .child(
                Spotlight::new()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.4))
                            .blur(px(40.0)),
                    )
                    .size(64.0)
                    .spring_options(QUICK_SPRING),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .absolute()
                            .top_1_2()
                            .left_1_2()
                            .translate(relative(-0.5), relative(-0.5))
                            .rounded(theme().radius_lg)
                            .p_2(),
                    )
                    .child(NdekoUiLogo::new()),
            )
    }
}

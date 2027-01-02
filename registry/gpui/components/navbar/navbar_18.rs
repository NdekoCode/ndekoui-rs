use ndekoui_gpui::icons::{SparklesIcon, UploadIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::app_toggle::AppToggle;
use super::parts::team_switcher::TeamSwitcher;

const TEAMS: [&str; 3] = ["Acme Inc.", "Lumen Labs", "Junon"];

pub struct Navbar18 {
    key: Key,
}

component!(Navbar18);
ndekoui_gpui::default_new!(Navbar18);

#[allow(dead_code)]
impl Navbar18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar18 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_1().items_center().gap_2())
                            .child(TeamSwitcher::new(&TEAMS).default_team(TEAMS[0])),
                    )
                    .child(
                        div()
                            .look(Look::new().max_sm(|look| look.hidden()))
                            .child(AppToggle::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .items_center()
                                    .justify_end()
                                    .gap_2(),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().max_sm(|look| look.aspect_square().px_0()))
                                    .variant(ButtonVariant::Ghost)
                                    .child(UploadIcon::new().look(Look::new().opacity(0.6)))
                                    .child(
                                        div()
                                            .look(Look::new().max_sm(|look| look.sr_only()))
                                            .child("Export"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().max_sm(|look| look.aspect_square().px_0()))
                                    .child(SparklesIcon::new().look(Look::new().opacity(0.6)))
                                    .child(
                                        div()
                                            .look(Look::new().max_sm(|look| look.sr_only()))
                                            .child("Upgrade"),
                                    ),
                            ),
                    ),
            )
    }
}

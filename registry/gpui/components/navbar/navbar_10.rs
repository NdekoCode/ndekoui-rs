use ndekoui_gpui::icons::MicIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::logo::LogoLink;
use super::parts::search_field::SearchField;
use super::parts::theme_toggle::ThemeToggle;

pub struct Navbar10 {
    key: Key,
}

component!(Navbar10);
ndekoui_gpui::default_new!(Navbar10);

#[allow(dead_code)]
impl Navbar10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar10 {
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
                            .gap_2()
                            .sm(|look| look.gap_4()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex_1())
                            .child(LogoLink::new().look(Look::new().w_fit())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex_grow_1().max_sm(|look| look.hidden()))
                            .child(
                                SearchField::new()
                                    .container_look(Look::new().mx_auto().w_full().max_w_80())
                                    .end(
                                        Button::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("Search by voice")
                                            .child(MicIcon::new())
                                            .into_any_element(),
                                    ),
                            ),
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
                                    .variant(ButtonVariant::Ghost)
                                    .href("#")
                                    .child("Community"),
                            )
                            .child(Button::new().href("#").child("Get started"))
                            .child(ThemeToggle::new()),
                    ),
            )
    }
}

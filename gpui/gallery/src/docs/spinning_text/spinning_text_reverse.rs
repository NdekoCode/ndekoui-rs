use ndekoui_gpui::icons::UsersIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::spinning_text::SpinningText;

const COHORT: &str = "Spring cohort";

const SEATS_LEFT: &str = "12";

pub struct SpinningTextReverse {
    key: Key,
}

component!(SpinningTextReverse);
ndekoui_gpui::default_new!(SpinningTextReverse);

#[allow(dead_code)]
impl SpinningTextReverse {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpinningTextReverse {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .size_40()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center(),
            )
            .child(
                SpinningText::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .col_start(1)
                            .row_start(1)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .text(format!("{COHORT} • {SEATS_LEFT} seats left • "))
                    .reverse(true)
                    .duration(16.0)
                    .radius(6.5)
                    .font_size(0.8),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .gem_plate(theme().primary)
                            .col_start(1)
                            .row_start(1)
                            .size(rems(3.5))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .rounded_full(),
                    )
                    .child(UsersIcon::new().look(Look::new().size_6())),
            )
    }
}

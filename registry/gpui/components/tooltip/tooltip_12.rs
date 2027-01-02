use ndekoui_gpui::icons::BookOpenIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

pub struct Tooltip12 {
    key: Key,
}

component!(Tooltip12);
ndekoui_gpui::default_new!(Tooltip12);

#[allow(dead_code)]
impl Tooltip12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new()
                .bg(theme().foreground.opacity(0.04))
                .ring(theme().hairline, theme().border)
                .flex()
                .size_16()
                .items_center()
                .justify_center()
                .rounded(theme().radius_lg),
            focus_ring(),
        ]);
        HoverCard::new()
            .child(
                HoverCardTrigger::new()
                    .look(look)
                    .href("#")
                    .aria_label("Building a design system with tokens and hairlines")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .gem_plate(theme().primary)
                                    .flex()
                                    .size_8()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(BookOpenIcon::new().look(Look::new().size_4())),
                    ),
            )
            .child(
                HoverCardContent::new()
                    .look(Look::new().flex().w_72().flex_col().gap_3())
                    .show_arrow(true)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child("Building a design system with tokens and hairlines"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(
                                        "How to set up colour tokens, one-pixel lines and floating surfaces that read the same in light and dark themes.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(div().child("8 min read"))
                            .child(
                                div()
                                    .look(Look::new())
                                    .data("aria-hidden", true)
                                    .child("·"),
                            )
                            .child(div().child("Updated 2 days ago")),
                    ),
            )
    }
}

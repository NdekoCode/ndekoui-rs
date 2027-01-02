use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};
use crate::components::ui::separator::Separator;

const SETTINGS_SECTIONS: [&str; 3] = ["Members", "Billing", "Security"];

pub struct CardDemo {
    key: Key,
}

component!(CardDemo);
ndekoui_gpui::default_new!(CardDemo);

#[allow(dead_code)]
impl CardDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CardDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Card::new()
            .look(Look::new().w_full().max_w_96())
            .child(
                CardHeader::new()
                    .child(CardTitle::new().child("Website redesign"))
                    .child(CardDescription::new().child("Updated this morning by Lena"))
                    .child(
                        CardAction::new()
                            .child(Badge::new().variant(BadgeVariant::Info).child("In review")),
                    ),
            )
            .child(
                CardContent::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child("New pages for pricing, docs and the changelog."),
            )
            .child(
                CardFooter::new().child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .child("Open project"),
                ),
            )
    }
}

pub struct SeparatorDemo {
    key: Key,
}

component!(SeparatorDemo);
ndekoui_gpui::default_new!(SeparatorDemo);

#[allow(dead_code)]
impl SeparatorDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SeparatorDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("Atlas Studio"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Workspace on the Team plan"),
                    ),
            )
            .child(Separator::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h_4()
                            .items_center()
                            .gap_3(),
                    )
                    .children(
                        SETTINGS_SECTIONS
                            .iter()
                            .enumerate()
                            .map(|(index, section)| {
                                div()
                                    .id(*section)
                                    .look(Look::new().flex().h_full().items_center().gap_3())
                                    .when(index > 0, |parent| {
                                        parent.child(
                                            Separator::new().orientation(Orientation::Vertical),
                                        )
                                    })
                                    .child(div().child(*section))
                            }),
                    ),
            )
    }
}

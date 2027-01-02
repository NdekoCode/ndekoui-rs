use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

#[derive(Clone)]
struct MutualFriend {
    name: &'static str,
}

const MUTUAL_FRIENDS: [MutualFriend; 3] = [
    MutualFriend { name: "Ada Brooks" },
    MutualFriend { name: "Leo Martin" },
    MutualFriend { name: "Zoe Hart" },
];

fn mutual_friends_label_of(count: i32) -> String {
    if count == 1 {
        return "1 mutual friend".to_string();
    }
    format!("{count} mutual friends")
}

pub struct Tooltip11 {
    key: Key,
}

component!(Tooltip11);
ndekoui_gpui::default_new!(Tooltip11);

#[allow(dead_code)]
impl Tooltip11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new()
                .rounded(theme().radius_sm)
                .text_sm()
                .line_height(rems(1.25))
                .font_weight(FontWeight::MEDIUM)
                .hover(|look| look.underline()),
            focus_ring(),
        ]);
        let text = mutual_friends_label_of(MUTUAL_FRIENDS.len() as i32);
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                Avatar::new()
                    .look(Look::new().size_10())
                    .data("aria-hidden", true)
                    .seed("Keith Kennedy"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        HoverCard::new()
                            .child(
                                HoverCardTrigger::new()
                                    .look(look)
                                    .href("#")
                                    .child("Keith Kennedy"),
                            )
                            .child(
                                HoverCardContent::new()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_3())
                                            .child(
                                                Avatar::new()
                                                    .look(Look::new().size_10())
                                                    .data("aria-hidden", true)
                                                    .seed("Keith Kennedy"),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_0p5())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_sm()
                                                                    .line_height(rems(1.25))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child("Keith Kennedy"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("@k.kennedy"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        html::inline()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Designer at")
                                            .child(" ")
                                            .child(
                                                div()
                                                    .look(cn([
                                                        Look::new().font_weight(FontWeight::BOLD),
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM),
                                                    ]))
                                                    .child("Lumen Studio"),
                                            )
                                            .child(
                                                ". Draws interfaces for teams who ship every week.",
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_2())
                                            .child(
                                                div()
                                                    .look(Look::new().flex().children_look(
                                                        |look| {
                                                            look.not_first(|look| look.ml_neg_1p5())
                                                        },
                                                    ))
                                                    .data("aria-hidden", true)
                                                    .children(MUTUAL_FRIENDS.iter().map(
                                                        |friend| {
                                                            Avatar::new()
                                                                .key(friend.name)
                                                                .look(
                                                                    Look::new()
                                                                        .ring(
                                                                            px(2.0),
                                                                            theme().popover,
                                                                        )
                                                                        .size_5(),
                                                                )
                                                                .seed(friend.name)
                                                        },
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(text),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("@k.kennedy"),
                    ),
            )
    }
}

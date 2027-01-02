use ndekoui_gpui::motion::Transition;
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_background::{AnimatedBackground, AnimatedBackgroundItem};

const TRAVEL: Transition = Transition::spring(0.6, 0.2);

#[derive(Clone)]
struct Item {
    id: &'static str,
    title: &'static str,
    description: &'static str,
}

const ITEMS: [Item; 6] = [
    Item {
        id: "inbox",
        title: "Inbox",
        description: "Mentions and replies waiting for you.",
    },
    Item {
        id: "calendar",
        title: "Calendar",
        description: "Every meeting of the team in one week view.",
    },
    Item {
        id: "boards",
        title: "Boards",
        description: "Plan a launch from first idea to release.",
    },
    Item {
        id: "documents",
        title: "Documents",
        description: "Specs and notes that stay next to the work.",
    },
    Item {
        id: "reports",
        title: "Reports",
        description: "Time spent per project, updated each night.",
    },
    Item {
        id: "automations",
        title: "Automations",
        description: "Move a card when a pull request is merged.",
    },
];

pub struct AnimatedCardBackgroundHover {
    key: Key,
}

component!(AnimatedCardBackgroundHover);
ndekoui_gpui::default_new!(AnimatedCardBackgroundHover);

#[allow(dead_code)]
impl AnimatedCardBackgroundHover {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedCardBackgroundHover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let grid = Look::new()
            .grid()
            .grid_cols(2)
            .p_10()
            .md(|look| look.grid_cols(3));
        let cards = ITEMS.into_iter().map(|item| {
            AnimatedBackgroundItem::new()
                .key(item.id)
                .id(format!("card-{}", item.id))
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_y_1().p_4().select_none())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(item.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(item.description),
                        ),
                )
        });
        AnimatedBackground::new()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .rounded(theme().radius_lg),
            )
            .transition(TRAVEL)
            .enable_hover(true)
            .child(div().look(grid).children(cards))
    }
}

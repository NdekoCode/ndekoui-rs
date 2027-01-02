use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::spotlight_cards::{SpotlightCard, SpotlightCards, SpotlightTint};

#[derive(Clone)]
struct Section {
    title: &'static str,
    description: &'static str,
}

const SECTIONS: [Section; 4] = [
    Section {
        title: "Workspace",
        description: "Name, address and the default view for new members",
    },
    Section {
        title: "Members and roles",
        description: "Invite people and decide who can change billing",
    },
    Section {
        title: "Notifications",
        description: "Choose what reaches your inbox and what stays in the app",
    },
    Section {
        title: "Security",
        description: "Two-step sign-in, sessions and allowed domains",
    },
];

fn section_card_of(section: Section) -> AnyElement {
    SpotlightCard::new()
        .look(Look::new().px_4().py_3p5())
        .href("#")
        .child(
            div()
                .look(Look::new().flex().items_center().gap_3())
                .child(
                    div()
                        .look(Look::new().flex().flex_1().flex_col().gap_0p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(section.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(section.description),
                        ),
                )
                .child(
                    ChevronRightIcon::new()
                        .look(Look::new().text_color(theme().muted_foreground).size_4()),
                ),
        )
        .into_any_element()
}

pub struct SpotlightCardsSettings {
    key: Key,
}

component!(SpotlightCardsSettings);
ndekoui_gpui::default_new!(SpotlightCardsSettings);

#[allow(dead_code)]
impl SpotlightCardsSettings {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpotlightCardsSettings {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        SpotlightCards::new()
            .look(
                Look::new()
                    .w_full()
                    .max_w(rems(42.0))
                    .sm(|look| look.grid_cols(2)),
            )
            .tint(SpotlightTint::Neutral)
            .children(SECTIONS.into_iter().map(|item| section_card_of(item)))
    }
}

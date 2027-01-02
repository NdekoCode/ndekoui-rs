use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::BookOpenIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard};

#[derive(Clone)]
struct Guide {
    title: &'static str,
    description: &'static str,
    pages: u32,
}

const GUIDES: [Guide; 2] = [
    Guide {
        title: "Invite your team",
        description: "Send invitations, pick roles and set who can see billing",
        pages: 4,
    },
    Guide {
        title: "Connect a calendar",
        description: "Show meetings beside your tasks and block focus time",
        pages: 1,
    },
];

fn pages_label(count: u32) -> String {
    if count == 1 {
        return "1 page".to_string();
    }
    format!("{count} pages")
}

pub struct HoverCardsTrace {
    key: Key,
}

component!(HoverCardsTrace);
ndekoui_gpui::default_new!(HoverCardsTrace);

#[allow(dead_code)]
impl HoverCardsTrace {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HoverCardsTrace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(36.0))
                    .gap_4()
                    .sm(|look| look.grid_cols(2)),
            )
            .children(GUIDES.into_iter().map(|guide| {
                HoverEffectCard::new()
                    .key(guide.title)
                    .effect(HoverEffect::Trace)
                    .href("#")
                    .title(guide.title)
                    .description(guide.description)
                    .meta(
                        Roots::new()
                            .child(BookOpenIcon::new().look(Look::new().size_3p5()))
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(pages_label(guide.pages)),
                            )
                            .into_any_element(),
                    )
            }))
    }
}

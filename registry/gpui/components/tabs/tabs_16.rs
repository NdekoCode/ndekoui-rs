use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel};
use crate::components::ui::tooltip::{
    Side, Tooltip, TooltipContent, TooltipStore, use_tooltip_handle,
};

use super::parts::hinted_tabs::HintedTabs;

#[derive(Clone)]
struct Panel {
    value: &'static str,
    content: &'static str,
}

const PANELS: [Panel; 3] = [
    Panel {
        value: "overview",
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Panel {
        value: "projects",
        content: "Three active projects, sorted by their latest update.",
    },
    Panel {
        value: "packages",
        content: "Packages published from this workspace, with their latest version.",
    },
];

fn panel_card_look() -> Look {
    Look::new()
        .flex_grow_1()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
}

pub struct Tabs16 {
    key: Key,
}

component!(Tabs16);
ndekoui_gpui::default_new!(Tabs16);

#[allow(dead_code)]
impl Tabs16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tab_hint = use_tooltip_handle::<&'static str>(window, cx);
        let shown = tab_hint.payload();
        Tabs::new()
            .look(Look::new().w_full())
            .default_value("overview")
            .orientation(Orientation::Vertical)
            .child(
                TabsList::new()
                    .look(Look::new().flex_col().self_start())
                    .variant(TabsListVariant::Segmented)
                    .child(HintedTabs::new(tab_hint)),
            )
            .child(
                Tooltip::new().handle(TooltipStore::from(tab_hint)).child(
                    TooltipContent::new()
                        .glide(true)
                        .side(Side::Right)
                        .when_some(shown, |parent, hint| parent.child(hint)),
                ),
            )
            .child(
                div()
                    .look(panel_card_look())
                    .children(PANELS.iter().map(|panel| {
                        TabsPanel::new().key(panel.value).value(panel.value).child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_4()
                                        .py_3()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(panel.content),
                        )
                    })),
            )
    }
}

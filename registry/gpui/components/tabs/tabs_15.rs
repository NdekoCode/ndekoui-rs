use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipStore, use_tooltip_handle};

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

pub struct Tabs15 {
    key: Key,
}

component!(Tabs15);
ndekoui_gpui::default_new!(Tabs15);

#[allow(dead_code)]
impl Tabs15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tab_hint = use_tooltip_handle::<&'static str>(window, cx);
        let shown = tab_hint.payload();
        Tabs::new()
            .look(Look::new().items_center())
            .default_value("overview")
            .child(
                TabsList::new()
                    .variant(TabsListVariant::Segmented)
                    .child(HintedTabs::new(tab_hint)),
            )
            .child(
                Tooltip::new().handle(TooltipStore::from(tab_hint)).child(
                    TooltipContent::new()
                        .glide(true)
                        .when_some(shown, |parent, hint| parent.child(hint)),
                ),
            )
            .child(AnimatedSize::new().children(PANELS.iter().map(|panel| {
                TabsPanel::new().key(panel.value).value(panel.value).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .p_4()
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(panel.content),
                )
            })))
    }
}

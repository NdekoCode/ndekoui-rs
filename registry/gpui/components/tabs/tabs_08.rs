use ndekoui_gpui::icons::{BoxIcon, HouseIcon, PanelsTopLeftIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::Badge;
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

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

fn dimmed_when_inactive_look() -> Look {
    Look::new()
        .opacity(0.5)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_data("tab", "active", |look| look.opacity(1.0))
}

fn count_look() -> Look {
    Look::new()
        .keycap_3d()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .px_1()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().muted_foreground)
        .opacity(0.5)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_data("tab", "active", |look| look.opacity(1.0))
}

pub struct Tabs08 {
    key: Key,
}

component!(Tabs08);
ndekoui_gpui::default_new!(Tabs08);

#[allow(dead_code)]
impl Tabs08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().w_full().min_w_0())
            .default_value("overview")
            .child(
                ScrollArea::new().child(
                    TabsList::new()
                        .look(Look::new().mb_2p5())
                        .variant(TabsListVariant::Segmented)
                        .child(
                            TabsTab::new()
                                .value("overview")
                                .child(HouseIcon::new().look(Look::new().ml_neg_0p5().opacity(0.6)))
                                .child("Overview"),
                        )
                        .child(
                            TabsTab::new()
                                .look(Look::new().group("tab"))
                                .value("projects")
                                .child(
                                    PanelsTopLeftIcon::new()
                                        .look(Look::new().ml_neg_0p5().opacity(0.6)),
                                )
                                .child("Projects")
                                .child(div().look(count_look()).child("3")),
                        )
                        .child(
                            TabsTab::new()
                                .look(Look::new().group("tab"))
                                .value("packages")
                                .child(BoxIcon::new().look(Look::new().ml_neg_0p5().opacity(0.6)))
                                .child("Packages")
                                .child(Badge::new().look(dimmed_when_inactive_look()).child("New")),
                        ),
                ),
            )
            .child(AnimatedSize::new().children(PANELS.iter().map(|panel| {
                TabsPanel::new().key(panel.value).value(panel.value).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_4()
                                .pb_4()
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(panel.content),
                )
            })))
    }
}

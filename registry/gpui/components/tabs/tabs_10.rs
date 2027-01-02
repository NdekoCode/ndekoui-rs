use ndekoui_gpui::icons::{BoxIcon, HouseIcon, Icon, PanelsTopLeftIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

struct Tab {
    value: &'static str,
    label: &'static str,
    icon: Icon,
    content: &'static str,
}

const TABS: [Tab; 3] = [
    Tab {
        value: "overview",
        label: "Overview",
        icon: HouseIcon,
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Tab {
        value: "projects",
        label: "Projects",
        icon: PanelsTopLeftIcon,
        content: "Three active projects, sorted by their latest update.",
    },
    Tab {
        value: "packages",
        label: "Packages",
        icon: BoxIcon,
        content: "Packages published from this workspace, with their latest version.",
    },
];

fn list_look() -> Look {
    Look::new()
        .relative()
        .mb_2p5()
        .flex()
        .w_fit()
        .h_8()
        .overflow_hidden()
        .rounded_full()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn indicator_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .using(|look, vars| {
            look.w(vars.px("active-tab-width"))
                .translate_x(vars.px("active-tab-left"))
        })
        .bg(theme().foreground.opacity(0.06))
        .transition(Moves::MOVE | Moves::SIZE, 200, Curve::OutStrong)
}

fn segment_look() -> Look {
    Look::new()
        .h_full()
        .px_3p5()
        .border_color(theme().foreground.opacity(0.12))
        .not_first(|look| look.hairline_l())
        .first(|look| look.rounded_l_full())
        .last(|look| look.rounded_r_full())
        .focus_visible(|look| look.ring_inset())
        .dark(|look| look.border_color(theme().foreground.opacity(0.15)))
}

pub struct Tabs10 {
    key: Key,
}

component!(Tabs10);
ndekoui_gpui::default_new!(Tabs10);

#[allow(dead_code)]
impl Tabs10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().w_full().min_w_0())
            .default_value("overview")
            .child(
                ScrollArea::new().child(
                    TabsListPrimitive::new()
                        .look(list_look())
                        .children(TABS.iter().map(|tab| {
                            TabsTab::new()
                                .key(tab.value)
                                .look(segment_look())
                                .value(tab.value)
                                .child(
                                    (tab.icon)
                                        .draw()
                                        .look(Look::new().ml_neg_0p5().opacity(0.6))
                                        .into_any_element(),
                                )
                                .child(tab.label)
                        }))
                        .child(TabsIndicatorPrimitive::new().look(indicator_look())),
                ),
            )
            .child(AnimatedSize::new().children(TABS.iter().map(|tab| {
                TabsPanel::new().key(tab.value).value(tab.value).child(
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
                        .child(tab.content),
                )
            })))
    }
}

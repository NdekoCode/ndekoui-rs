use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowUpRightIcon, BookOpenIcon, CodeIcon, Icon};
use ndekoui_gpui::prelude::*;

use crate::components::core::shine_border::{ShineBorder, ShineTrigger};

struct Guide {
    title: &'static str,
    description: &'static str,
    icon: Icon,
}

const GUIDES: [Guide; 2] = [
    Guide {
        title: "Getting started",
        description: "Install the theme and add a first component",
        icon: BookOpenIcon,
    },
    Guide {
        title: "Registry reference",
        description: "Every item, its files and what it depends on",
        icon: CodeIcon,
    },
];

fn guide_card_of(guide: Guide) -> AnyElement {
    let icon = (guide.icon)
        .draw()
        .look(Look::new().size_4())
        .into_any_element();

    html::anchor()
        .look(
            Look::new()
                .group("group")
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .relative()
                .block()
                .rounded(theme().radius_xl)
                .p_4()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
                .transition(Moves::MOVE, 150, Curve::OutStrong)
                .focus_visible(|look| look.outline(px(2.0), theme().ring).outline_offset(px(2.0)))
                .active(|look| look.scale(0.98)),
        )
        .href("#")
        .child(
            div()
                .look(Look::new().flex().items_center().justify_between())
                .child(
                    div()
                        .look(
                            Look::new()
                                .keycap_3d()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .size_8()
                                .items_center()
                                .justify_center()
                                .rounded(theme().radius_lg),
                        )
                        .child(icon),
                )
                .child(
                    ArrowUpRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .transition(Moves::COLORS, 150, Curve::Default)
                            .group_hover("group", |look| look.text_color(theme().foreground)),
                    ),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .mt_3()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(guide.title),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .mt_0p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(guide.description),
        )
        .child(
            ShineBorder::new()
                .trigger(ShineTrigger::Hover)
                .duration(0.9),
        )
        .into_any_element()
}

pub struct ShineBorderHover {
    key: Key,
}

component!(ShineBorderHover);
ndekoui_gpui::default_new!(ShineBorderHover);

#[allow(dead_code)]
impl ShineBorderHover {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ShineBorderHover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(36.0))
                    .gap_3()
                    .p_4()
                    .sm(|look| look.grid_cols(2)),
            )
            .children(GUIDES.into_iter().map(|item| guide_card_of(item)))
    }
}

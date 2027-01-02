use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::progressive_blur::{ProgressiveBlur, ProgressiveBlurDirection};

#[derive(Clone)]
struct Release {
    version: &'static str,
    change: &'static str,
}

impl Release {
    const fn new(version: &'static str, change: &'static str) -> Self {
        Self { version, change }
    }
}

const RELEASES: [Release; 12] = [
    Release::new("2.14", "Pinned views in the sidebar"),
    Release::new("2.13", "Faster search across projects"),
    Release::new("2.12", "Bulk edit for due dates"),
    Release::new("2.11", "Comments on single cells"),
    Release::new("2.10", "Calendar sync every five minutes"),
    Release::new("2.9", "Keyboard shortcuts for labels"),
    Release::new("2.8", "Archived projects stay searchable"),
    Release::new("2.7", "Exports keep your filters"),
    Release::new("2.6", "Weekly digest by email"),
    Release::new("2.5", "Mentions in task descriptions"),
    Release::new("2.4", "Smaller downloads on mobile"),
    Release::new("2.3", "Dark theme for printed reports"),
];

const TOP_LEVELS: &[f64] = &[0.5, 1.0, 2.0, 4.0];

const BOTTOM_LEVELS: &[f64] = &[0.5, 1.0, 2.0, 4.0, 8.0, 16.0];

fn row_of(release: Release) -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .items_baseline()
                .gap_3()
                .py_2()
                .text_size(px(13.0)),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .w_9()
                        .flex_shrink_0()
                        .font_family(MONO)
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(release.version),
        )
        .child(
            div()
                .look(Look::new().text_color(theme().foreground))
                .child(release.change),
        )
        .into_any_element()
}

pub struct ProgressiveBlurScroll {
    key: Key,
}

component!(ProgressiveBlurScroll);
ndekoui_gpui::default_new!(ProgressiveBlurScroll);

#[allow(dead_code)]
impl ProgressiveBlurScroll {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProgressiveBlurScroll {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .h(px(300.0))
                    .w_full()
                    .max_w_80()
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .h_full()
                            .overflow_y_scroll()
                            .rounded(theme().radius_xl)
                            .px_4()
                            .pt_10()
                            .pb_20()
                            .focus_visible(|look| {
                                look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                            }),
                    )
                    .role(Role::List)
                    .tabindex(0)
                    .aria_label("Change log")
                    .children(RELEASES.into_iter().map(|item| row_of(item))),
            )
            .child(
                ProgressiveBlur::new()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top_0()
                            .h_10(),
                    )
                    .direction(ProgressiveBlurDirection::Top)
                    .blur_levels(TOP_LEVELS),
            )
            .child(
                ProgressiveBlur::new()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h_20(),
                    )
                    .direction(ProgressiveBlurDirection::Bottom)
                    .blur_levels(BOTTOM_LEVELS),
            )
    }
}

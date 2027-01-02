use gpui::Role;
use ndekoui_gpui::icons::RefreshCwIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::border_beam::BorderBeam;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn status_of(is_syncing: bool) -> &'static str {
    if is_syncing {
        return "Syncing 1,204 files from the shared drive";
    }
    "Sync paused, 316 files left"
}

fn action_of(is_syncing: bool) -> &'static str {
    if is_syncing {
        return "Pause sync";
    }
    "Resume sync"
}

pub struct BorderBeamSync {
    key: Key,
}

component!(BorderBeamSync);
ndekoui_gpui::default_new!(BorderBeamSync);

#[allow(dead_code)]
impl BorderBeamSync {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BorderBeamSync {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_syncing = use_signal(window, cx, || true);
        let toggle_sync = move |_| is_syncing.toggle();
        let status = status_of(is_syncing());
        let action = action_of(is_syncing());

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .flex()
                    .w_full()
                    .max_w_96()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(RefreshCwIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Design library"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Status)
                            .child(status),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(toggle_sync)
                    .child(action),
            )
            .child(BorderBeam::new().active(is_syncing()).duration(5.0))
    }
}

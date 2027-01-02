pub mod data;
pub mod motion_parts;
pub mod toast_tiles;

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::toast_tiles::{ArchiveTile, EstimateTile, ExportTile, InviteTile};

pub struct Notifications02 {
    key: Key,
}

component!(Notifications02);
ndekoui_gpui::default_new!(Notifications02);

#[allow(dead_code)]
impl Notifications02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notifications02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .px_4()
                    .py_8()
                    .sm(|look| look.px_8().py_10()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(48.0)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Toasts"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .mt_0p5()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                "Each toast states what happened, and a failure also says why",
                                            ),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| toast::dismiss_all())
                                    .child("Dismiss all"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_6()
                                    .grid()
                                    .gap_4()
                                    .sm(|look| look.grid_cols(2)),
                            )
                            .child(InviteTile::new())
                            .child(EstimateTile::new())
                            .child(ExportTile::new())
                            .child(ArchiveTile::new()),
                    ),
            )
    }
}

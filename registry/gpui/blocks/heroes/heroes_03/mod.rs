pub mod data;
pub mod issue_preview;
pub mod waitlist_form;

use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

use self::data::HERO;
use self::issue_preview::IssuePreview;
use self::waitlist_form::WaitlistForm;

pub struct Heroes03 {
    key: Key,
}

component!(Heroes03);
ndekoui_gpui::default_new!(Heroes03);

#[allow(dead_code)]
impl Heroes03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .grid()
                            .max_w(rems(72.0))
                            .items_center()
                            .gap_12()
                            .lg(|look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Rem(24.0)])
                                    .gap_16()
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .max_w(rems(36.0))
                                    .flex_col()
                                    .items_start()
                                    .gap_6(),
                            )
                            .child(
                                Badge::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .h_6()
                                            .px_2(),
                                    )
                                    .variant(BadgeVariant::Secondary)
                                    .child(HERO.eyebrow),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(rems(2.25))
                                            .line_height(rems(2.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| {
                                                look.text_size(rems(3.0)).line_height(relative(1.0))
                                            }),
                                    )
                                    .child(HERO.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(HERO.description),
                            )
                            .child(WaitlistForm::new()),
                    )
                    .child(
                        div()
                            .look(Look::new().hidden().lg(|look| look.block()))
                            .child(IssuePreview::new()),
                    ),
            )
    }
}

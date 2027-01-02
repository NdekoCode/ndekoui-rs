pub mod brand_mark;
pub mod copy_email;
pub mod data;
pub mod language_select;
pub mod sitemap;

use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use self::brand_mark::QuillmintMark;
use self::copy_email::CopyEmail;
use self::data::BRAND;
use self::language_select::LanguageSelect;
use self::sitemap::Sitemap;

pub struct Footers04 {
    key: Key,
}

component!(Footers04);
ndekoui_gpui::default_new!(Footers04);

#[allow(dead_code)]
impl Footers04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Footers04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .pt(rems(3.5))
                    .pb_8()
                    .sm(|look| look.px_6().pt_16())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .sm(|look| look.gap(rems(3.5))),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_8().lg(|look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Fr(2.4)])
                                    .gap_16()
                            }))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_start().gap_6())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_3())
                                            .child(
                                                html::anchor()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .self_start()
                                                            .rounded(theme().radius_md)
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .focus_visible(|look| {
                                                                look.ring(
                                                                    px(3.0),
                                                                    theme().ring.opacity(0.25),
                                                                )
                                                            }),
                                                    )
                                                    .href("#")
                                                    .child(QuillmintMark::new())
                                                    .child(BRAND.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .max_w_80()
                                                            .text_size(px(13.0)),
                                                    )
                                                    .child(BRAND.tagline),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(BRAND.contact_label),
                                            )
                                            .child(CopyEmail::new().email(BRAND.email)),
                                    ),
                            )
                            .child(Sitemap::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col_reverse()
                                    .gap_4()
                                    .sm(|look| look.flex_row().items_center().justify_between()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(BRAND.copyright),
                            )
                            .child(LanguageSelect::new()),
                    ),
            )
    }
}

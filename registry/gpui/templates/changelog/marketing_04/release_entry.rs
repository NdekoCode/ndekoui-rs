use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chip::Chip;

use super::data::{Release, TagStyle, tag_style_of};

fn entry_look() -> Look {
    Look::new()
        .grid()
        .gap_3()
        .rounded(theme().radius_lg)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .md(|look| {
            look.grid_columns(&[Track::Rem(10.0), Track::Fr(1.0)])
                .gap_8()
        })
}

fn bullet_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.25))
        .size_1()
        .flex_shrink_0()
        .using(|look, vars| look.translate_y(vars.em(-0.2)))
        .rounded_full()
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn month_of(month: &str) -> &'static str {
    let number: usize = month.parse().unwrap_or(1);
    let index = number.saturating_sub(1);
    let name = MONTHS.get(index);
    name.copied().unwrap_or_default()
}

fn readable_date_of(iso_date: &str) -> String {
    let mut parts = iso_date.split('-');
    let year = parts.next().unwrap_or_default();
    let month = parts.next().unwrap_or_default();
    let day = parts.next().unwrap_or_default();
    let month_name = month_of(month);
    let day_number: u32 = day.parse().unwrap_or(1);
    format!("{day_number} {month_name} {year}")
}

pub fn release_anchor_of(version: &str) -> String {
    format!("marketing-04-release-{version}")
}

pub struct ReleaseEntry {
    key: Key,
    release: Release,
}

component!(ReleaseEntry);

#[allow(dead_code)]
impl ReleaseEntry {
    #[track_caller]
    pub fn new(release: Release) -> Self {
        Self {
            key: Key::here(),
            release,
        }
    }
}

impl RenderOnce for ReleaseEntry {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { release, .. } = self;

        let readable_date = readable_date_of(release.date);
        let anchor = release_anchor_of(release.version);
        let tag_styles: Vec<TagStyle> = release.tags.iter().map(|tag| tag_style_of(*tag)).collect();
        html::tag()
            .look(entry_look())
            .id(anchor)
            .tabindex(-1)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .gap_3()
                            .md(|look| look.flex_col().gap_1()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(readable_date),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("Version {}", release.version)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child(release.title),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_1p5())
                                    .role(Role::List)
                                    .aria_label("Kind of change")
                                    .children(tag_styles.into_iter().map(|tag_style| {
                                        div()
                                            .id(tag_style.label)
                                            .look(Look::new().flex().min_h_6().items_center())
                                            .child(
                                                Chip::new()
                                                    .color(css_color(tag_style.color))
                                                    .child(tag_style.label),
                                            )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w(rems(42.0))
                                    .text_sm()
                                    .line_height(relative(1.625)),
                            )
                            .child(release.summary),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5().text_size(px(13.0)))
                            .role(Role::List)
                            .children(release.changes.iter().map(|change| {
                                div()
                                    .id(*change)
                                    .look(Look::new().flex().items_baseline().gap_2p5())
                                    .child(div().look(bullet_look()).data("aria-hidden", true))
                                    .child(*change)
                            })),
                    ),
            )
    }
}

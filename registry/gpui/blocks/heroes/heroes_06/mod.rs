pub mod data;
pub mod install_chip;
pub mod live_run;
pub mod run_script;

use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_rotate::WordRotate;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::HERO;
use self::install_chip::InstallChip;
use self::live_run::LiveRun;

const WORD_INTERVAL_S: f64 = 2.8;

fn announcement_link_look() -> Look {
    Look::new()
        .group("group")
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .max_w_full()
        .items_center()
        .gap_2()
        .rounded_full()
        .py_1()
        .pl_1()
        .pr_3()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn announcement_chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .group_hover("group", |look| look.translate_x(rems(0.125)))
}

fn title_words() -> Vec<String> {
    let words = HERO.title_words.iter().map(|word| word.to_string());
    words.collect()
}

pub struct Heroes06 {
    key: Key,
}

component!(Heroes06);
ndekoui_gpui::default_new!(Heroes06);

#[allow(dead_code)]
impl Heroes06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);

        div().look(Look::new().container()).child(
            div()
                .look(
                    Look::new()
                        .mx_auto()
                        .grid()
                        .max_w(rems(72.0))
                        .items_center()
                        .gap_12()
                        .px_4()
                        .py_16()
                        .at_container(px(672.0), |look| look.px_6().py_24())
                        .at_container(px(896.0), |look| {
                            look.grid_columns(&[Track::Fr(1.0), Track::Rem(24.0)])
                                .gap_16()
                        }),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_w_0()
                                .flex_col()
                                .items_start()
                                .gap_6(),
                        )
                        .child(
                            html::anchor()
                                .look(announcement_link_look())
                                .href(HERO.announcement.href)
                                .child(
                                    Badge::new()
                                        .look(Look::new().rounded_full())
                                        .child(HERO.announcement.label),
                                )
                                .child(
                                    div()
                                        .look(Look::new().truncate())
                                        .child(HERO.announcement.text),
                                )
                                .child(ChevronRightIcon::new().look(announcement_chevron_look())),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(rems(2.25))
                                        .line_height(rems(2.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .balance()
                                        .at_container(px(672.0), |look| {
                                            look.text_size(rems(3.0)).line_height(relative(1.0))
                                        }),
                                )
                                .child(HERO.title_start)
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().primary_ink).w_full())
                                        .child(
                                            WordRotate::new()
                                                .words(title_words())
                                                .interval(WORD_INTERVAL_S)
                                                .paused(should_reduce_motion())
                                                .accessible_text(HERO.title_spoken),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .max_w(rems(36.0))
                                        .text_base()
                                        .line_height(rems(1.5)),
                                )
                                .child(HERO.description),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_wrap().gap_2())
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Lg)
                                        .href("#")
                                        .child(HERO.primary_action)
                                        .child(ArrowRightIcon::new()),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Lg)
                                        .variant(ButtonVariant::Outline)
                                        .href("#")
                                        .child(HERO.secondary_action),
                                ),
                        )
                        .child(InstallChip::new().command(HERO.command)),
                )
                .child(LiveRun::new()),
        )
    }
}

pub mod cell_mark;
pub mod comparison;
pub mod comparison_table;
pub mod data;
pub mod differences_switch;
pub mod plan_accordions;

use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::live_region::LiveRegion;

use self::comparison::filter_summary_of;
use self::comparison_table::ComparisonTable;
use self::data::{PlanId, SECTION};
use self::differences_switch::DifferencesSwitch;
use self::plan_accordions::PlanAccordions;

const OPEN_AT_START: [PlanId; 1] = [PlanId::Studio];

const LOOP_AFTER_MS: f64 = 2600.0;

fn open_at_start() -> Vec<PlanId> {
    OPEN_AT_START.to_vec()
}

pub struct Pricing06 {
    key: Key,
}

component!(Pricing06);
ndekoui_gpui::default_new!(Pricing06);

#[allow(dead_code)]
impl Pricing06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pricing06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_only_differences = use_signal(window, cx, || false);
        let open_plans = use_signal(window, cx, open_at_start);
        let announcement = use_signal(window, cx, String::new);
        let change_only_differences = {
            let announcement = announcement.clone();
            let is_only_differences = is_only_differences.clone();
            move |is_on: bool| {
                is_only_differences.set(is_on);
                announcement.set(filter_summary_of(is_on));
            }
        };
        let start_over = {
            let is_only_differences = is_only_differences.clone();
            let open_plans = open_plans.clone();
            move || {
                is_only_differences.set(false);
                open_plans.set(open_at_start());
            }
        };
        let steps = vec![
            AutoplayStep::new(2200.0, {
                let is_only_differences = is_only_differences.clone();
                move || is_only_differences.set(true)
            }),
            AutoplayStep::new(1700.0, {
                let open_plans = open_plans.clone();
                move || open_plans.set(vec![PlanId::Agency])
            }),
            AutoplayStep::new(2600.0, {
                let is_only_differences = is_only_differences.clone();
                move || is_only_differences.set(false)
            }),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_on = is_only_differences();
        let shown_plans = open_plans();
        let message = announcement();
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(64.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24()),
                        Look::new().min_h(kept.min_height()),
                    ]))
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.description),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(768.0), |look| look.block()),
                            )
                            .child(
                                ComparisonTable::new()
                                    .is_only_differences(is_on)
                                    .on_only_differences_change({
                                        let change_only_differences =
                                            change_only_differences.clone();
                                        move |next: bool| change_only_differences(next)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .at_container(px(768.0), |look| look.hidden()),
                            )
                            .child(
                                DifferencesSwitch::new()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .rounded(theme().radius_xl)
                                            .px_4()
                                            .py_3(),
                                    )
                                    .is_on(is_on)
                                    .on_change(move |next: bool| change_only_differences(next)),
                            )
                            .child(
                                PlanAccordions::new(shown_plans)
                                    .is_only_differences(is_on)
                                    .on_open_plans_change(move |plans: Vec<PlanId>| {
                                        open_plans.set(plans)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SECTION.footnote),
                    )
                    .child(autoplay.probe())
                    .child(kept.probe()),
            )
            .child(LiveRegion::new().message(message))
    }
}

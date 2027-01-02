pub mod cohort_model;
pub mod cohort_panel;
pub mod cohort_table;
pub mod data;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::cohort_model::shade_style_of;
use self::cohort_panel::CohortPanel;
use self::cohort_table::CohortTable;
use self::data::{COHORTS, DISPLAY_MODES, DisplayMode, INITIAL_SELECTION, REPORT};

fn report_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

const LEGEND_STOPS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

fn mode_of(value: &str) -> Option<DisplayMode> {
    let option = DISPLAY_MODES.iter().find(|option| option.value == value)?;
    Some(option.id)
}

fn value_of(mode: DisplayMode) -> &'static str {
    let option = DISPLAY_MODES.iter().find(|option| option.id == mode);
    let Some(option) = option else {
        return "";
    };
    option.value
}

fn cohort_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 weekly cohort".to_string();
    }
    format!("{count} weekly cohorts")
}

struct ShadeLegend {
    key: Key,
}

component!(ShadeLegend);

impl ShadeLegend {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ShadeLegend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(div().child("0%"))
            .child(
                div()
                    .look(Look::new().flex().gap_0p5())
                    .data("aria-hidden", true)
                    .children(LEGEND_STOPS.into_iter().map(|stop| {
                        div().id(stop.to_string()).look(cn([
                            shade_style_of(stop),
                            Look::new()
                                .ring(theme().hairline, theme().foreground.opacity(0.05))
                                .size_3()
                                .rounded(px(3.0)),
                        ]))
                    })),
            )
            .child(div().child("100% still subscribed"))
    }
}

pub struct Dashboards04 {
    key: Key,
}

component!(Dashboards04);
ndekoui_gpui::default_new!(Dashboards04);

#[allow(dead_code)]
impl Dashboards04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dashboards04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || DisplayMode::Percent);
        let selection = use_signal(window, cx, || INITIAL_SELECTION);
        let cohort_count = cohort_count_label_of(COHORTS.len());
        let mode_value = value_of(mode());
        let pick_mode = {
            let mode = mode.clone();
            move |value: String| {
                let Some(picked) = mode_of(&value) else {
                    return;
                };
                mode.set(picked);
            }
        };
        let grid_look = cn([
            report_surface_look(),
            Look::new()
                .flex()
                .min_w_0()
                .flex_col()
                .gap_3()
                .p_3()
                .sm(|look| look.p_4()),
        ]);
        let panel_look = cn([report_surface_look(), Look::new().p_4()]);
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_4()
                            .py_3()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_wrap()
                                    .items_baseline()
                                    .gap_x_2()
                                    .gap_y_0p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(REPORT.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("{} · {cohort_count}", REPORT.workspace)),
                            ),
                    )
                    .child(
                        div().look(Look::new().ml_auto()).child(
                            Tabs::new()
                                .value(mode_value)
                                .on_value_change(pick_mode)
                                .child(
                                    TabsList::new()
                                        .variant(TabsListVariant::Segmented)
                                        .aria_label("Show cells as")
                                        .children(DISPLAY_MODES.iter().map(|option| {
                                            TabsTab::new()
                                                .key(option.value)
                                                .value(option.value)
                                                .child(option.label)
                                        })),
                                ),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .grid()
                            .w_full()
                            .max_w(rems(72.0))
                            .gap_4()
                            .px_4()
                            .py_5()
                            .md(|look| look.px_6())
                            .lg(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(17.0)])),
                    )
                    .child(
                        div()
                            .look(grid_look)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_x_3()
                                            .gap_y_1()
                                            .px_1(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Still subscribed, by sign-up week"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Illustrative figures"),
                                    ),
                            )
                            .child(CohortTable::new(mode(), selection()).on_select({
                                let selection = selection.clone();
                                move |next| selection.set(next)
                            }))
                            .child(div().look(Look::new().px_1()).child(ShadeLegend::new())),
                    )
                    .child(
                        div()
                            .look(panel_look)
                            .role(Role::Region)
                            .aria_label("Selected cohort")
                            .child(CohortPanel::new(selection())),
                    ),
            )
    }
}

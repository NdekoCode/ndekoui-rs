use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::wash::Wash;

use super::cell_mark::CellMark;
use super::comparison::{action_variant_of, format_price, visible_rows_of};
use super::data::{GROUPS, Group, PLANS, Plan, PlanId, Row};

fn accordion_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn plan_value_of(plan: PlanId) -> &'static str {
    match plan {
        PlanId::Solo => "solo",
        PlanId::Studio => "studio",
        PlanId::Agency => "agency",
    }
}

fn plan_id_of(value: &str) -> Option<PlanId> {
    let plan = PLANS.iter().find(|plan| plan_value_of(plan.id) == value)?;
    Some(plan.id)
}

fn row_key_of(row: &&'static Row) -> &'static str {
    row.id
}

fn price_line_of(plan: &Plan) -> String {
    let price = format_price(plan.price);
    let price_note = plan.price_note;
    format!("{price} {price_note}")
}

fn values_of(plans: &[PlanId]) -> Vec<String> {
    let values = plans.iter().map(|plan| plan_value_of(*plan));
    values.map(str::to_string).collect()
}

struct PlanRow {
    key: Key,
    row: &'static Row,
    plan: &'static Plan,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(PlanRow);

impl PlanRow {
    #[track_caller]
    pub fn new(
        row: &'static Row,
        plan: &'static Plan,
        presence: PresenceRow,
        motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            row,
            plan,
            presence,
            motion,
        }
    }
}

impl RenderOnce for PlanRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            plan,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let cell = row.cells.of(plan.id);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .py_1p5(),
                    )
                    .child(div().look(Look::new().min_w_0()).child(row.feature))
                    .child(
                        div()
                            .look(Look::new().flex_shrink_0().text_right())
                            .child(CellMark::new(cell)),
                    ),
            )
            .carried(presence)
    }
}

struct PlanGroup {
    key: Key,
    group: &'static Group,
    plan: &'static Plan,
    is_only_differences: bool,
    motion: PresenceMotion,
}

roots!(PlanGroup);

impl PlanGroup {
    #[track_caller]
    pub fn new(group: &'static Group, plan: &'static Plan, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            group,
            plan,
            is_only_differences: false,
            motion,
        }
    }

    pub fn is_only_differences(mut self, is_only_differences: bool) -> Self {
        self.is_only_differences = is_only_differences;
        self
    }
}

impl RenderRoots for PlanGroup {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            group,
            plan,
            is_only_differences,
            motion,
            ..
        } = self;

        let rows = visible_rows_of(group, is_only_differences);
        let has_rows = !rows.is_empty();
        let title = use_presence(window, cx, has_rows, motion);
        let list = use_presence_list(window, cx, &rows, row_key_of, PresenceMode::Sync);
        let shown_rows = list.rows();
        Roots::new()
            .when(title.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().foreground)
                                .overflow_hidden()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                            title.look(),
                        ]))
                        .child(
                            div()
                                .look(Look::new().block().pt_3().pb_1())
                                .child(group.title),
                        )
                        .carried(title),
                )
            })
            .child(
                div()
                    .look(Look::new().text_color(theme().foreground).flex().flex_col())
                    .role(Role::List)
                    .children(shown_rows.into_iter().map(|row| {
                        PlanRow::new(row.item, plan, row.presence, motion).key(row.key)
                    })),
            )
    }
}

pub struct PlanAccordions {
    key: Key,
    is_only_differences: bool,
    open_plans: Vec<PlanId>,
    on_open_plans_change: EventHandler<Vec<PlanId>>,
}

component!(PlanAccordions);

#[allow(dead_code)]
impl PlanAccordions {
    #[track_caller]
    pub fn new(open_plans: Vec<PlanId>) -> Self {
        Self {
            key: Key::here(),
            is_only_differences: false,
            open_plans,
            on_open_plans_change: Callback::new(|_| {}),
        }
    }

    pub fn is_only_differences(mut self, is_only_differences: bool) -> Self {
        self.is_only_differences = is_only_differences;
        self
    }

    pub fn on_open_plans_change(
        mut self,
        on_open_plans_change: impl Fn(Vec<PlanId>) + 'static,
    ) -> Self {
        self.on_open_plans_change = Callback::new(on_open_plans_change);
        self
    }
}

impl RenderOnce for PlanAccordions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_only_differences,
            open_plans,
            on_open_plans_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let value = values_of(&open_plans);
        let change_open_plans = move |values: Vec<String>| {
            let plans = values.iter().filter_map(|value| plan_id_of(value));
            let ids = plans.collect::<Vec<_>>();
            on_open_plans_change.call(ids);
        };
        Accordion::new()
            .look(accordion_look())
            .value(value)
            .on_value_change(change_open_plans)
            .children(PLANS.iter().map(|plan| {
                AccordionItem::new()
                    .key(plan.name)
                    .look(Look::new().relative().px_4())
                    .value(plan_value_of(plan.id))
                    .when(plan.is_featured, |parent| parent.child(Wash::new()))
                    .child(
                        AccordionTrigger::new().look(Look::new().py_4()).child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                .child(
                                    div()
                                        .look(Look::new().text_sm().line_height(rems(1.25)))
                                        .child(plan.name),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::NORMAL)
                                                .tabular(),
                                        )
                                        .child(price_line_of(plan)),
                                ),
                        ),
                    )
                    .child(
                        AccordionContent::new()
                            .look(Look::new().pb_4().text_size(px(13.0)))
                            .children(GROUPS.iter().flat_map(|group| {
                                PlanGroup::new(group, plan, motion)
                                    .key(group.id)
                                    .is_only_differences(is_only_differences)
                                    .roots(window, cx)
                            }))
                            .child(
                                Button::new()
                                    .look(Look::new().mt_4())
                                    .size(ButtonSize::Sm)
                                    .variant(action_variant_of(plan))
                                    .href("#")
                                    .child(plan.action),
                            ),
                    )
            }))
    }
}

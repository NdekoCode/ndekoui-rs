use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;

use super::data::{Health, Lead};
use super::health_figures::{Totals, WorkstreamRow, percent_amount_of};

fn table_grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_3()
        .px_4()
        .sm(|look| {
            look.grid_columns(&[
                Track::Fr(1.3),
                Track::Fr(1.0),
                Track::Rem(2.75),
                Track::Rem(2.75),
                Track::Rem(3.5),
                Track::AtLeast(5.5, 1.0),
                Track::Rem(6.0),
            ])
        })
}

fn wide_cell_look() -> Look {
    Look::new().hidden().sm(|look| look.flex())
}

fn figure_cell_look() -> Look {
    Look::new()
        .hidden()
        .justify_end()
        .text_size(px(13.0))
        .sm(|look| look.flex())
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ROW_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const MOVE_MS: u64 = 300;

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_VARIANTS
}

fn first_name_of(lead: &Lead) -> &'static str {
    let mut words = lead.name.split(' ');
    let first_name = words.next();
    first_name.unwrap_or(lead.name)
}

fn quiet_look_of(is_quiet: bool) -> Look {
    if is_quiet {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new()
}

fn fill_style_of(share: f64) -> Look {
    let hidden_share = 1.0 - share;
    Look::new()
        .translate_x(relative(-hidden_share as f32))
        .transition(Moves::MOVE, MOVE_MS, Curve::InOutStrong)
}

fn phone_line_of(row: &WorkstreamRow) -> String {
    let lead_first_name = first_name_of(row.lead);
    format!("{} of {} done · {lead_first_name}", row.done, row.planned)
}

struct Figure {
    key: Key,
    value: u32,
    is_quiet: bool,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0,
            is_quiet: false,
        }
    }

    pub fn value(mut self, value: u32) -> Self {
        self.value = value;
        self
    }

    pub fn is_quiet(mut self, is_quiet: bool) -> Self {
        self.is_quiet = is_quiet;
        self
    }
}

impl RenderOnce for Figure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, is_quiet, ..
        } = self;

        let shown = f64::from(value);
        let look = quiet_look_of(is_quiet);
        MotionNumber::new().look(look).value(shown)
    }
}

struct ProgressCell {
    key: Key,
    share: f64,
}

component!(ProgressCell);

impl ProgressCell {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }
}

impl RenderOnce for ProgressCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { share, .. } = self;

        let share_amount = percent_amount_of(share);
        let fill_style = fill_style_of(share);
        let look = cn([wide_cell_look(), Look::new().items_center().gap_2()]);
        div()
            .look(look)
            .role(Role::Cell)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.08))
                            .relative()
                            .block()
                            .h_1()
                            .min_w_0()
                            .flex_1()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .child(
                        div().look(cn([
                            Look::new()
                                .bg(theme().primary)
                                .absolute()
                                .inset_0()
                                .rounded_full(),
                            fill_style,
                        ])),
                    ),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_9()
                            .justify_end()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .value(share_amount)
                    .suffix("%"),
            )
    }
}

struct LeadCell {
    key: Key,
    lead: &'static Lead,
}

component!(LeadCell);

impl LeadCell {
    #[track_caller]
    pub fn new(lead: &'static Lead) -> Self {
        Self {
            key: Key::here(),
            lead,
        }
    }
}

impl RenderOnce for LeadCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lead, .. } = self;

        let look = cn([
            wide_cell_look(),
            Look::new().min_w_0().items_center().gap_2(),
        ]);
        let first_name = first_name_of(lead);
        div()
            .look(look)
            .role(Role::Cell)
            .child(Avatar::new().look(Look::new().size_6()).seed(lead.name))
            .child(
                div()
                    .look(Look::new().truncate().text_size(px(13.0)))
                    .child(first_name),
            )
    }
}

struct HealthChip {
    key: Key,
    health: Health,
}

component!(HealthChip);

impl HealthChip {
    #[track_caller]
    pub fn new(health: Health) -> Self {
        Self {
            key: Key::here(),
            health,
        }
    }
}

impl RenderOnce for HealthChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { health, .. } = self;

        let meta = health.meta();
        Chip::new()
            .color(css_color(meta.color))
            .child(
                div()
                    .look(
                        Look::new()
                            .size_1p5()
                            .rounded_full()
                            .using(|look, vars| look.bg(vars.color("chip"))),
                    )
                    .data("aria-hidden", true),
            )
            .child(meta.label)
    }
}

struct WorkstreamItem {
    key: Key,
    row: WorkstreamRow,
    presence: PresenceRow,
    row_variants: PresenceMotion,
}

component!(WorkstreamItem);

impl WorkstreamItem {
    #[track_caller]
    pub fn new(row: WorkstreamRow, presence: PresenceRow, row_variants: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            row,
            presence,
            row_variants,
        }
    }
}

impl RenderOnce for WorkstreamItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            presence,
            row_variants,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, row_variants);
        let is_block_free = row.blocked == 0;
        let phone_line = phone_line_of(&row);
        let row_look = cn([table_grid_look(), Look::new().min_h_12().py_2p5()]);
        div()
            .look(presence.look())
            .child(
                div()
                    .look(row_look)
                    .role(Role::Row)
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .role(Role::Cell)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(row.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular()
                                            .sm(|look| look.hidden()),
                                    )
                                    .child(phone_line),
                            ),
                    )
                    .child(LeadCell::new(row.lead))
                    .child(
                        div()
                            .look(figure_cell_look())
                            .role(Role::Cell)
                            .child(Figure::new().value(row.done)),
                    )
                    .child(
                        div()
                            .look(figure_cell_look())
                            .role(Role::Cell)
                            .child(Figure::new().value(row.open)),
                    )
                    .child(
                        div()
                            .look(figure_cell_look())
                            .role(Role::Cell)
                            .child(Figure::new().value(row.blocked).is_quiet(is_block_free)),
                    )
                    .child(ProgressCell::new().share(row.share))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .justify_end()
                                    .sm(|look| look.justify_start()),
                            )
                            .role(Role::Cell)
                            .child(HealthChip::new(row.health)),
                    ),
            )
            .carried(presence)
    }
}

pub struct WorkstreamTable {
    key: Key,
    rows: Vec<WorkstreamRow>,
    totals: Option<Totals>,
    is_empty: bool,
    children: Vec<AnyElement>,
}

component!(WorkstreamTable);

#[allow(dead_code)]
impl WorkstreamTable {
    #[track_caller]
    pub fn new(rows: Vec<WorkstreamRow>) -> Self {
        Self {
            key: Key::here(),
            rows,
            totals: None,
            is_empty: false,
            children: Vec::new(),
        }
    }

    pub fn totals(mut self, totals: Option<Totals>) -> Self {
        self.totals = totals;
        self
    }

    pub fn is_empty(mut self, is_empty: bool) -> Self {
        self.is_empty = is_empty;
        self
    }
}

impl ParentElement for WorkstreamTable {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for WorkstreamTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rows,
            totals,
            is_empty,
            children,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let row_variants = row_variants_of(reduces_motion);
        let list = use_presence_list(
            window,
            cx,
            &rows,
            |row: &WorkstreamRow| row.id,
            PresenceMode::Sync,
        );
        let items = list.rows();
        let header_look = cn([
            table_grid_look(),
            Look::new()
                .hairline_b()
                .border_color(theme().border)
                .text_color(theme().muted_foreground)
                .h_9()
                .text_xs()
                .line_height(rems(1.0))
                .font_weight(FontWeight::MEDIUM),
        ]);
        let totals_look = cn([
            table_grid_look(),
            Look::new()
                .hairline_t()
                .border_color(theme().border)
                .min_h_11()
                .py_2p5()
                .font_weight(FontWeight::MEDIUM),
        ]);
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::Table)
            .aria_label("Workstreams")
            .child(
                div().look(Look::new()).role(Role::RowGroup).child(
                    div()
                        .look(header_look)
                        .role(Role::Row)
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::ColumnHeader)
                                .child("Workstream"),
                        )
                        .child(
                            div()
                                .look(wide_cell_look())
                                .role(Role::ColumnHeader)
                                .child("Lead"),
                        )
                        .child(
                            div()
                                .look(figure_cell_look())
                                .role(Role::ColumnHeader)
                                .child("Done"),
                        )
                        .child(
                            div()
                                .look(figure_cell_look())
                                .role(Role::ColumnHeader)
                                .child("Open"),
                        )
                        .child(
                            div()
                                .look(figure_cell_look())
                                .role(Role::ColumnHeader)
                                .child("Blocked"),
                        )
                        .child(
                            div()
                                .look(wide_cell_look())
                                .role(Role::ColumnHeader)
                                .child("Progress"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .justify_end()
                                        .sm(|look| look.justify_start()),
                                )
                                .role(Role::ColumnHeader)
                                .child("Health"),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().children_look(|look| {
                        look.not_last(|look| {
                            look.border_b(theme().hairline).border_color(theme().border)
                        })
                    }))
                    .role(Role::RowGroup)
                    .children(items.into_iter().map(|item| {
                        WorkstreamItem::new(item.item, item.presence, row_variants).key(item.key)
                    })),
            )
            .when(is_empty, |parent| parent.children(children))
            .when_some(totals, |parent, totals| {
                parent.child(
                    div().look(Look::new()).role(Role::RowGroup).child(
                        div()
                            .look(totals_look)
                            .role(Role::Row)
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)))
                                    .role(Role::RowHeader)
                                    .child("All workstreams"),
                            )
                            .child(div().look(wide_cell_look()).role(Role::Cell))
                            .child(
                                div()
                                    .look(figure_cell_look())
                                    .role(Role::Cell)
                                    .child(Figure::new().value(totals.done)),
                            )
                            .child(
                                div()
                                    .look(figure_cell_look())
                                    .role(Role::Cell)
                                    .child(Figure::new().value(totals.open)),
                            )
                            .child(
                                div()
                                    .look(figure_cell_look())
                                    .role(Role::Cell)
                                    .child(Figure::new().value(totals.blocked)),
                            )
                            .child(ProgressCell::new().share(totals.share))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .justify_end()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular()
                                            .sm(|look| look.justify_start()),
                                    )
                                    .role(Role::Cell)
                                    .child(format!("{} of {}", totals.done, totals.planned)),
                            ),
                    ),
                )
            })
    }
}

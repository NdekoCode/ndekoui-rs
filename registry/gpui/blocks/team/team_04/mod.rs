pub mod activity_feed;
pub mod data;
pub mod member_list;
pub mod parts;

use gpui::Role;
use ndekoui_gpui::icons::{ChevronRightIcon, SettingsIcon, UserRoundPlusIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::activity_feed::ActivityFeed;
use self::data::{
    ACTIVITY, Activity, MEMBERS, Period, Presence, TEAM, WORKSPACE_NAME, figures_of,
    period_label_of,
};
use self::member_list::MemberList;
use self::parts::{SlidingFigure, TeamTile, format_minutes};

const PERIODS: [Period; 2] = [Period::This, Period::Last];

const FACE_COUNT: usize = 4;

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const CLEAR_KEY: &str = "clear";

fn blur_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn period_value_of(period: Period) -> &'static str {
    match period {
        Period::This => "this",
        Period::Last => "last",
    }
}

fn period_of(value: &str) -> Option<Period> {
    PERIODS
        .into_iter()
        .find(|period| period_value_of(*period) == value)
}

fn period_item_of(period: Period) -> (&'static str, &'static str) {
    let value = period_value_of(period);
    let label = period_label_of(period);
    (value, label)
}

fn count_of(value: usize) -> String {
    value.to_string()
}

fn tracking_label_of(count: usize) -> String {
    let total = MEMBERS.len();
    format!("{count} of {total}")
}

fn tracking_count_of() -> usize {
    let tracking = MEMBERS
        .iter()
        .filter(|member| member.presence == Presence::Tracking);
    tracking.count()
}

fn activity_title_of(member_name: Option<&str>) -> String {
    let Some(member_name) = member_name else {
        return "Recent activity".to_string();
    };
    format!("Activity of {member_name}")
}

fn member_name_of(member_id: Option<&str>) -> Option<&'static str> {
    let member_id = member_id?;
    let member = MEMBERS.iter().find(|candidate| candidate.id == member_id)?;
    Some(member.name)
}

fn activity_of(selected_id: Option<&str>) -> Vec<Activity> {
    let Some(selected_id) = selected_id else {
        return ACTIVITY.to_vec();
    };
    let picked = ACTIVITY.iter().filter(|item| item.member_id == selected_id);
    picked.copied().collect()
}

fn toggled_of(current: Option<&'static str>, member_id: &'static str) -> Option<&'static str> {
    if current == Some(member_id) {
        return None;
    }
    Some(member_id)
}

fn clear_items_of(has_selection: bool) -> Vec<&'static str> {
    if has_selection {
        return vec![CLEAR_KEY];
    }
    Vec::new()
}

struct Figure {
    key: Key,
    label: &'static str,
    value: usize,
    format: Callback<usize, String>,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new(format: impl Fn(usize) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: 0,
            format: Callback::new(format),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for Figure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            format,
            ..
        } = self;

        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(SlidingFigure::new(move |event| format.call(event)).value(value)),
            )
    }
}

struct TeamHead {
    key: Key,
}

component!(TeamHead);

impl TeamHead {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TeamHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let rest_count = MEMBERS.len() - FACE_COUNT;
        let faces = &MEMBERS[..FACE_COUNT];
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .sm(|look| look.flex_row().items_start().justify_between()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_start().gap_3())
                    .child(TeamTile::new().name(TEAM.name).color(TEAM.color))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(TEAM.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .balance(),
                                    )
                                    .child(TEAM.description),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().items_center().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().pl_1p5())
                            .children(faces.iter().map(|member| {
                                Avatar::new()
                                    .key(member.id)
                                    .look(
                                        Look::new()
                                            .ring(px(2.0), theme().background)
                                            .ml_neg_1p5()
                                            .size_7(),
                                    )
                                    .seed(member.name)
                            }))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().muted)
                                            .text_color(theme().muted_foreground)
                                            .ring(px(2.0), theme().background)
                                            .ml_neg_1p5()
                                            .flex()
                                            .h_7()
                                            .min_w_7()
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .px_1()
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(format!("+{rest_count}")),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .child(UserRoundPlusIcon::new())
                            .child("Invite"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Team settings")
                            .child(SettingsIcon::new()),
                    ),
            )
    }
}

struct Figures {
    key: Key,
    period: Signal<Period>,
}

component!(Figures);

impl Figures {
    #[track_caller]
    pub fn new(period: Signal<Period>) -> Self {
        Self {
            key: Key::here(),
            period,
        }
    }
}

impl RenderOnce for Figures {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { period, .. } = self;

        let period = period;
        let current = period();
        let figures = figures_of(current);
        let tracking_count = tracking_count_of();
        let pressed_value = period_value_of(current);
        let pressed_periods = vec![pressed_value.to_string()];
        let period_items = PERIODS.map(period_item_of);
        let change_period = move |values: Vec<String>| {
            let Some(value) = values.first() else {
                return;
            };
            let Some(picked) = period_of(value) else {
                return;
            };
            period.set(picked);
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Figures")
            .child(
                ToggleGroup::new()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .rounded(theme().radius_lg)
                            .p_0p5(),
                    )
                    .aria_label("Period")
                    .value(pressed_periods)
                    .on_value_change(change_period)
                    .travel(true)
                    .size(ToggleSize::Sm)
                    .indicator_look(thumb_look())
                    .children(period_items.into_iter().map(|(value, label)| {
                        ToggleGroupItem::new()
                            .key(value)
                            .look(
                                Look::new()
                                    .h_6()
                                    .rounded(theme().radius_md)
                                    .px_2p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .value(value)
                            .child(label)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_x_6()
                            .gap_y_4()
                            .sm(|look| look.grid_cols(4)),
                    )
                    .child(
                        Figure::new(count_of)
                            .label("Open tasks")
                            .value(figures.open_tasks),
                    )
                    .child(
                        Figure::new(count_of)
                            .label("Done")
                            .value(figures.done_tasks),
                    )
                    .child(
                        Figure::new(format_minutes)
                            .label("Tracked")
                            .value(figures.tracked_minutes),
                    )
                    .child(
                        Figure::new(tracking_label_of)
                            .label("Tracking now")
                            .value(tracking_count),
                    ),
            )
    }
}

struct TitleRow {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(TitleRow);

impl TitleRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for TitleRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new().block().whitespace_nowrap(),
                presence.look(),
            ]))
            .child(text)
            .carried(presence)
    }
}

struct ClearRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    selected_id: Signal<Option<&'static str>>,
}

component!(ClearRow);

impl ClearRow {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        selected_id: Signal<Option<&'static str>>,
    ) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            selected_id,
        }
    }
}

impl RenderOnce for ClearRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            selected_id,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let selected_id = selected_id;
        div()
            .look(presence.look())
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| selected_id.set(None))
                    .child(XIcon::new())
                    .child("Show everyone"),
            )
            .carried(presence)
    }
}

struct ActivityPanel {
    key: Key,
    selected_id: Signal<Option<&'static str>>,
}

component!(ActivityPanel);

impl ActivityPanel {
    #[track_caller]
    pub fn new(selected_id: Signal<Option<&'static str>>) -> Self {
        Self {
            key: Key::here(),
            selected_id,
        }
    }
}

impl RenderOnce for ActivityPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { selected_id, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let picked = selected_id();
        let selected_name = member_name_of(picked);
        let has_selection = selected_name.is_some();
        let activity_title = activity_title_of(selected_name);
        let activity = activity_of(picked);
        let clear_items = clear_items_of(has_selection);
        let motion = blur_of(should_reduce_motion());
        let titles = use_swap(window, cx, &activity_title, String::clone);
        let title_rows = titles.rows();
        let clears = use_presence_list(
            window,
            cx,
            &clear_items,
            |item: &&'static str| *item,
            PresenceMode::Sync,
        );
        let clear_rows = clears.rows();
        div()
            .look(surface_look())
            .role(Role::Region)
            .aria_label("Activity")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_12()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_4()
                            .pt_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                AnimatedSize::new()
                                    .axis(SizeAxis::Width)
                                    .r#as(AnimatedSizeAs::Span)
                                    .children(title_rows.into_iter().map(|row| {
                                        TitleRow::new(row.presence, motion)
                                            .key(row.key.to_string())
                                            .text(row.item.to_string())
                                    })),
                            ),
                    )
                    .children(
                        clear_rows.into_iter().map(|row| {
                            ClearRow::new(row.presence, motion, selected_id).key(row.key)
                        }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().px_4().pt_2().pb_2())
                    .child(ActivityFeed::new(activity)),
            )
    }
}

pub struct Team04 {
    key: Key,
}

component!(Team04);
ndekoui_gpui::default_new!(Team04);

#[allow(dead_code)]
impl Team04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Team04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period = use_signal(window, cx, || Period::This);
        let selected_id = use_signal(window, cx, || None::<&'static str>);
        let toggle_member = {
            let selected_id = selected_id.clone();
            move |member_id: &'static str| {
                let current = selected_id();
                selected_id.set(toggled_of(current, member_id));
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .h_11()
                            .flex_shrink_0()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Navigation)
                            .aria_label("Breadcrumb")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(WORKSPACE_NAME),
                            )
                            .child(
                                ChevronRightIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Teams"),
                            )
                            .child(
                                ChevronRightIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                    .child(TEAM.name),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_6()
                            .px_4()
                            .py_6()
                            .md(|look| look.px_6()),
                    )
                    .role(Role::Main)
                    .child(TeamHead::new())
                    .child(Figures::new(period))
                    .child(
                        div()
                            .look(
                                Look::new().grid().gap_6().lg(|look| {
                                    look.grid_columns(&[Track::Fr(1.5), Track::Fr(1.0)])
                                }),
                            )
                            .child(
                                div()
                                    .look(surface_look())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_baseline()
                                                    .justify_between()
                                                    .gap_3()
                                                    .px_4()
                                                    .pt_4()
                                                    .pb_2(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Members"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Pick someone to see their activity"),
                                            ),
                                    )
                                    .child(
                                        div().look(Look::new().px_1p5().pb_1p5()).child(
                                            MemberList::new(MEMBERS, period())
                                                .when_some(selected_id(), |parent, selected_id| {
                                                    parent.selected_id(selected_id)
                                                })
                                                .on_toggle(toggle_member),
                                        ),
                                    ),
                            )
                            .child(ActivityPanel::new(selected_id)),
                    ),
            )
    }
}

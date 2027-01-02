use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{LayoutGridIcon, ZapIcon};
use ndekoui_gpui::motion::{
    CubicBezier, LayoutSlide, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_layout_slide, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::switch::Switch;

use super::data::{BOARD, BoardCard, LANES, Lane, MOVING_CARD, PEOPLE, Person, RULE};

const MOVE_INTERVAL_MS: u64 = 2800;

const DONE_LANE_INDEX: usize = LANES.len() - 1;

const CARD_SPRING: Transition = Transition::spring(0.7, 0.12);

const INSTANT: Transition = Transition::Instant;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0))])
        .sm(|look| look.p_2p5())
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn moving_card_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().primary.opacity(0.45))
        .shadow_css(&[BoxShadow::new(px(0.0), px(10.0), black().opacity(0.22))
            .blur_radius(px(24.0))
            .spread_radius(px(-10.0))])
}

fn next_lane_index_of(index: usize) -> usize {
    let next = index + 1;
    next % LANES.len()
}

fn card_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    CARD_SPRING
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn lane_count_of(card_count: usize, holds_moving_card: bool) -> usize {
    if holds_moving_card {
        return card_count + 1;
    }
    card_count
}

fn rule_status_of(has_rule_run: bool) -> &'static str {
    if has_rule_run {
        return RULE.done;
    }
    RULE.waiting
}

fn moving_look_of(is_moving: bool) -> Look {
    if is_moving {
        return moving_card_look();
    }
    Look::new()
}

struct PersonAvatar {
    key: Key,
    person: Person,
    look: Look,
}

component!(PersonAvatar);

impl PersonAvatar {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, look, .. } = self;

        Avatar::new()
            .look(look)
            .seed(person.name)
            .role(Role::Image)
            .aria_label(person.name)
    }
}

struct BoardCardView {
    key: Key,
    card: BoardCard,
    is_moving: bool,
}

component!(BoardCardView);

impl BoardCardView {
    #[track_caller]
    pub fn new(card: BoardCard) -> Self {
        Self {
            key: Key::here(),
            card,
            is_moving: false,
        }
    }

    pub fn is_moving(mut self, is_moving: bool) -> Self {
        self.is_moving = is_moving;
        self
    }
}

impl RenderOnce for BoardCardView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            card, is_moving, ..
        } = self;

        let look = cn([card_look(), moving_look_of(is_moving)]);
        div()
            .look(look)
            .child(
                div()
                    .look(
                        Look::new()
                            .line_clamp(2)
                            .text_xs()
                            .line_height(relative(1.375))
                            .font_weight(FontWeight::MEDIUM)
                            .sm(|look| look.text_size(px(13.0))),
                    )
                    .child(card.title),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_1())
                    .child(
                        Badge::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(BadgeVariant::Secondary)
                            .child(card.label),
                    )
                    .child(
                        PersonAvatar::new(card.owner)
                            .look(Look::new().hidden().size_5().sm(|look| look.flex())),
                    ),
            )
    }
}

struct BoardHeader {
    key: Key,
}

component!(BoardHeader);

impl BoardHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BoardHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .px_3()
                    .pt_3()
                    .sm(|look| look.px_4().pt_4()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .gem_plate(theme().primary)
                            .flex()
                            .size_6()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_md),
                    )
                    .child(LayoutGridIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(BOARD.title),
            )
            .child(
                Badge::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .sm(|look| look.flex()),
                    )
                    .variant(BadgeVariant::Secondary)
                    .child(BOARD.week),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .ml_auto()
                            .flex()
                            .children_look(|look| look.not_first(|look| look.ml_neg_1p5())),
                    )
                    .children(PEOPLE.iter().map(|person| {
                        PersonAvatar::new(*person)
                            .key(person.name)
                            .look(Look::new().ring(px(2.0), theme().card).size_6())
                    })),
            )
    }
}

struct StatusRow {
    key: Key,
    status: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(StatusRow);

impl StatusRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status: "",
            presence,
            motion,
        }
    }

    pub fn status(mut self, status: &'static str) -> Self {
        self.status = status;
        self
    }
}

impl RenderOnce for StatusRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .truncate()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(status)
            .carried(presence)
    }
}

struct RuleCard {
    key: Key,
    has_rule_run: bool,
}

component!(RuleCard);

impl RuleCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            has_rule_run: false,
        }
    }

    pub fn has_rule_run(mut self, has_rule_run: bool) -> Self {
        self.has_rule_run = has_rule_run;
        self
    }
}

impl RenderOnce for RuleCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { has_rule_run, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let status = rule_status_of(has_rule_run);
        let swap = use_swap(window, cx, &status, |status: &&'static str| *status);
        let swap_rows = swap.rows();
        let swap_variants = swap_variants_of(should_reduce_motion());
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .absolute()
                    .right_4()
                    .bottom_neg_6()
                    .hidden()
                    .w_64()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .motion_safe(|look| look.animate(Animation::Float))
                    .sm(|look| look.flex())
                    .lg(|look| look.right_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(ZapIcon::new()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(RULE.trigger),
                    )
                    .children(swap_rows.into_iter().map(|row| {
                        StatusRow::new(row.presence, swap_variants)
                            .key(row.key)
                            .status(row.item)
                    })),
            )
            .child(Switch::new().default_checked(true).aria_label("Rule is on"))
    }
}

struct MovingCard {
    key: Key,
    group: TravelGroup,
    transition: Transition,
}

component!(MovingCard);

impl MovingCard {
    #[track_caller]
    pub fn new(group: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            group,
            transition,
        }
    }
}

impl RenderOnce for MovingCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group, transition, ..
        } = self;

        let travel = use_travel(window, cx, group, transition);
        div()
            .look(Look::new().relative().z(10))
            .child(BoardCardView::new(MOVING_CARD).is_moving(true))
            .carried(travel)
    }
}

#[allow(dead_code)]
struct LaneColumn {
    key: Key,
    lane: &'static Lane,
    holds_moving_card: bool,
    group: TravelGroup,
    slide: LayoutSlide,
    transition: Transition,
}

component!(LaneColumn);

#[allow(dead_code)]
impl LaneColumn {
    #[track_caller]
    pub fn new(
        lane: &'static Lane,
        group: TravelGroup,
        slide: LayoutSlide,
        transition: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            lane,
            holds_moving_card: false,
            group,
            slide,
            transition,
        }
    }

    pub fn holds_moving_card(mut self, holds_moving_card: bool) -> Self {
        self.holds_moving_card = holds_moving_card;
        self
    }
}

impl RenderOnce for LaneColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lane,
            holds_moving_card,
            group,
            transition,
            ..
        } = self;

        let count = lane_count_of(lane.cards.len(), holds_moving_card);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_1p5()
                    .sm(|look| look.p_2()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .px_1()
                            .pt_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(lane.title),
                    )
                    .child(Kbd::new().child(count.to_string())),
            )
            .when(holds_moving_card, |parent| {
                parent.child(MovingCard::new(group, transition))
            })
            .children(
                lane.cards
                    .iter()
                    .map(|card| div().id(card.id).child(BoardCardView::new(*card))),
            )
    }
}

pub struct BoardStage {
    key: Key,
}

component!(BoardStage);
ndekoui_gpui::default_new!(BoardStage);

#[allow(dead_code)]
impl BoardStage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BoardStage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let moving_lane_index = use_signal(window, cx, || 0_usize);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let card_transition = card_transition_of(reduce);
        let current_lane_index = moving_lane_index();
        let has_rule_run = current_lane_index == DONE_LANE_INDEX;
        let group = use_travel_group(window, cx);
        let slide = use_layout_slide(window, cx);
        let layout = current_lane_index.to_string();
        slide.follow(&layout, &card_transition, reduce);
        use_cleanup_effect(window, cx, move || {
            if should_reduce_motion() {
                return;
            }
            let move_card = {
                let moving_lane_index = moving_lane_index.clone();
                move || {
                    let next = next_lane_index_of(*moving_lane_index.peek());
                    moving_lane_index.set(next);
                }
            };
            let interval = start_interval(move_card, MOVE_INTERVAL_MS);
            on_cleanup(move || interval.clear());
        });
        html::tag()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.025))
                    .relative()
                    .rounded(theme().radius_2xl)
                    .p_3()
                    .pb_10()
                    .sm(|look| look.p_6().pb_12()),
            )
            .inert(true)
            .data("aria-hidden", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .shadow_css(&[
                                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                    .blur_radius(px(2.0)),
                                BoxShadow::new(px(0.0), px(12.0), black().opacity(0.12))
                                    .blur_radius(px(32.0))
                                    .spread_radius(px(-16.0)),
                            ])
                            .sm(|look| look.gap_4())
                            .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                    )
                    .child(BoardHeader::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_2()
                                    .px_2()
                                    .pb_2()
                                    .sm(|look| look.gap_3().px_4().pb_4()),
                            )
                            .children(LANES.iter().enumerate().map(|(index, lane)| {
                                LaneColumn::new(lane, group, slide, card_transition)
                                    .key(lane.id)
                                    .holds_moving_card(index == current_lane_index)
                            })),
                    ),
            )
            .child(RuleCard::new().has_rule_run(has_rule_run))
    }
}

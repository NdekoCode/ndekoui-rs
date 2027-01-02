use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::icons::{CheckIcon, LoaderIcon, PlusIcon};
use ndekoui_gpui::motion::{Transition, use_layout_slide};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::avatar_stack::AvatarStack;
use super::parts::people::{MEMBERS, Member, member_by_id};
use super::parts::sliding_count::SlidingCount;
use super::parts::swap::Swap;
use super::parts::team_tile::{TeamTile, TileSize};
use super::parts::teams::{TEAMS, Team, member_count_label_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JoinState {
    Idle,
    Joining,
    Joined,
}

const JOIN_DELAY_MS: u64 = 800;

const MORPH: Transition = Transition::spring(0.3, 0.0);

const STACK_LIMIT: usize = 4;

const TEAM: Team = TEAMS[1];

const YOU: Member = MEMBERS[0];

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH
}

fn join_label_of(state: JoinState) -> &'static str {
    match state {
        JoinState::Joining => "Joining",
        JoinState::Joined => "Joined",
        JoinState::Idle => "Join team",
    }
}

fn join_key_of(state: JoinState) -> &'static str {
    match state {
        JoinState::Joining => "joining",
        JoinState::Joined => "joined",
        JoinState::Idle => "idle",
    }
}

fn join_variant_of(state: JoinState) -> ButtonVariant {
    if state == JoinState::Joined {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Default
}

fn team_members() -> Vec<Member> {
    TEAM.member_ids
        .iter()
        .map(|member_id| member_by_id(member_id))
        .collect()
}

fn members_of(is_joined: bool) -> Vec<Member> {
    let team_members = team_members();
    if !is_joined {
        return team_members;
    }
    let mut members = vec![YOU];
    members.extend(team_members);
    members
}

fn glyph_of(state: JoinState) -> AnyElement {
    match state {
        JoinState::Idle => PlusIcon::new().into_any_element(),
        JoinState::Joining => LoaderIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        JoinState::Joined => CheckIcon::new().into_any_element(),
    }
}

pub struct Teams01 {
    key: Key,
}

component!(Teams01);
ndekoui_gpui::default_new!(Teams01);

#[allow(dead_code)]
impl Teams01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let join_state = use_signal(window, cx, || JoinState::Idle);
        let slide = use_layout_slide(window, cx);
        let state = join_state();
        let reduce = should_reduce_motion();
        slide.follow(join_key_of(state), &morph_of(reduce), reduce);
        let is_joined = state == JoinState::Joined;
        let members = members_of(is_joined);
        let extra_count = TEAM.member_count - TEAM.member_ids.len();
        let member_count = members.len() + extra_count;
        let toggle_join = move |_| {
            let current = *join_state.peek();
            if current == JoinState::Joining {
                return;
            }
            if current == JoinState::Joined {
                join_state.set(JoinState::Idle);
                return;
            }
            join_state.set(JoinState::Joining);
            start_timeout(
                {
                    let join_state = join_state.clone();
                    move || join_state.set(JoinState::Joined)
                },
                JOIN_DELAY_MS,
            );
        };
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(
                        &[
                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0)),
                        ],
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        TeamTile::new()
                            .name(TEAM.name)
                            .color(TEAM.color)
                            .size(TileSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(TEAM.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Mobile team · Public"),
                            ),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(join_variant_of(state))
                            .aria_pressed(is_joined)
                            .on_click(toggle_join)
                            .child(
                                Swap::new()
                                    .swap_key(join_key_of(state))
                                    .content({
                                        let state = state.clone();
                                        move || glyph_of(state)
                                    }),
                            )
                            .child(div().child(join_label_of(state))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(
                        "Builds the field app that inspectors use offline, from the visit checklist to the photo sync.",
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .justify_between()
                            .gap_x_6()
                            .gap_y_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                AvatarStack::new(members)
                                    .limit(STACK_LIMIT)
                                    .extra_count(extra_count),
                            )
                            .child(
                                SlidingCount::new(member_count_label_of)
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .value(member_count),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_5())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Open tasks"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child("9"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("This week"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child("27h 45m"),
                                    ),
                            ),
                    ),
            )
    }
}

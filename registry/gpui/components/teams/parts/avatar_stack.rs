use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::people::Member;

const ARRIVE: Transition = Transition::spring(0.32, 0.0);

const LEAVE: Transition = Transition::tween(0.12, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FACE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        width: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        scale: Some(0.8),
        ..Target::NONE
    },
    animate: Target {
        width: Some(Length::Auto),
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        width: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        scale: Some(0.8),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FACE_FADE: PresenceMotion = PresenceMotion {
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

fn face_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FACE_FADE;
    }
    FACE_VARIANTS
}

fn width_first(look: Look) -> Look {
    look
}

fn member_key_of(member: &Member) -> &'static str {
    member.id
}

pub struct AvatarStack {
    key: Key,
    members: Vec<Member>,
    limit: usize,
    extra_count: usize,
}

component!(AvatarStack);

#[allow(dead_code)]
impl AvatarStack {
    #[track_caller]
    pub fn new(members: Vec<Member>) -> Self {
        Self {
            key: Key::here(),
            members,
            limit: 0,
            extra_count: 0,
        }
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    pub fn extra_count(mut self, extra_count: usize) -> Self {
        self.extra_count = extra_count;
        self
    }
}

impl RenderOnce for AvatarStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            members,
            limit,
            extra_count,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = face_motion_of(should_reduce_motion());
        let shown: Vec<Member> = members.iter().take(limit).copied().collect();
        let hidden_members = members.len() - shown.len();
        let rest_count = hidden_members + extra_count;
        let has_rest = rest_count > 0;
        let list = use_presence_list(window, cx, &shown, member_key_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(Look::new().flex().items_center().pl_1p5())
            .children(
                rows.into_iter()
                    .map(|row| FaceRow::new(row.item, row.presence, motion).key(row.key)),
            )
            .when(has_rest, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().muted)
                                .text_color(theme().muted_foreground)
                                .ring(px(2.0), theme().card)
                                .relative()
                                .ml_neg_1p5()
                                .flex()
                                .h_6()
                                .min_w_6()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .px_1()
                                .text_size(px(10.0))
                                .font_weight(FontWeight::MEDIUM)
                                .tabular(),
                        )
                        .child(format!("+{rest_count}")),
                )
            })
    }
}

struct FaceRow {
    key: Key,
    member: Member,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(member: Member, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            member,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            member,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new().ml_neg_1p5().flex(),
                width_first(presence.look()),
            ]))
            .child(
                Avatar::new()
                    .look(Look::new().ring(px(2.0), theme().card).size_6())
                    .seed(member.name),
            )
            .carried(presence)
    }
}

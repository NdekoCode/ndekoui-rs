use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn width_first(style: String) -> String {
    let declarations: Vec<&str> = style.split(';').collect();
    let (widths, others): (Vec<&str>, Vec<&str>) = declarations
        .into_iter()
        .partition(|declaration| declaration.starts_with("width:"));
    let mut ordered = widths;
    ordered.extend(others);
    ordered.join(";")
}

fn member_key_of(member: &Member) -> &'static str {
    member.id
}

#[component]
pub fn AvatarStack(members: Vec<Member>, limit: usize, extra_count: usize) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = face_motion_of(should_reduce_motion());
    let shown: Vec<Member> = members.iter().take(limit).copied().collect();
    let hidden_members = members.len() - shown.len();
    let rest_count = hidden_members + extra_count;
    let has_rest = rest_count > 0;
    let list = use_presence_list(&shown, member_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        span { class: "flex items-center ps-1.5",
            for row in rows {
                FaceRow {
                    key: "{row.key}",
                    member: row.item,
                    presence: row.presence,
                    motion,
                }
            }
            if has_rest {
                span { class: "bg-muted text-muted-foreground ring-card relative -ms-1.5 inline-flex h-6 min-w-6 items-center justify-center rounded-full px-1 text-[10px] font-medium tabular-nums ring-2",
                    "+{rest_count}"
                }
            }
        }
    }
}

#[component]
fn FaceRow(member: Member, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "-ms-1.5 flex",
            style: width_first(presence.style()),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Avatar { class: "ring-card size-6 ring-2", seed: member.name }
        }
    }
}

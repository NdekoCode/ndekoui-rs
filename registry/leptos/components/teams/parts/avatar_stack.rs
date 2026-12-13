//! A stack of member faces that overlap from the start; a face added later
//! slides in and makes room.

use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// motion writes a face's look in its object's order, width first, where
/// the engine writes opacity first. The properties are distinct, so moving
/// the width ahead changes only the text, which then matches React's.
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

/// Opaque faces overlapping from the start; a face added later slides in
/// and makes room.
#[component]
pub fn AvatarStack(
    #[prop(into)] members: Signal<Vec<Member>>,
    /// How many faces to draw before the rest becomes a +N chip.
    limit: usize,
    /// Members beyond the ones listed, counted in the +N chip.
    extra_count: usize,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || face_motion_of(should_reduce_motion.get()));
    let shown = Signal::derive(move || {
        let all = members.get();
        all.into_iter().take(limit).collect::<Vec<_>>()
    });
    let rest_count = move || {
        let hidden_members = members.with(Vec::len) - shown.with(Vec::len);
        hidden_members + extra_count
    };
    let rows = use_presence_list(shown, member_key_of, PresenceMode::Sync);
    let rest = move || {
        let count = rest_count();
        let has_rest = count > 0;
        has_rest.then(move || {
            view! {
                <span class="bg-muted text-muted-foreground ring-card relative -ms-1.5 inline-flex h-6 min-w-6 items-center justify-center rounded-full px-1 text-[10px] font-medium tabular-nums ring-2">
                    "+"{count}
                </span>
            }
        })
    };
    view! {
        <span class="flex items-center ps-1.5">
            <For each=move || rows.rows() key=|row| row.key let:row>
                <FaceRow member=row.item presence=row.presence motion=motion />
            </For>
            {rest}
        </span>
    }
}

/// One face of the stack, entering, at rest or leaving.
#[component]
fn FaceRow(member: Member, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="-ms-1.5 flex" style=move || width_first(presence.style()) node_ref=presence.node()>
            <Avatar class="ring-card size-6 ring-2" seed=member.name />
        </span>
    }
}

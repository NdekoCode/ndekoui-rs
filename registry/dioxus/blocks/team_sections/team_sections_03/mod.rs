pub mod data;
pub mod member_profile;
pub mod people_picker;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::UsersIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::wash::Wash;

use self::data::{MEMBERS, SECTION};
use self::member_profile::MemberProfile;
use self::people_picker::{PeoplePicker, tab_id_of};

const PICK_MS: f64 = 3800.0;

const ENTER: Transition = Transition::tween(0.4, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const PROFILE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(6.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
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
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] relative isolate rounded-2xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-8";

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PROFILE_VARIANTS
}

/// The next person after each one, so a round ends on the first person and
/// the loop shows no seam.
fn index_after(index: usize) -> usize {
    let next = index + 1;
    next % MEMBERS.len()
}

fn spoken_member_of(index: usize) -> String {
    let member = &MEMBERS[index];
    let name = member.name;
    let role = member.role;
    let location = member.location;
    format!("Showing {name}, {role} in {location}")
}

fn member_index_of(member_id: &str) -> Option<usize> {
    MEMBERS.iter().position(|member| member.id == member_id)
}

/// The profile shown, entering as it is picked while the last one leaves.
#[component]
fn ProfileSlot(index: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let member = &MEMBERS[index];
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            MemberProfile { member }
        }
    }
}

/// One person at a time in full, picked from a row of faces. A
/// demonstration walks round the team until the first press.
#[component]
pub fn TeamSections03() -> Element {
    let mut active_index = use_signal(|| 0_usize);
    let mut message = use_signal(String::new);
    let (pressed, press) = use_press::<&'static str>();
    let id_base = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let panel_id = format!("{id_base}-panel");
    let index = active_index();
    let active_id = MEMBERS[index].id;
    let active_tab_id = tab_id_of(&id_base, active_id);
    let press_lead = PRESS_LEAD_MS as f64;
    let mut steps = Vec::new();
    for step_index in 0..MEMBERS.len() {
        let next = index_after(step_index);
        let next_id = MEMBERS[next].id;
        steps.push(AutoplayStep::new(PICK_MS, move || press.call(next_id)));
        steps.push(AutoplayStep::new(press_lead, move || {
            active_index.set(next)
        }));
    }
    let options = AutoplayOptions::new().loop_after(0.0);
    let autoplay = use_autoplay(steps, options);
    let pick = move |member_id: String| {
        let Some(picked) = member_index_of(&member_id) else {
            return;
        };
        active_index.set(picked);
        message.set(spoken_member_of(picked));
    };
    let shown = [index];
    let profiles = use_presence_list(&shown, |index: &usize| *index, PresenceMode::Sync);
    let profile_rows = profiles.rows();
    let motion = variants_of(should_reduce_motion());
    let pressed_id = pressed();
    let spoken = message();
    rsx! {
        section {
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            class: "@container",
            div { class: "mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                header { class: "flex max-w-2xl flex-col gap-3",
                    p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                        UsersIcon { class: "size-4" }
                        "{SECTION.label}"
                    }
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.lead}" }
                }
                div { class: "flex flex-col gap-4",
                    PeoplePicker {
                        active_id,
                        pressed_id,
                        tab_id_base: id_base.clone(),
                        panel_id: panel_id.clone(),
                        on_pick: pick,
                    }
                    div {
                        id: "{panel_id}",
                        role: "tabpanel",
                        aria_labelledby: "{active_tab_id}",
                        class: PANEL,
                        Wash {}
                        div { class: "grid *:col-start-1 *:row-start-1",
                            for member in MEMBERS.iter() {
                                div {
                                    key: "{member.id}",
                                    "aria-hidden": "true",
                                    inert: true,
                                    class: "invisible",
                                    MemberProfile { member }
                                }
                            }
                            for row in profile_rows {
                                ProfileSlot {
                                    key: "{row.key}",
                                    index: row.item,
                                    presence: row.presence,
                                    motion,
                                }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

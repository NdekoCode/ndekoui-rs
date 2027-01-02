pub mod data;
pub mod member_profile;
pub mod people_picker;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::UsersIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::wash::Wash;

use self::data::{MEMBERS, SECTION};
use self::member_profile::MemberProfile;
use self::people_picker::PeoplePicker;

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

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .rounded(theme().radius_2xl)
        .p_6()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(672.0), |look| look.p_8())
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PROFILE_VARIANTS
}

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

struct ProfileSlot {
    key: Key,
    index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ProfileSlot);

impl ProfileSlot {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            presence,
            motion,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for ProfileSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let member = &MEMBERS[index];
        div()
            .look(presence.look())
            .child(MemberProfile::new(member))
            .carried(presence)
    }
}

pub struct TeamSections03 {
    key: Key,
}

component!(TeamSections03);
ndekoui_gpui::default_new!(TeamSections03);

#[allow(dead_code)]
impl TeamSections03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TeamSections03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_index = use_signal(window, cx, || 0_usize);
        let message = use_signal(window, cx, String::new);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let id_base = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let panel_id = format!("{id_base}-panel");
        let index = active_index();
        let active_id = MEMBERS[index].id;
        let press_lead = PRESS_LEAD_MS as f64;
        let mut steps = Vec::new();
        for step_index in 0..MEMBERS.len() {
            let next = index_after(step_index);
            let next_id = MEMBERS[next].id;
            steps.push(AutoplayStep::new(PICK_MS, {
                let press = press.clone();
                move || press.call(next_id)
            }));
            steps.push(AutoplayStep::new(press_lead, {
                let active_index = active_index.clone();
                move || active_index.set(next)
            }));
        }
        let options = AutoplayOptions::new().loop_after(0.0);
        let autoplay = use_autoplay(window, cx, steps, options);
        let pick = {
            let message = message.clone();
            move |member_id: String| {
                let Some(picked) = member_index_of(&member_id) else {
                    return;
                };
                active_index.set(picked);
                message.set(spoken_member_of(picked));
            }
        };
        let shown = [index];
        let profiles = use_presence_list(
            window,
            cx,
            &shown,
            |index: &usize| *index,
            PresenceMode::Sync,
        );
        let profile_rows = profiles.rows();
        let motion = variants_of(should_reduce_motion());
        let pressed_id = pressed();
        let spoken = message();
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(UsersIcon::new().look(Look::new().size_4()))
                                    .child(SECTION.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.lead),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                PeoplePicker::new()
                                    .active_id(active_id)
                                    .when_some(pressed_id, |parent, pressed_id| {
                                        parent.pressed_id(pressed_id)
                                    })
                                    .tab_id_base(id_base.clone())
                                    .panel_id(panel_id.clone())
                                    .on_pick(pick),
                            )
                            .child(
                                div()
                                    .look(panel_look())
                                    .role(Role::TabPanel)
                                    .child(Wash::new())
                                    .child(
                                        div()
                                            .look(Look::new().grid().children_look(|look| {
                                                look.col_start(1).row_start(1)
                                            }))
                                            .children(MEMBERS.iter().map(|member| {
                                                html::tag()
                                                    .key(member.id)
                                                    .look(Look::new().invisible())
                                                    .data("aria-hidden", true)
                                                    .inert(true)
                                                    .child(MemberProfile::new(member))
                                            }))
                                            .children(profile_rows.into_iter().map(|row| {
                                                ProfileSlot::new(row.presence, motion)
                                                    .key(row.key)
                                                    .index(row.item)
                                            })),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(autoplay.probe())
    }
}

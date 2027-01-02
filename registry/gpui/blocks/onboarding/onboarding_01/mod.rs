pub mod calm_check;
pub mod checklist_card;
pub mod data;
pub mod progress_ring;
pub mod session;

use gpui::Role;
use ndekoui_gpui::icons::InboxIcon;
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, SPRING, rise_presence_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::checklist_card::ChecklistCard;
use self::data::{STEPS, StepId, WORKSPACE_NAME};
use self::progress_ring::{ProgressRing, ProgressRingSize};
use self::session::{
    COMPLETE_FOR_MS, ChecklistAction, ChecklistState, LOOP_AFTER_MS, Source, TOTAL, View, initial,
    reducer, resting, script,
};

fn pill_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .h_9()
        .origin(1.0, 1.0)
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded_full()
        .pl_2()
        .pr_3p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
}

const FOLD_AWAY: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    ..Target::NONE
};

const FOLD_AWAY_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const CLOSE: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.96),
    ..Target::NONE
};

const CLOSE_TRANSITION: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const FADE_AWAY: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_AWAY_TRANSITION: Transition = Transition::tween(0.5, EASE_IN_OUT);

const CARD_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.96),
    ..Target::NONE
};

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.8),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const STILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const STILL_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const PILL: PresenceMotion = PresenceMotion {
    initial: PILL_HIDDEN,
    animate: SHOWN,
    exit: CLOSE,
    transition: SPRING,
    delay: 0.0,
    exit_transition: CLOSE_TRANSITION,
    exit_delay: 0.0,
};

const STILL: PresenceMotion = PresenceMotion {
    initial: STILL_HIDDEN,
    animate: STILL_SHOWN,
    exit: STILL_HIDDEN,
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: DEFAULT_FADE,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Leaving {
    Fold,
    Close,
    Fade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Face {
    Card,
    Pill,
}

fn exit_of(leaving: Leaving) -> (Target, Transition) {
    match leaving {
        Leaving::Fold => (FOLD_AWAY, FOLD_AWAY_TRANSITION),
        Leaving::Fade => (FADE_AWAY, FADE_AWAY_TRANSITION),
        Leaving::Close => (CLOSE, CLOSE_TRANSITION),
    }
}

fn card_motion_of(leaving: Leaving) -> PresenceMotion {
    let (exit, exit_transition) = exit_of(leaving);
    PresenceMotion {
        initial: CARD_HIDDEN,
        animate: SHOWN,
        exit,
        transition: SPRING,
        delay: 0.0,
        exit_transition,
        exit_delay: 0.0,
    }
}

fn motion_of(should_reduce_motion: bool, motion: PresenceMotion) -> PresenceMotion {
    if should_reduce_motion {
        return STILL;
    }
    motion
}

fn leaving_of(state: &ChecklistState) -> Leaving {
    if state.view == View::Pill {
        return Leaving::Fold;
    }
    let is_all_done = state.done.len() == TOTAL;
    if is_all_done {
        return Leaving::Fade;
    }
    Leaving::Close
}

fn shows_card_of(view: View) -> bool {
    view == View::Card || view == View::Complete
}

fn faces_of(view: View) -> Vec<Face> {
    match view {
        View::Card | View::Complete => vec![Face::Card],
        View::Pill => vec![Face::Pill],
        View::Gone => Vec::new(),
    }
}

fn kept_state_of(current: ChecklistState, last: Option<&ChecklistState>) -> ChecklistState {
    if shows_card_of(current.view) {
        return current;
    }
    let Some(last) = last else {
        return current;
    };
    last.clone()
}

fn step_after(id: StepId) -> Option<StepId> {
    let index = STEPS.iter().position(|step| step.id == id)?;
    let next = STEPS.get(index + 1)?;
    Some(next.id)
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

struct CardFace {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    state: ChecklistState,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<StepId>,
    on_toggle_how_to: EventHandler<StepId>,
    on_complete: EventHandler<StepId>,
    on_snooze: EventHandler<()>,
    on_dismiss: EventHandler<()>,
}

component!(CardFace);

impl CardFace {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, state: ChecklistState) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            state,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
            on_toggle_how_to: Callback::new(|_| {}),
            on_complete: Callback::new(|_| {}),
            on_snooze: Callback::new(|_| {}),
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(StepId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_toggle_how_to(mut self, on_toggle_how_to: impl Fn(StepId) + 'static) -> Self {
        self.on_toggle_how_to = Callback::new(on_toggle_how_to);
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(StepId) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }

    pub fn on_snooze(mut self, on_snooze: impl Fn(()) + 'static) -> Self {
        self.on_snooze = Callback::new(on_snooze);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(()) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderOnce for CardFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            state,
            pressed,
            on_toggle,
            on_toggle_how_to,
            on_complete,
            on_snooze,
            on_dismiss,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let kept = use_hook(window, cx, || CopyValue::new(state.clone()));
        let last = kept.cloned();
        let shown = kept_state_of(state, Some(&last));
        kept.set(shown.clone());
        div()
            .look(cn([
                Look::new()
                    .surface_raised()
                    .w_full()
                    .origin(1.0, 1.0)
                    .rounded(theme().radius_xl)
                    .at_container(px(448.0), |look| look.w(rems(22.0))),
                presence.look(),
            ]))
            .role(Role::Region)
            .aria_label("Setup guide")
            .children(
                ChecklistCard::new(shown)
                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                    .on_toggle(move |event| on_toggle.call(event))
                    .on_toggle_how_to(move |event| on_toggle_how_to.call(event))
                    .on_complete(move |event| on_complete.call(event))
                    .on_snooze(move |event| on_snooze.call(event))
                    .on_dismiss(move |event| on_dismiss.call(event))
                    .roots(window, cx),
            )
            .carried(presence)
    }
}

struct PillFace {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    done_count: usize,
    is_pressed: bool,
    on_resume: EventHandler<()>,
}

component!(PillFace);

impl PillFace {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            done_count: 0,
            is_pressed: false,
            on_resume: Callback::new(|_| {}),
        }
    }

    pub fn done_count(mut self, done_count: usize) -> Self {
        self.done_count = done_count;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_resume(mut self, on_resume: impl Fn(()) + 'static) -> Self {
        self.on_resume = Callback::new(on_resume);
        self
    }
}

impl RenderOnce for PillFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            done_count,
            is_pressed,
            on_resume,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = format!("Open the setup guide: {done_count} of {TOTAL} steps done");
        let look = cn([pill_look(), pressed_quiet_of(is_pressed)]);
        html::button()
            .look(cn([look, presence.look()]))
            .data("pill", true)
            .aria_label(label)
            .on_click(move |_| on_resume.call(()))
            .child(
                ProgressRing::new()
                    .done(done_count)
                    .total(TOTAL)
                    .size(ProgressRingSize::Sm),
            )
            .child("Setup")
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground).tabular())
                    .child(format!("{done_count} of {TOTAL}")),
            )
            .carried(presence)
    }
}

pub struct Onboarding01 {
    key: Key,
}

component!(Onboarding01);
ndekoui_gpui::default_new!(Onboarding01);

#[allow(dead_code)]
impl Onboarding01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Onboarding01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let done_count = state.done.len();
        let is_put_away = state.view == View::Gone;
        let guide_motion = rise_presence_of(should_reduce_motion());
        let guide = use_presence(window, cx, is_put_away, guide_motion);
        let faces = faces_of(state.view);
        let face_list = use_presence_list(
            window,
            cx,
            &faces,
            |face: &Face| *face,
            PresenceMode::PopLayout,
        );
        let face_rows = face_list.rows();
        let leaving = leaving_of(&state);
        let card_motion = motion_of(should_reduce_motion(), card_motion_of(leaving));
        let pill_motion = motion_of(should_reduce_motion(), PILL);
        let is_pill_pressed = pressed == Some("pill");
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;

        let fade_completion = {
            let session = session.clone();
            move || {
                focus_guide_button_if_on_message_script();
                session.act(ChecklistAction::CompletionFaded(Source::Person));
            }
        };
        let complete = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |id: StepId| {
                let next_id = step_after(id);
                session.act(ChecklistAction::StepCompleted(id, Source::Person));
                let Some(next_id) = next_id else {
                    focus_later("[data-complete]");
                    timeouts.schedule(fade_completion, COMPLETE_FOR_MS);
                    return;
                };
                let selector = format!("[data-step-cta=\"{next_id}\"]");
                focus_later(&selector);
            }
        };
        let toggle = {
            let session = session.clone();
            move |id: StepId| session.act(ChecklistAction::StepToggled(id))
        };
        let toggle_how_to = {
            let session = session.clone();
            move |id: StepId| session.act(ChecklistAction::HowToToggled(id))
        };
        let snooze = {
            let session = session.clone();
            move |_: ()| {
                session.act(ChecklistAction::Snoozed);
                focus_later("[data-pill]");
            }
        };
        let resume = {
            let session = session.clone();
            move |_: ()| {
                session.act(ChecklistAction::Resumed);
                focus_guide_script();
            }
        };
        let dismiss = {
            let session = session.clone();
            move |_: ()| {
                session.act(ChecklistAction::Dismissed);
                focus_later("[data-setup-guide]");
            }
        };
        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .relative()
                            .flex()
                            .min_h(vh(100.0))
                            .w_full()
                            .flex_col(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h(rems(3.5))
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_2p5()
                                    .px_4(),
                            )
                            .child(
                                CompanyMark::new()
                                    .seed(WORKSPACE_NAME)
                                    .size(CompanyMarkSize::Lg),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(WORKSPACE_NAME),
                            )
                            .child(
                                ReplayButton::new()
                                    .is_shown(can_replay)
                                    .on_replay(replay)
                                    .label("Replay"),
                            )
                            .when(
                                guide.is_mounted(),
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(cn([Look::new().flex(), guide.look()]))
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Outline)
                                                        .size(ButtonSize::Sm)
                                                        .data("setup-guide", true)
                                                        .on_click({
                                                            let resume = resume.clone();
                                                            move |_| resume(())
                                                        })
                                                        .child("Setup guide")
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new().text_color(theme().muted_foreground).tabular(),
                                                                )
                                                                .child(format!("{done_count} of {TOTAL}")),
                                                        ),
                                                )
                                                .carried(guide),
                                        )
                                },
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .flex_col()
                                    .gap_4()
                                    .p_4()
                                    .pt_2()
                                    .at_container(px(448.0), |look| look.px_6()),
                            )
                            .role(Role::Main)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Home"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hairline_border()
                                            .border_color(theme().foreground.opacity(0.2))
                                            .flex()
                                            .flex_col()
                                            .items_start()
                                            .gap_2()
                                            .rounded(theme().radius_xl)
                                            .border_dashed()
                                            .p_5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .keycap_3d()
                                                    .text_color(theme().muted_foreground)
                                                    .mb_1()
                                                    .flex()
                                                    .size_10()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(theme().radius_lg),
                                            )
                                            .data("aria-hidden", true)
                                            .child(InboxIcon::new().look(Look::new().size_5())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("No agent has run yet"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .max_w_96()
                                                    .text_size(px(13.0))
                                                    .line_height(relative(1.625)),
                                            )
                                            .child(
                                                "Runs, requests and results show up on this page once your first agent has done its first job",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .pointer_events_none()
                                    .absolute()
                                    .left_3()
                                    .right_3()
                                    .bottom_3()
                                    .z(10)
                                    .flex()
                                    .justify_end()
                                    .at_container(
                                        px(448.0),
                                        |look| look.left_auto().right_4().bottom_4(),
                                    ),
                            )
                            .children(
                                face_rows
                                    .into_iter()
                                    .map(|row| {
                                        if row.key == Face::Card {
                                            return CardFace::new(
                                                    row.presence,
                                                    card_motion,
                                                    state.clone(),
                                                )
                                                .key(format!("{:?}", row.key))
                                                .when_some(
                                                    pressed,
                                                    |parent, pressed| parent.pressed(pressed),
                                                )
                                                .on_toggle(toggle)
                                                .on_toggle_how_to(toggle_how_to)
                                                .on_complete(complete)
                                                .on_snooze(snooze)
                                                .on_dismiss(dismiss)
                                                .into_any_element();
                                        }
                                        PillFace::new(row.presence, pill_motion)
                                            .key(format!("{:?}", row.key))
                                            .done_count(done_count)
                                            .is_pressed(is_pill_pressed)
                                            .on_resume(resume)
                                            .into_any_element()
                                    }),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}

pub(super) fn focus_guide_script() {
    page::focus_on("[data-step-cta],[data-step-row]");
}

pub(super) fn focus_guide_button_if_on_message_script() {
    if page::has_focus_inside("[data-complete]") {
        page::focus_on("[data-setup-guide]");
    }
}

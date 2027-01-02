pub mod data;
pub mod scenes;
pub mod use_scene_loops;

use ndekoui_gpui::icons::{ArchiveIcon, BotIcon, PlayIcon, PlusIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::data::{FIRST_SCENE, SCENES, SceneCopy, SceneId};
use self::scenes::SceneArt;

fn thumb_look() -> Look {
    let ink = theme().foreground;
    let mut paper = theme().card;
    let mut line = ink.opacity(0.1);
    if theme().is_dark {
        paper = ink.opacity(0.09);
        line = ink.opacity(0.15);
    }
    Look::new()
        .bg(paper)
        .ring(theme().hairline, line)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
}

fn tab_look_of(is_pressed: bool) -> Look {
    let tab = Look::new()
        .h_7()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_xs();
    cn([tab, pressed_quiet_of(is_pressed)])
}

const CROSSFADE_TRANSITION: Transition =
    Transition::tween(0.22, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const CROSSFADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.98),
        blur: Some(4.0),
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
        scale: Some(0.98),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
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
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

const LOOK_MS: f64 = 2400.0;

const BUSY_MS: u64 = 700;

const DONE_MS: u64 = 2000;

const REST_MS: f64 = 2800.0;

const RESET_AFTER_MS: f64 = 3200.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Control {
    Action,
    Scene(SceneId),
}

fn crossfade_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CROSSFADE_VARIANTS
}

fn scene_id_text(scene_id: SceneId) -> &'static str {
    match scene_id {
        SceneId::Runs => "runs",
        SceneId::Inbox => "inbox",
        SceneId::Tools => "tools",
        SceneId::Agents => "agents",
    }
}

fn scene_from_text(text: &str) -> Option<&'static SceneCopy> {
    SCENES
        .iter()
        .find(|candidate| scene_id_text(candidate.id) == text)
}

fn scene_of(scene_id: SceneId) -> &'static SceneCopy {
    let found = SCENES.iter().find(|candidate| candidate.id == scene_id);
    let Some(found) = found else {
        return &SCENES[0];
    };
    found
}

fn next_scene_of(index: usize) -> Option<SceneId> {
    let next = SCENES.get(index + 1)?;
    Some(next.id)
}

fn labels_of(scene: &SceneCopy) -> MorphLabels {
    MorphLabels::new(scene.idle, scene.busy, scene.done)
}

fn action_icon_of(scene_id: SceneId) -> AnyElement {
    match scene_id {
        SceneId::Runs => PlayIcon::new().into_any_element(),
        SceneId::Inbox => ArchiveIcon::new().into_any_element(),
        SceneId::Tools => PlusIcon::new().into_any_element(),
        SceneId::Agents => BotIcon::new().into_any_element(),
    }
}

struct SceneSlot {
    key: Key,
    scene_id: SceneId,
    presence: PresenceRow,
    is_current: bool,
    action_state: MorphState,
    is_playing: bool,
    is_action_pressed: bool,
    on_action: Callback<()>,
}

component!(SceneSlot);

impl SceneSlot {
    #[track_caller]
    fn new(scene_id: SceneId, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            scene_id,
            presence,
            is_current: false,
            action_state: MorphState::Idle,
            is_playing: false,
            is_action_pressed: false,
            on_action: Callback::new(|()| {}),
        }
    }

    fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }

    fn action_state(mut self, action_state: MorphState) -> Self {
        self.action_state = action_state;
        self
    }

    fn is_playing(mut self, is_playing: bool) -> Self {
        self.is_playing = is_playing;
        self
    }

    fn is_action_pressed(mut self, is_action_pressed: bool) -> Self {
        self.is_action_pressed = is_action_pressed;
        self
    }

    fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for SceneSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            scene_id,
            presence,
            is_current,
            action_state,
            is_playing,
            is_action_pressed,
            on_action,
            ..
        } = self;

        let motion = crossfade_variants_of(prefers_reduced_motion(cx));
        let presence = use_row_presence(window, cx, presence, motion);
        let scene = scene_of(scene_id);
        let kept_state = use_hook(window, cx, || CopyValue::new(action_state));
        if is_current {
            kept_state.set(action_state);
        }
        let shown_state = kept_state.get();
        let slot = Look::new()
            .col_start(1)
            .row_start(1)
            .flex()
            .w_full()
            .flex_col()
            .items_center()
            .gap_6()
            .text_center();
        div()
            .look(cn([slot, presence.look()]))
            .child(SceneArt::new(scene_id).is_playing(is_playing))
            .child(
                div()
                    .look(Look::new().flex().max_w_96().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(scene.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(scene.description),
                    ),
            )
            .child(
                MorphButton::new()
                    .state(shown_state)
                    .labels(labels_of(scene))
                    .idle_icon(move || action_icon_of(scene_id))
                    .on_click(move |_| on_action.call(()))
                    .look(pressed_solid_of(is_action_pressed)),
            )
            .carried(presence)
    }
}

pub struct EmptyStates04 {
    key: Key,
}

component!(EmptyStates04);
ndekoui_gpui::default_new!(EmptyStates04);

impl EmptyStates04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptyStates04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scene_id = use_signal(window, cx, || FIRST_SCENE);
        let action_state = use_signal(window, cx, || MorphState::Idle);
        let message = use_signal(window, cx, || "");
        let (pressed, press) = use_press::<Control>(window, cx);
        let timeouts = use_timeouts(window, cx);
        let is_visible = use_document_visible(window, cx);
        let show_scene = move |id: SceneId| {
            timeouts.clear_all();
            action_state.set(MorphState::Idle);
            scene_id.set(id);
        };
        let run_action = move || {
            action_state.set(MorphState::Busy);
            timeouts.schedule(move || action_state.set(MorphState::Done), BUSY_MS);
            timeouts.schedule(move || action_state.set(MorphState::Idle), DONE_MS);
        };
        let press_lead = PRESS_LEAD_MS as f64;
        let mut steps = Vec::new();
        for index in 0..SCENES.len() {
            let press_action = press.clone();
            steps.push(AutoplayStep::new(LOOK_MS, move || {
                press_action.call(Control::Action);
            }));
            steps.push(AutoplayStep::new(press_lead, run_action));
            let Some(next_id) = next_scene_of(index) else {
                continue;
            };
            let press_tab = press.clone();
            steps.push(AutoplayStep::new(REST_MS, move || {
                press_tab.call(Control::Scene(next_id));
            }));
            steps.push(AutoplayStep::new(press_lead, move || show_scene(next_id)));
        }
        let autoplay = use_autoplay(
            window,
            cx,
            steps,
            AutoplayOptions::new()
                .loop_after(RESET_AFTER_MS)
                .on_reset(move || show_scene(FIRST_SCENE)),
        );
        let is_playing = autoplay.is_in_view() && is_visible();
        let is_silent = autoplay.is_autoplaying();
        let spoken = spoken_unless(is_silent, message.get()).to_string();
        let picked = scene_id.get();
        let pressed_values = vec![scene_id_text(picked).to_string()];
        let pick_scene = move |next_values: Vec<String>| {
            let Some(next) = next_values.first() else {
                return;
            };
            let Some(chosen) = scene_from_text(next) else {
                return;
            };
            show_scene(chosen.id);
            message.set(chosen.title);
        };
        let pressed_now = pressed.get();
        let is_action_pressed = pressed_now == Some(Control::Action);
        let shown_action_state = action_state.get();
        let swap = use_swap(window, cx, &picked, |scene_id: &SceneId| *scene_id);
        let slots = swap.rows().into_iter().map(|row| {
            SceneSlot::new(row.item, row.presence)
                .key(scene_id_text(row.key))
                .is_current(row.item == picked)
                .action_state(shown_action_state)
                .is_playing(is_playing)
                .is_action_pressed(is_action_pressed)
                .on_action(move |()| run_action())
        });
        let tabs = SCENES.iter().map(|item| {
            let is_pressed = pressed_now == Some(Control::Scene(item.id));
            ToggleGroupItem::new()
                .key(scene_id_text(item.id))
                .value(scene_id_text(item.id))
                .look(tab_look_of(is_pressed))
                .child(item.tab)
        });
        let mut paper = theme().card;
        if theme().is_dark {
            paper = theme().foreground.opacity(0.03);
        }
        let card = Look::new()
            .bg(paper)
            .ring(theme().hairline, theme().border)
            .w_full()
            .rounded(theme().radius_2xl)
            .p_2()
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
            ]);
        let stage = Look::new()
            .bg(theme().foreground.opacity(0.04))
            .relative()
            .grid()
            .grid_cols(1)
            .min_h(rems(26.0))
            .items_center()
            .rounded(theme().radius_2xl + px(-8.0))
            .p_6()
            .at_container(px(672.0), |look| look.p_10());

        div()
            .look(
                Look::new()
                    .container()
                    .relative()
                    .px_4()
                    .py_16()
                    .at_container(px(672.0), |look| look.px_6().py_24()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_col()
                            .items_center()
                            .gap_8(),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().max_w_full().overflow_x_scroll())
                            .child(
                                ToggleGroup::new()
                                    .aria_label("Empty states")
                                    .value(pressed_values)
                                    .on_value_change(pick_scene)
                                    .travel(true)
                                    .size(ToggleSize::Sm)
                                    .indicator_look(thumb_look())
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.05))
                                            .rounded(theme().radius_lg)
                                            .p_0p5(),
                                    )
                                    .children(tabs),
                            ),
                    )
                    .child(div().look(card).child(div().look(stage).children(slots))),
            )
            .child(LiveRegion::new().message(spoken))
            .child(autoplay.probe())
    }
}

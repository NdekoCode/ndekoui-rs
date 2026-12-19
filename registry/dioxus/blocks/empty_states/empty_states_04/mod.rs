pub mod data;
pub mod scenes;
pub mod use_scene_loops;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArchiveIcon, BotIcon, PlayIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::visibility::use_document_visible;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const TAB: &str = "h-7 rounded-md px-2.5 text-xs";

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

/// The control the demonstration shows a press on.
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

/// The scene a pressed tab names.
fn scene_from_text(text: &str) -> Option<&'static SceneCopy> {
    SCENES
        .iter()
        .find(|candidate| scene_id_text(candidate.id) == text)
}

/// Every scene id has its scene in `SCENES`.
fn scene_of(scene_id: SceneId) -> &'static SceneCopy {
    let found = SCENES.iter().find(|candidate| candidate.id == scene_id);
    let Some(found) = found else {
        return &SCENES[0];
    };
    found
}

/// The scene after the one at `index`, while there is one.
fn next_scene_of(index: usize) -> Option<SceneId> {
    let next = SCENES.get(index + 1)?;
    Some(next.id)
}

fn labels_of(scene: &SceneCopy) -> MorphLabels {
    MorphLabels::new(scene.idle, scene.busy, scene.done)
}

fn action_icon_of(scene_id: SceneId) -> Element {
    match scene_id {
        SceneId::Runs => rsx! {
            PlayIcon {}
        },
        SceneId::Inbox => rsx! {
            ArchiveIcon {}
        },
        SceneId::Tools => rsx! {
            PlusIcon {}
        },
        SceneId::Agents => rsx! {
            BotIcon {}
        },
    }
}

fn tab_class_of(pressed: Option<Control>, scene_id: SceneId) -> String {
    let is_pressed = pressed == Some(Control::Scene(scene_id));
    cn(&[TAB, pressed_quiet_of(is_pressed)])
}

/// One scene in the stage, crossfading in as it is picked and out as
/// another takes its place. While it leaves, its action keeps the state it
/// showed last, as React keeps the leaving element as it last drew it.
#[component]
fn SceneSlot(
    scene_id: SceneId,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_current: bool,
    action_state: MorphState,
    is_playing: bool,
    is_action_pressed: bool,
    on_action: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let scene = scene_of(scene_id);
    let mut kept_state = use_hook(|| CopyValue::new(action_state));
    if is_current {
        kept_state.set(action_state);
    }
    let shown_state = *kept_state.peek();
    let action_class = pressed_solid_of(is_action_pressed);
    rsx! {
        div {
            class: "flex w-full flex-col items-center gap-6 text-center",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            SceneArt { scene_id, is_playing }
            div { class: "flex max-w-sm flex-col gap-1.5",
                h3 { class: "text-base font-semibold text-balance", "{scene.title}" }
                p { class: "text-muted-foreground text-[13px] text-pretty", "{scene.description}" }
            }
            MorphButton {
                r#type: "button",
                state: shown_state,
                labels: labels_of(scene),
                idle_icon: action_icon_of(scene_id),
                onclick: move |_| on_action.call(()),
                class: action_class,
            }
        }
    }
}

/// Four empty states in one stage, each with a drawing whose parts breathe
/// while it is seen, a sentence on what is missing and the one action that
/// fills it. A demonstration walks through them until the first press.
#[component]
pub fn EmptyStates04() -> Element {
    let mut scene_id = use_signal(|| FIRST_SCENE);
    let mut action_state = use_signal(|| MorphState::Idle);
    let mut message = use_signal(String::new);
    let (pressed, press) = use_press::<Control>();
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_visible = use_document_visible();
    let mut show_scene = move |id: SceneId| {
        timeouts.clear_all();
        action_state.set(MorphState::Idle);
        scene_id.set(id);
    };
    let mut run_action = move || {
        action_state.set(MorphState::Busy);
        timeouts.schedule(move || action_state.set(MorphState::Done), BUSY_MS);
        timeouts.schedule(move || action_state.set(MorphState::Idle), DONE_MS);
    };
    let press_lead = PRESS_LEAD_MS as f64;
    let mut steps = Vec::new();
    for index in 0..SCENES.len() {
        steps.push(AutoplayStep::new(LOOK_MS, move || {
            press.call(Control::Action)
        }));
        steps.push(AutoplayStep::new(press_lead, run_action));
        let Some(next_id) = next_scene_of(index) else {
            continue;
        };
        let next_control = Control::Scene(next_id);
        steps.push(AutoplayStep::new(REST_MS, move || press.call(next_control)));
        steps.push(AutoplayStep::new(press_lead, move || show_scene(next_id)));
    }
    let options = AutoplayOptions::new()
        .loop_after(RESET_AFTER_MS)
        .on_reset(move || show_scene(FIRST_SCENE));
    let autoplay = use_autoplay(steps, options);
    let is_in_view = autoplay.is_in_view();
    let is_tab_shown = is_visible();
    let is_playing = is_in_view && is_tab_shown;
    let is_silent = autoplay.is_autoplaying();
    let spoken = spoken_unless(is_silent, &message.read()).to_string();
    let picked = scene_id();
    let pressed_values = vec![scene_id_text(picked).to_string()];
    let pick_scene = move |next_values: Vec<String>| {
        let Some(next) = next_values.first() else {
            return;
        };
        let Some(chosen) = scene_from_text(next) else {
            return;
        };
        show_scene(chosen.id);
        message.set(chosen.title.to_string());
    };
    let pressed_now = pressed();
    let is_action_pressed = pressed_now == Some(Control::Action);
    let shown_action_state = action_state();
    let swap = use_swap(&picked, |scene_id: &SceneId| *scene_id);
    let swap_rows = swap.rows();
    let swap_motion = crossfade_variants_of(should_reduce_motion());
    rsx! {
        div {
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            class: "@container px-4 py-16 @2xl:px-6 @2xl:py-24",
            div { class: "mx-auto flex max-w-3xl flex-col items-center gap-8",
                div { class: "relative max-w-full overflow-x-auto",
                    ToggleGroup {
                        aria_label: "Empty states",
                        value: pressed_values,
                        on_value_change: pick_scene,
                        travel: true,
                        size: ToggleSize::Sm,
                        indicator_class: THUMB,
                        class: "bg-foreground/[0.05] rounded-lg p-0.5",
                        for item in SCENES.iter() {
                            ToggleGroupItem {
                                key: "{scene_id_text(item.id)}",
                                value: scene_id_text(item.id),
                                class: tab_class_of(pressed_now, item.id),
                                "{item.tab}"
                            }
                        }
                    }
                }
                div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] w-full rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    div { class: "bg-foreground/[0.04] relative grid min-h-[26rem] place-items-center rounded-[calc(var(--radius-2xl)-0.5rem)] p-6 @2xl:p-10",
                        for row in swap_rows {
                            SceneSlot {
                                key: "{scene_id_text(row.key)}",
                                scene_id: row.item,
                                presence: row.presence,
                                motion: swap_motion,
                                is_current: row.item == picked,
                                action_state: shown_action_state,
                                is_playing,
                                is_action_pressed,
                                on_action: move |()| run_action(),
                            }
                        }
                    }
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

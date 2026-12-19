pub mod data;
pub mod scenes;
pub mod use_scene_loops;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArchiveIcon, BotIcon, PlayIcon, PlusIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::visibility::use_document_visible;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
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

fn action_icon_of(scene_id: SceneId) -> AnyView {
    match scene_id {
        SceneId::Runs => view! { <PlayIcon /> }.into_any(),
        SceneId::Inbox => view! { <ArchiveIcon /> }.into_any(),
        SceneId::Tools => view! { <PlusIcon /> }.into_any(),
        SceneId::Agents => view! { <BotIcon /> }.into_any(),
    }
}

fn scene_tab_of(item: &'static SceneCopy, pressed: Signal<Option<Control>>) -> impl IntoView {
    let control = Control::Scene(item.id);
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(control);
        cn(&[TAB, pressed_quiet_of(is_pressed)])
    });
    view! {
        <ToggleGroupItem value=scene_id_text(item.id) class=class>
            {item.tab}
        </ToggleGroupItem>
    }
}

/// The action state a scene shows: the live one while the scene is picked,
/// the last one it showed while it leaves, as React keeps the leaving
/// element as it last drew it.
fn kept_state_of(is_current: bool, state: MorphState, previous: Option<&MorphState>) -> MorphState {
    if is_current {
        return state;
    }
    let Some(previous) = previous else {
        return state;
    };
    *previous
}

/// One scene in the stage, crossfading in as it is picked and out as
/// another takes its place.
#[component]
fn SceneSlot(
    scene_id: SceneId,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    picked: RwSignal<SceneId>,
    action_state: RwSignal<MorphState>,
    is_playing: Signal<bool>,
    is_action_pressed: Signal<bool>,
    on_action: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let scene = scene_of(scene_id);
    let labels = labels_of(scene);
    let shown_state = Memo::new(move |previous: Option<&MorphState>| {
        let is_current = picked.get() == scene_id;
        let state = action_state.get();
        kept_state_of(is_current, state, previous)
    });
    let action_class =
        Signal::derive(move || pressed_solid_of(is_action_pressed.get()).to_string());
    view! {
        <div
            class="flex w-full flex-col items-center gap-6 text-center"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <SceneArt scene_id=scene_id is_playing=is_playing />
            <div class="flex max-w-sm flex-col gap-1.5">
                <h3 class="text-base font-semibold text-balance">{scene.title}</h3>
                <p class="text-muted-foreground text-[13px] text-pretty">{scene.description}</p>
            </div>
            <MorphButton
                r#type="button"
                state=shown_state
                labels=labels
                idle_icon=move || action_icon_of(scene_id)
                on_click=move |_| on_action.run(())
                class=action_class
            />
        </div>
    }
}

/// Four empty states in one stage, each with a drawing whose parts breathe
/// while it is seen, a sentence on what is missing and the one action that
/// fills it. A demonstration walks through them until the first press.
#[component]
pub fn EmptyStates04() -> impl IntoView {
    let scene_id = RwSignal::new(FIRST_SCENE);
    let action_state = RwSignal::new(MorphState::Idle);
    let message = RwSignal::new(String::new());
    let (pressed, press) = use_press::<Control>();
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_visible = use_document_visible();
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
        steps.push(AutoplayStep::new(LOOK_MS, move || {
            press.run(Control::Action)
        }));
        steps.push(AutoplayStep::new(press_lead, run_action));
        let Some(next_id) = next_scene_of(index) else {
            continue;
        };
        let next_control = Control::Scene(next_id);
        steps.push(AutoplayStep::new(REST_MS, move || press.run(next_control)));
        steps.push(AutoplayStep::new(press_lead, move || show_scene(next_id)));
    }
    let options = AutoplayOptions::new()
        .loop_after(RESET_AFTER_MS)
        .on_reset(move || show_scene(FIRST_SCENE));
    let Autoplay {
        node_ref,
        is_in_view,
        is_autoplaying,
        ..
    } = use_autoplay::<Div>(steps, options);
    let is_playing = Signal::derive(move || {
        let is_in_view = is_in_view.get();
        let is_tab_shown = is_visible.get();
        is_in_view && is_tab_shown
    });
    let spoken = Signal::derive(move || {
        let is_silent = is_autoplaying.get();
        message.with(|message| spoken_unless(is_silent, message).to_string())
    });
    let pressed_values = Signal::derive(move || {
        let picked = scene_id_text(scene_id.get());
        vec![picked.to_string()]
    });
    let pick_scene = move |next_values: Vec<String>| {
        let Some(next) = next_values.first() else {
            return;
        };
        let Some(picked) = scene_from_text(next) else {
            return;
        };
        show_scene(picked.id);
        message.set(picked.title.to_string());
    };
    let tabs = move || {
        let tabs = SCENES.iter().map(|item| scene_tab_of(item, pressed));
        tabs.collect_view()
    };
    let is_action_pressed = Signal::derive(move || pressed.get() == Some(Control::Action));
    let on_action = Callback::new(move |()| run_action());
    let swap = use_swap(scene_id, |scene_id: &SceneId| *scene_id);
    let swap_motion = Signal::derive(move || crossfade_variants_of(should_reduce_motion.get()));
    view! {
        <div node_ref=node_ref class="@container px-4 py-16 @2xl:px-6 @2xl:py-24">
            <div class="mx-auto flex max-w-3xl flex-col items-center gap-8">
                <div class="relative max-w-full overflow-x-auto">
                    <ToggleGroup
                        attr:aria-label="Empty states"
                        value=pressed_values
                        on_value_change=pick_scene
                        travel=true
                        size=ToggleSize::Sm
                        indicator_class=THUMB
                        class="bg-foreground/[0.05] rounded-lg p-0.5"
                    >
                        {tabs}
                    </ToggleGroup>
                </div>
                <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] w-full rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <div class="bg-foreground/[0.04] relative grid min-h-[26rem] place-items-center rounded-[calc(var(--radius-2xl)-0.5rem)] p-6 @2xl:p-10">
                        <For each=move || swap.rows() key=|row| row.key let:row>
                            <SceneSlot
                                scene_id=row.item
                                presence=row.presence
                                motion=swap_motion
                                picked=scene_id
                                action_state=action_state
                                is_playing=is_playing
                                is_action_pressed=is_action_pressed
                                on_action=on_action
                            />
                        </For>
                    </div>
                </div>
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

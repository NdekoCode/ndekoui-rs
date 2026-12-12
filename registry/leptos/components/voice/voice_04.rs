use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::icons::{MicIcon, PhoneOffIcon};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::canvas::{Pen, pen_of, token_of, watch_theme};
use super::parts::level::follow_level;
use super::parts::particle_field::{
    FieldFrame, FieldGeometry, FieldPalette, ParticleField, create_field, draw_field, geometry_of,
    level_of, settle_field, step_field, still_frame_of,
};
use super::parts::use_play_while_seen::use_play_while_seen;
use super::parts::voice_state::{
    VoiceState, ease_weights, one_hot_of, voice_state_labels, voice_state_word_of,
};

const ORB_SIZE: f64 = 200.0;

const ORB_STYLE: &str = "width:200px;height:200px";

const STATE_EASE_S: f64 = 0.25;

/// A frame is skipped when the last one is younger than this: the sphere
/// never draws above about 66 frames a second.
const MIN_FRAME_MS: f64 = 15.0;

/// A long stall (a tab that was hidden) moves the springs by this much at
/// most.
const MAX_STEP_S: f64 = 0.05;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

/// Listens, thinks and speaks once, then listens again before the
/// demonstration ends the call.
const CALL_MS: f64 = 9300.0;

const CALL: &str = "call";

type SharedField = Rc<RefCell<ParticleField>>;

type FieldHolder = StoredValue<Option<SharedField>, LocalStorage>;

type FrameRequest = StoredValue<Option<AnimationFrameRequestHandle>>;

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn palette_of(canvas: &Element) -> FieldPalette {
    FieldPalette {
        primary: token_of(canvas, "--primary"),
        foreground: token_of(canvas, "--foreground"),
    }
}

fn field_of(holder: FieldHolder) -> SharedField {
    let existing = holder.with_value(Clone::clone);
    if let Some(field) = existing {
        return field;
    }
    let created = Rc::new(RefCell::new(create_field()));
    holder.set_value(Some(created.clone()));
    created
}

/// The sphere while it plays: drawn each frame from the state it eases
/// towards and the level of the simulated voice.
struct OrbRun {
    pen: Pen,
    field: SharedField,
    geometry: FieldGeometry,
    frame: FieldFrame,
    palette: Rc<RefCell<FieldPalette>>,
    state: Signal<VoiceState>,
    started_at: f64,
    last: f64,
}

fn request_frame(run: &Rc<RefCell<OrbRun>>, request: FrameRequest) {
    let next = run.clone();
    let requested = request_animation_frame_with_handle(move || draw_frame(&next, request));
    request.try_set_value(requested.ok());
}

fn draw_frame(run: &Rc<RefCell<OrbRun>>, request: FrameRequest) {
    request_frame(run, request);
    let now = now_of();
    let mut current = run.borrow_mut();
    let since_last = now - current.last;
    if since_last < MIN_FRAME_MS {
        return;
    }
    current.last = now;
    let step = (since_last / 1000.0).min(MAX_STEP_S);
    let elapsed = now - current.started_at;
    let decay = (-step / STATE_EASE_S).exp();
    let state_ease = 1.0 - decay;
    let target_weights = one_hot_of(current.state.get_untracked());
    ease_weights(&mut current.frame.weights, &target_weights, state_ease);
    let target = level_of(&current.frame.weights, elapsed);
    current.frame.level = follow_level(current.frame.level, target, step);
    current.frame.seconds = elapsed / 1000.0;
    let frame = current.frame;
    let mut field = current.field.borrow_mut();
    step_field(&mut field, &frame, step);
    let palette = current.palette.borrow();
    draw_field(&current.pen, current.geometry, &mut field, &frame, &palette);
}

/// A sphere of particles that turns, breathes and swells with the voice:
/// neutral while it listens, in the brand colour while the agent speaks.
/// It draws only while someone can see it, and holds one still frame
/// under reduced motion.
#[component]
fn ParticleOrb(#[prop(into)] state: Signal<VoiceState>) -> impl IntoView {
    let seen = use_play_while_seen::<Canvas>();
    let canvas_ref = seen.node_ref;
    let is_playing = seen.is_playing;
    let field = StoredValue::new_local(None::<SharedField>);
    let request = StoredValue::new(None::<AnimationFrameRequestHandle>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        if is_playing.get() {
            return;
        }
        let current = state.get();
        let Some(pen) = pen_of(&canvas, ORB_SIZE) else {
            return;
        };
        let shared = field_of(field);
        let geometry = geometry_of(ORB_SIZE);
        let frame = still_frame_of(current);
        let surface = Element::from(canvas);
        settle_field(&mut shared.borrow_mut(), &frame);
        let draw_still = move || {
            let palette = palette_of(&surface);
            draw_field(&pen, geometry, &mut shared.borrow_mut(), &frame, &palette);
        };
        draw_still();
        let watch = watch_theme(draw_still);
        // Owned by this run of the effect, so the watch stops with it.
        StoredValue::new_local(watch);
    });
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        if !is_playing.get() {
            return;
        }
        let Some(pen) = pen_of(&canvas, ORB_SIZE) else {
            return;
        };
        let shared = field_of(field);
        let geometry = geometry_of(ORB_SIZE);
        let weights = one_hot_of(state.get_untracked());
        let frame = FieldFrame {
            weights,
            level: 0.0,
            seconds: 0.0,
        };
        let surface = Element::from(canvas);
        let palette = Rc::new(RefCell::new(palette_of(&surface)));
        let followed = palette.clone();
        let watch = watch_theme(move || {
            let fresh = palette_of(&surface);
            *followed.borrow_mut() = fresh;
        });
        let started_at = now_of();
        let run = OrbRun {
            pen,
            field: shared,
            geometry,
            frame,
            palette,
            state,
            started_at,
            last: started_at,
        };
        let run = Rc::new(RefCell::new(run));
        request_frame(&run, request);
        on_cleanup(move || {
            let pending = request.try_get_value().flatten();
            if let Some(pending) = pending {
                pending.cancel();
            }
        });
        StoredValue::new_local(watch);
    });
    view! {
        <canvas node_ref=canvas_ref aria-hidden="true" style=ORB_STYLE class="block"></canvas>
    }
}

/// The two looks of the call button.
#[derive(Clone, Copy, PartialEq)]
enum CallKey {
    Start,
    End,
}

fn call_key_of(is_calling: bool) -> CallKey {
    if is_calling {
        return CallKey::End;
    }
    CallKey::Start
}

fn key_name_of(key: CallKey) -> &'static str {
    match key {
        CallKey::Start => "start",
        CallKey::End => "end",
    }
}

fn variant_of(key: CallKey) -> ButtonVariant {
    match key {
        CallKey::Start => ButtonVariant::Default,
        CallKey::End => ButtonVariant::Outline,
    }
}

fn call_view_of(key: CallKey) -> AnyView {
    match key {
        CallKey::Start => view! {
            <span class="flex items-center gap-1.5">
                <MicIcon />
                "Start talking"
            </span>
        }
        .into_any(),
        CallKey::End => view! {
            <span class="flex items-center gap-1.5">
                <PhoneOffIcon />
                "End call"
            </span>
        }
        .into_any(),
    }
}

fn press_class_of(is_calling: bool, is_pressed: bool) -> &'static str {
    if is_calling {
        return pressed_quiet_of(is_pressed);
    }
    pressed_solid_of(is_pressed)
}

fn turn_ms_of(state: VoiceState) -> u64 {
    match state {
        VoiceState::Idle => 0,
        VoiceState::Listening => 2800,
        VoiceState::Thinking => 1900,
        VoiceState::Speaking => 3200,
    }
}

fn next_state_of(state: VoiceState) -> VoiceState {
    match state {
        VoiceState::Idle => VoiceState::Idle,
        VoiceState::Listening => VoiceState::Thinking,
        VoiceState::Thinking => VoiceState::Speaking,
        VoiceState::Speaking => VoiceState::Listening,
    }
}

/// A voice call with an agent: a sphere of particles listens, thinks and
/// speaks in turn, with its state rolling under it and a button to start
/// or end the call.
#[component]
pub fn Voice04() -> impl IntoView {
    let state = RwSignal::new(VoiceState::Idle);
    let (pressed, press) = use_press::<&'static str>();
    let is_tab_visible = use_document_visible();
    let is_calling = Signal::derive(move || state.get() != VoiceState::Idle);
    let call_key = Signal::derive(move || call_key_of(is_calling.get()));
    let start_call = move || state.set(VoiceState::Listening);
    let end_call = move || state.set(VoiceState::Idle);
    let toggle_call = move |_| {
        if is_calling.get_untracked() {
            end_call();
            return;
        }
        start_call();
    };
    let steps = vec![
        AutoplayStep::new(1500.0, move || press.run(CALL)),
        AutoplayStep::new(PRESS_LEAD, start_call),
        AutoplayStep::new(CALL_MS, move || press.run(CALL)),
        AutoplayStep::new(PRESS_LEAD, end_call),
        AutoplayStep::new(2200.0, hold),
    ];
    let options = AutoplayOptions::new().loop_after(700.0).on_reset(end_call);
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_in_view = autoplay.is_in_view;
    let is_on_screen = Signal::derive(move || {
        let in_view = is_in_view.get();
        let tab_visible = is_tab_visible.get();
        in_view && tab_visible
    });
    Effect::new(move |_| {
        let current = state.get();
        let calling = current != VoiceState::Idle;
        let on_screen = is_on_screen.get();
        let should_turn = calling && on_screen;
        if !should_turn {
            return;
        }
        let next = next_state_of(current);
        let delay = Duration::from_millis(turn_ms_of(current));
        let timer = set_timeout_with_handle(move || state.set(next), delay);
        let Ok(timer) = timer else {
            return;
        };
        on_cleanup(move || timer.clear());
    });
    use_kept_height(autoplay.node_ref);
    let word = Signal::derive(move || voice_state_word_of(state.get()).to_string());
    let message = Signal::derive(move || {
        let is_silent = autoplay.is_autoplaying.get();
        let spoken = voice_state_word_of(state.get());
        spoken_unless(is_silent, spoken).to_string()
    });
    let variant = Signal::derive(move || variant_of(call_key.get()));
    let button_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(CALL);
        press_class_of(is_calling.get(), is_pressed).to_string()
    });
    let swap_key = Signal::derive(move || key_name_of(call_key.get()).to_string());
    let call_view = move || call_view_of(call_key.get());
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full max-w-[22rem] flex-col items-center gap-4">
            <div class="bg-card hairline-ring ring-border flex w-full flex-col items-center gap-3 rounded-xl px-4 pt-6 pb-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <ParticleOrb state=state />
                <div class="flex flex-col items-center gap-0.5">
                    <p class="text-sm font-medium">
                        <WordRoll text=word labels=voice_state_labels() />
                    </p>
                    <p class="text-muted-foreground text-xs">"Simulated voice"</p>
                </div>
                <Button r#type="button" variant=variant on_click=toggle_call class=button_class>
                    <AnimatedSize
                        r#as=AnimatedSizeAs::Span
                        axis=SizeAxis::Width
                        content_class="flex items-center"
                    >
                        <Swap swap_key=swap_key>{call_view}</Swap>
                    </AnimatedSize>
                </Button>
            </div>
            <LiveRegion message=message />
        </div>
    }
}

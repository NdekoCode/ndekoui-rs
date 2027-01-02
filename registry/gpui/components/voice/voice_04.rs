use gpui::canvas;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::icons::{MicIcon, PhoneOffIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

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

use super::parts::level::follow_level;
use super::parts::particle_field::{FieldFrame, ParticleField, sound_level_of};
use super::parts::use_play_while_seen::use_play_while_seen;
use super::parts::voice_state::{
    StateWeights, VoiceState, voice_state_labels, voice_state_word_of,
};

const ORB_SIDE: f32 = 200.0;

const MS_PER_SECOND: f64 = 1000.0;

const MAX_STEP_S: f64 = 0.05;

const STATE_EASE_S: f64 = 0.25;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const CALL_MS: f64 = 9300.0;

const CALL: &str = "call";

/// The sphere as it moves, from one frame to the next.
struct Sphere {
    field: ParticleField,
    frame: FieldFrame,
    is_moving: bool,
    last_time: f64,
}

impl Sphere {
    fn new(state: VoiceState) -> Self {
        Self {
            field: ParticleField::new(),
            frame: FieldFrame::still_of(state),
            is_moving: false,
            last_time: 0.0,
        }
    }

    fn rest(&mut self, state: VoiceState) {
        let frame = FieldFrame::still_of(state);
        self.field.settle(&frame);
        self.frame = frame;
        self.is_moving = false;
    }

    fn start(&mut self, state: VoiceState, time: f64) {
        self.frame.weights = StateWeights::only(state);
        self.frame.level = 0.0;
        self.is_moving = true;
        self.last_time = time;
    }

    fn advance(&mut self, state: VoiceState, time: f64) {
        if !self.is_moving {
            self.start(state, time);
        }
        let since_last = time - self.last_time;
        let step = (since_last / MS_PER_SECOND).min(MAX_STEP_S);
        self.last_time = time;
        let ease = 1.0 - (-step / STATE_EASE_S).exp();
        self.frame.weights.ease_to(state, ease);
        let target = sound_level_of(&self.frame.weights, time);
        self.frame.level = follow_level(self.frame.level, target, step);
        self.frame.seconds = time / MS_PER_SECOND;
        self.field.step(&self.frame, step);
    }
}

struct ParticleOrb {
    key: Key,
    state: VoiceState,
}

component!(ParticleOrb);

impl ParticleOrb {
    #[track_caller]
    fn new(state: VoiceState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for ParticleOrb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let seen = use_play_while_seen(window, cx);
        let time = use_running_time(window, cx, seen.is_playing);
        let kept = use_hook(window, cx, || CopyValue::new(Sphere::new(state)));
        let mut sphere = kept.write();
        if seen.is_playing {
            sphere.advance(state, time);
        } else {
            sphere.rest(state);
        }
        let drawing = sphere.field.drawing(&sphere.frame, f64::from(ORB_SIDE));
        let painted = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| drawing.paint(window, bounds),
        );
        div()
            .look(Look::new().relative().size(px(ORB_SIDE)))
            .child(painted.size_full())
            .child(seen.probe())
    }
}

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

fn call_view_of(key: CallKey) -> AnyElement {
    match key {
        CallKey::Start => div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(MicIcon::new())
            .child("Start talking")
            .into_any_element(),
        CallKey::End => div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(PhoneOffIcon::new())
            .child("End call")
            .into_any_element(),
    }
}

fn press_look_of(is_calling: bool, is_pressed: bool) -> Look {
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

fn stop(task: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *task.write());
    if let Some(running) = running {
        running.cancel();
    }
}

async fn take_turn(current: VoiceState, state: Signal<VoiceState>) {
    wait_ms(turn_ms_of(current)).await;
    state.set(next_state_of(current));
}

pub struct Voice04 {
    key: Key,
}

component!(Voice04);
ndekoui_gpui::default_new!(Voice04);

#[allow(dead_code)]
impl Voice04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Voice04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || VoiceState::Idle);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let is_tab_visible = use_document_visible(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(1500.0, {
                    let press = press.clone();
                    move || press.call(CALL)
                }),
                AutoplayStep::new(PRESS_LEAD, move || state.set(VoiceState::Listening)),
                AutoplayStep::new(CALL_MS, move || press.call(CALL)),
                AutoplayStep::new(PRESS_LEAD, move || state.set(VoiceState::Idle)),
                AutoplayStep::new(2200.0, hold),
            ],
            AutoplayOptions::new()
                .loop_after(700.0)
                .on_reset(move || state.set(VoiceState::Idle)),
        );
        let kept = use_kept_height(window, cx);
        let turn = use_hook(window, cx, || CopyValue::new(None::<Task>));
        use_drop(window, cx, {
            let turn = turn.clone();
            move || stop(turn)
        });
        use_effect(window, cx, move || {
            let current = state();
            let in_view = autoplay.is_in_view();
            let tab_visible = is_tab_visible();
            let is_on_screen = in_view && tab_visible;
            let is_calling = current != VoiceState::Idle;
            stop(turn);
            let should_turn = is_calling && is_on_screen;
            if !should_turn {
                return;
            }
            let task = spawn(take_turn(current, state));
            turn.set(Some(task));
        });
        let shown = state();
        let is_calling = shown != VoiceState::Idle;
        let key = call_key_of(is_calling);
        let word = voice_state_word_of(shown);
        let message = spoken_unless(autoplay.is_autoplaying(), word).to_string();
        let is_pressed = pressed() == Some(CALL);
        let button_look = press_look_of(is_calling, is_pressed);
        let toggle_call = move |_| {
            if is_calling {
                state.set(VoiceState::Idle);
                return;
            }
            state.set(VoiceState::Listening);
        };
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_4(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .w_full()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .px_4()
                            .pt_6()
                            .pb_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(ParticleOrb::new(shown))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(WordRoll::new().text(word).labels(voice_state_labels())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Simulated voice"),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(button_look)
                            .r#type("button")
                            .variant(variant_of(key))
                            .on_click(toggle_call)
                            .child(
                                AnimatedSize::new()
                                    .r#as(AnimatedSizeAs::Span)
                                    .axis(SizeAxis::Width)
                                    .content_look(Look::new().flex().items_center())
                                    .child(
                                        Swap::new()
                                            .swap_key(key_name_of(key))
                                            .content(move || call_view_of(key)),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

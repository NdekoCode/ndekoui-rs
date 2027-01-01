use std::ops::Range;

use gpui::{Overflow, Role};
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters, letter_parts};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, Glide, Look as LetterLook, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_entering_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const SEGMENT_DURATION: f64 = 0.3;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

const FADED: LetterLook = LetterLook {
    opacity: Some(0.0),
    ..LetterLook::NONE
};

const OPAQUE: LetterLook = LetterLook {
    opacity: Some(1.0),
    ..LetterLook::NONE
};

#[allow(dead_code, reason = "an app uses only some of the presets")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEffectPreset {
    Blur,
    FadeInBlur,
    Scale,
    #[default]
    Fade,
    Slide,
}

#[allow(dead_code, reason = "an app uses only some of the segments")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEffectPer {
    #[default]
    Word,
    Char,
    Line,
}

#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEffectAs {
    #[default]
    P,
    H3,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEffectVariants {
    pub hidden: Vec<LetterLook>,
    pub visible: LetterLook,
    pub exit: LetterLook,
    pub transition: Option<Transition>,
    pub stagger: Option<f64>,
}

#[derive(Clone, PartialEq)]
struct Plan {
    hidden: Vec<LetterLook>,
    visible: LetterLook,
    exit: LetterLook,
    transition: Transition,
    stagger: f64,
    delay: f64,
}

impl Plan {
    fn hidden_look_of(&self, index: usize) -> LetterLook {
        let place = index.checked_rem(self.hidden.len());
        let look = place.and_then(|place| self.hidden.get(place));
        look.copied().unwrap_or(LetterLook::NONE)
    }

    fn total_of(&self, count: usize) -> f64 {
        let last_index = count.saturating_sub(1);
        let waiting = self.delay + last_index as f64 * self.stagger;
        let moving = self.transition.milliseconds() / MILLISECONDS_PER_SECOND;
        waiting + moving
    }

    fn target_of(&self, is_shown: bool) -> LetterMove {
        if is_shown {
            return LetterMove::of(&self.visible);
        }
        LetterMove::of(&self.exit)
    }

    /// Seconds the part waits: from the first one on the way in, from the last one on the way out.
    fn delay_of(&self, is_shown: bool, index: usize, count: usize) -> f64 {
        let mut rank = index;
        if !is_shown {
            rank = count.saturating_sub(index + 1);
        }
        self.delay + rank as f64 * self.stagger
    }
}

fn looks_of(preset: TextEffectPreset) -> [LetterLook; 2] {
    match preset {
        TextEffectPreset::Blur => {
            let hidden = LetterLook {
                filter: Some("blur(12px)"),
                ..FADED
            };
            let visible = LetterLook {
                filter: Some("blur(0px)"),
                ..OPAQUE
            };
            [hidden, visible]
        }
        TextEffectPreset::FadeInBlur => {
            let hidden = LetterLook {
                y: Some(20.0),
                filter: Some("blur(12px)"),
                ..FADED
            };
            let visible = LetterLook {
                y: Some(0.0),
                filter: Some("blur(0px)"),
                ..OPAQUE
            };
            [hidden, visible]
        }
        TextEffectPreset::Scale => {
            let hidden = LetterLook {
                scale: Some(0.0),
                ..FADED
            };
            let visible = LetterLook {
                scale: Some(1.0),
                ..OPAQUE
            };
            [hidden, visible]
        }
        TextEffectPreset::Fade => [FADED, OPAQUE],
        TextEffectPreset::Slide => {
            let hidden = LetterLook {
                y: Some(20.0),
                ..FADED
            };
            let visible = LetterLook {
                y: Some(0.0),
                ..OPAQUE
            };
            [hidden, visible]
        }
    }
}

fn variants_of(preset: TextEffectPreset) -> TextEffectVariants {
    let [hidden, visible] = looks_of(preset);
    TextEffectVariants {
        hidden: vec![hidden],
        visible,
        exit: hidden,
        transition: None,
        stagger: None,
    }
}

fn default_stagger_of(per: TextEffectPer) -> f64 {
    match per {
        TextEffectPer::Char => 0.03,
        TextEffectPer::Word => 0.05,
        TextEffectPer::Line => 0.1,
    }
}

fn segment_transition_of(variant: Option<Transition>, duration: f64) -> Transition {
    match variant {
        None => Transition::tween(duration, EASE_OUT),
        Some(Transition::Tween { ease, .. }) => Transition::tween(duration, ease),
        Some(other) => other,
    }
}

/// Words and the spaces between them, each a segment of its own.
fn word_segments(text: &str) -> Vec<Range<usize>> {
    let mut segments = Vec::new();
    let mut start = 0;
    let mut was_space = false;
    for (index, character) in text.char_indices() {
        let is_space = character.is_whitespace();
        if is_space != was_space {
            segments.push(start..index);
            start = index;
        }
        was_space = is_space;
    }
    segments.push(start..text.len());
    segments
}

fn line_segments(text: &str) -> Vec<Range<usize>> {
    let mut segments = Vec::new();
    let mut start = 0;
    for line in text.split('\n') {
        let end = start + line.len();
        segments.push(start..end);
        start = end + 1;
    }
    segments
}

fn segments_of(text: &str, per: TextEffectPer) -> Vec<Range<usize>> {
    match per {
        TextEffectPer::Char => letter_parts(text),
        TextEffectPer::Word => word_segments(text),
        TextEffectPer::Line => line_segments(text),
    }
}

fn container_motion_of(transition: Transition, exit_duration: f64) -> PresenceMotion {
    let opaque = Target {
        opacity: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        animate: opaque,
        exit: opaque,
        transition,
        delay: 0.0,
        exit_transition: Transition::tween(exit_duration, EASE_OUT),
        exit_delay: 0.0,
    }
}

pub struct TextEffect {
    key: Key,
    text: SharedString,
    per: TextEffectPer,
    r#as: TextEffectAs,
    variants: Option<TextEffectVariants>,
    look: Look,
    preset: TextEffectPreset,
    delay: f64,
    speed_reveal: f64,
    speed_segment: f64,
    trigger: bool,
    on_animation_complete: Option<EventHandler<()>>,
    on_animation_start: Option<EventHandler<()>>,
    segment_wrapper_look: Look,
    container_transition: Transition,
    segment_transition: Option<Transition>,
}

component!(TextEffect);
ndekoui_gpui::default_new!(TextEffect);

impl TextEffect {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            per: TextEffectPer::default(),
            r#as: TextEffectAs::default(),
            variants: None,
            look: Look::new(),
            preset: TextEffectPreset::default(),
            delay: 0.0,
            speed_reveal: 1.0,
            speed_segment: 1.0,
            trigger: true,
            on_animation_complete: None,
            on_animation_start: None,
            segment_wrapper_look: Look::new(),
            container_transition: DEFAULT_FADE,
            segment_transition: None,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn per(mut self, per: TextEffectPer) -> Self {
        self.per = per;
        self
    }

    pub fn r#as(mut self, element: TextEffectAs) -> Self {
        self.r#as = element;
        self
    }

    pub fn variants(mut self, variants: TextEffectVariants) -> Self {
        self.variants = Some(variants);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn preset(mut self, preset: TextEffectPreset) -> Self {
        self.preset = preset;
        self
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }

    pub fn speed_reveal(mut self, speed_reveal: f64) -> Self {
        self.speed_reveal = speed_reveal;
        self
    }

    pub fn speed_segment(mut self, speed_segment: f64) -> Self {
        self.speed_segment = speed_segment;
        self
    }

    pub fn trigger(mut self, trigger: bool) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn on_animation_complete(mut self, handler: impl Fn(()) + 'static) -> Self {
        self.on_animation_complete = Some(Callback::new(handler));
        self
    }

    pub fn on_animation_start(mut self, handler: impl Fn(()) + 'static) -> Self {
        self.on_animation_start = Some(Callback::new(handler));
        self
    }

    /// Only its overflow counts: hidden, a part shows inside its own box.
    pub fn segment_wrapper_look(mut self, segment_wrapper_look: Look) -> Self {
        self.segment_wrapper_look = segment_wrapper_look;
        self
    }

    pub fn container_transition(mut self, transition: Transition) -> Self {
        self.container_transition = transition;
        self
    }

    pub fn segment_transition(mut self, transition: Transition) -> Self {
        self.segment_transition = Some(transition);
        self
    }

    fn plan(&self) -> Plan {
        let variants = self.variants.clone();
        let variants = variants.unwrap_or_else(|| variants_of(self.preset));
        let duration = SEGMENT_DURATION / self.speed_segment;
        let default_transition = segment_transition_of(variants.transition, duration);
        let default_stagger = default_stagger_of(self.per) / self.speed_reveal;
        Plan {
            hidden: variants.hidden,
            visible: variants.visible,
            exit: variants.exit,
            transition: self.segment_transition.unwrap_or(default_transition),
            stagger: variants.stagger.unwrap_or(default_stagger),
            delay: self.delay,
        }
    }
}

impl RenderOnce for TextEffect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plan = self.plan();
        let mut wrapper_look = self.segment_wrapper_look;
        let is_clipped = wrapper_look.style().overflow.y == Some(Overflow::Hidden);
        let count = segments_of(&self.text, self.per).len();
        let total_ms = plan.total_of(count) * MILLISECONDS_PER_SECOND;
        let has_played = use_hook(window, cx, || CopyValue::new(false));
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let on_start = self.on_animation_start.clone();
        let on_complete = self.on_animation_complete.clone();
        use_reactive_effect(window, cx, self.trigger, move |is_shown| {
            if let Some(last) = *timer.peek() {
                last.clear();
            }
            let is_first = !*has_played.peek();
            let has_nothing_to_play = is_first && !is_shown;
            if has_nothing_to_play {
                return;
            }
            has_played.set(true);
            if let Some(on_start) = &on_start {
                on_start.call(());
            }
            let Some(on_complete) = on_complete.clone() else {
                return;
            };
            let next = start_timeout(move || on_complete.call(()), total_ms as u64);
            timer.set(Some(next));
        });
        let shown: Vec<u8> = self.trigger.then_some(0).into_iter().collect();
        let key_of = |key: &u8| *key;
        let list = use_entering_presence_list(window, cx, &shown, key_of, PresenceMode::PopLayout);
        let mut rows = Vec::new();
        for row in list.rows() {
            let row = EffectText {
                key: Key::here().named(usize::from(row.key)),
                presence: row.presence,
                text: self.text.clone(),
                per: self.per,
                element: self.r#as,
                look: self.look.clone(),
                plan: plan.clone(),
                container_transition: self.container_transition,
                is_shown: self.trigger,
                is_clipped,
            };
            rows.push(row);
        }
        div().relative().children(rows)
    }
}

struct EffectText {
    key: Key,
    presence: PresenceRow,
    text: SharedString,
    per: TextEffectPer,
    element: TextEffectAs,
    look: Look,
    plan: Plan,
    container_transition: Transition,
    is_shown: bool,
    is_clipped: bool,
}

component!(EffectText);

/// Where every part leaves from, and since when.
#[derive(Clone)]
struct EffectRun {
    from: Vec<LetterMove>,
    is_shown: bool,
    started_at: f64,
}

fn moves_at(run: &EffectRun, plan: &Plan, should_reduce_motion: bool, now: f64) -> Vec<LetterMove> {
    let target = plan.target_of(run.is_shown);
    let glide = Glide::new(&plan.transition, 0.0, 1.0, 0.0);
    let count = run.from.len();
    let mut moves = Vec::new();
    for (index, from) in run.from.iter().enumerate() {
        let delay = plan.delay_of(run.is_shown, index, count) * MILLISECONDS_PER_SECOND;
        let elapsed = now - run.started_at - delay;
        let mut share = 0.0;
        let has_started = elapsed >= 0.0;
        if has_started {
            share = glide.sample(elapsed).value;
        }
        let mut moved = from.toward(&target, share as f32);
        if should_reduce_motion {
            let opacity = moved.opacity;
            moved = LetterMove { opacity, ..target };
        }
        moves.push(moved);
    }
    moves
}

impl RenderOnce for EffectText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let now = now_ms();
        let segments = segments_of(&self.text, self.per);
        let count = segments.len();
        let plan = self.plan;
        let is_shown = self.is_shown;
        let hidden_move = |index: usize| LetterMove::of(&plan.hidden_look_of(index));
        let run = use_hook(window, cx, || {
            let from = (0..count).map(hidden_move).collect();
            CopyValue::new(EffectRun {
                from,
                is_shown,
                started_at: now,
            })
        });
        let has_turned = run.peek().is_shown != is_shown;
        if has_turned {
            let from = moves_at(&run.peek(), &plan, should_reduce_motion, now);
            run.set(EffectRun {
                from,
                is_shown,
                started_at: now,
            });
        }
        let has_new_length = run.peek().from.len() != count;
        if has_new_length {
            let resting = plan.target_of(is_shown);
            run.write().from.resize(count, resting);
        }
        let moves = moves_at(&run.peek(), &plan, should_reduce_motion, now);
        let total = plan.total_of(count);
        let elapsed = now - run.peek().started_at;
        let is_moving = elapsed < total * MILLISECONDS_PER_SECOND;
        if is_moving {
            window.request_animation_frame();
        }
        let motion = container_motion_of(self.container_transition, total);
        let presence = use_row_presence(window, cx, self.presence, motion);
        let draw = move |part: LetterPart| moves[part.index];
        let letters = Letters::new(self.text, segments, draw).clipped(self.is_clipped);
        let is_heading = self.element == TextEffectAs::H3;
        let look = cn([self.look, presence.look()]);
        div()
            .id("text")
            .when(is_heading, |heading| {
                heading.role(Role::Heading).aria_level(3)
            })
            .look(look)
            .child(letters)
            .carried(presence)
    }
}

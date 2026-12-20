use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{
    CubicBezier, Look, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_entering_presence_list, use_entrance, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

/// motion's `easeOut`, which a transition without an `ease` takes.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

/// How motion fades an element that carries no transition.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// How long a segment moves at a `speed_segment` of 1, in seconds.
const SEGMENT_DURATION: f64 = 0.3;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

const SEGMENT_CLASS: &str = "inline-block whitespace-pre";

const FADED: Look = Look {
    opacity: Some(0.0),
    ..Look::NONE
};

const OPAQUE: Look = Look {
    opacity: Some(1.0),
    ..Look::NONE
};

/// How the segments move, from a list of ready looks.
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

/// What moves on its own: each word, each letter or each line.
#[allow(dead_code, reason = "an app uses only some of the segments")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEffectPer {
    #[default]
    Word,
    Char,
    Line,
}

/// The element `TextEffect` draws, as its `as` prop.
#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEffectAs {
    #[default]
    P,
    H3,
}

/// How the segments look and move, instead of a preset.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEffectVariants {
    /// How a segment looks before it enters. With several looks, the
    /// segments take them in turn.
    pub hidden: Vec<Look>,
    /// How it looks once it is in.
    pub visible: Look,
    /// How it looks once it has left.
    pub exit: Look,
    /// How it moves: the ease of a tween, whose length stays the one
    /// `speed_segment` gives, or a spring.
    pub transition: Option<Transition>,
    /// How long each segment waits after the one before, in seconds.
    pub stagger: Option<f64>,
}

/// Where the segments stand.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Hidden,
    Visible,
    Leaving,
}

/// How the segments move, once every prop is read.
#[derive(Clone, PartialEq)]
struct Plan {
    hidden: Vec<Look>,
    visible: Look,
    exit: Look,
    transition: Transition,
    stagger: f64,
    delay: f64,
}

impl Plan {
    /// The style of the segment at `index` of `count`: they enter from the
    /// first to the last and leave from the last to the first.
    fn style_of(&self, phase: Phase, index: usize, count: usize, reduce: bool) -> String {
        match phase {
            Phase::Hidden => self.hidden_look_of(index).style(),
            Phase::Visible => {
                let delay = self.delay + index as f64 * self.stagger;
                self.visible.moving_style(&self.transition, delay, reduce)
            }
            Phase::Leaving => {
                let following = count.saturating_sub(index + 1);
                let delay = self.delay + following as f64 * self.stagger;
                self.exit.moving_style(&self.transition, delay, reduce)
            }
        }
    }

    fn hidden_look_of(&self, index: usize) -> Look {
        let place = index.checked_rem(self.hidden.len());
        let look = place.and_then(|place| self.hidden.get(place));
        look.copied().unwrap_or(Look::NONE)
    }

    /// How long `count` segments take to enter or to leave, in seconds.
    fn total_of(&self, count: usize) -> f64 {
        let last_index = count.saturating_sub(1);
        let waiting = self.delay + last_index as f64 * self.stagger;
        let moving = self.transition.milliseconds() / MILLISECONDS_PER_SECOND;
        waiting + moving
    }
}

fn looks_of(preset: TextEffectPreset) -> [Look; 2] {
    match preset {
        TextEffectPreset::Blur => {
            let hidden = Look {
                filter: Some("blur(12px)"),
                ..FADED
            };
            let visible = Look {
                filter: Some("blur(0px)"),
                ..OPAQUE
            };
            [hidden, visible]
        }
        TextEffectPreset::FadeInBlur => {
            let hidden = Look {
                y: Some(20.0),
                filter: Some("blur(12px)"),
                ..FADED
            };
            let visible = Look {
                y: Some(0.0),
                filter: Some("blur(0px)"),
                ..OPAQUE
            };
            [hidden, visible]
        }
        TextEffectPreset::Scale => {
            let hidden = Look {
                scale: Some(0.0),
                ..FADED
            };
            let visible = Look {
                scale: Some(1.0),
                ..OPAQUE
            };
            [hidden, visible]
        }
        TextEffectPreset::Fade => [FADED, OPAQUE],
        TextEffectPreset::Slide => {
            let hidden = Look {
                y: Some(20.0),
                ..FADED
            };
            let visible = Look {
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

/// How a segment moves. The effect gives the length of a tween, as
/// ndekoui's does.
fn segment_transition_of(variant: Option<Transition>, duration: f64) -> Transition {
    match variant {
        None => Transition::tween(duration, EASE_OUT),
        Some(Transition::Tween { ease, .. }) => Transition::tween(duration, ease),
        Some(other) => other,
    }
}

/// The words of a text with the spaces between them, as
/// `text.split(/(\s+)/)`: an even place holds a word, an odd one spaces.
fn words_of(text: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut segment = String::new();
    for character in text.chars() {
        let is_in_spaces = segments.len() % 2 == 1;
        let is_space = character.is_whitespace();
        if is_space != is_in_spaces {
            segments.push(std::mem::take(&mut segment));
        }
        segment.push(character);
    }
    let ends_in_spaces = segments.len() % 2 == 1;
    segments.push(segment);
    if ends_in_spaces {
        segments.push(String::new());
    }
    segments
}

fn segments_of(text: &str, per: TextEffectPer) -> Vec<String> {
    if per == TextEffectPer::Line {
        return text.split('\n').map(str::to_string).collect();
    }
    words_of(text)
}

/// How many segments move on their own.
fn count_of(text: &str, per: TextEffectPer) -> usize {
    if per == TextEffectPer::Char {
        return text.chars().count();
    }
    segments_of(text, per).len()
}

/// The container fades in as its segments enter, and stays until they have
/// all left.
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

/// The caller's style, then the look of the presence.
fn joined_style(style: Option<String>, look: String) -> String {
    let Some(style) = style else {
        return look;
    };
    format!("{style};{look}")
}

/// A text that enters word by word, letter by letter or line by line, and
/// leaves the other way round when `trigger` turns false. Screen readers
/// hear the whole text. Under reduced motion the segments only fade.
#[component]
pub fn TextEffect(
    /// The text to show.
    #[props(into)]
    text: String,
    /// What moves on its own.
    #[props(default)]
    per: TextEffectPer,
    /// The element the text is drawn in.
    #[props(default)]
    r#as: TextEffectAs,
    /// How the segments look and move, instead of `preset`.
    variants: Option<TextEffectVariants>,
    #[props(into)] class: Option<String>,
    /// How the segments move, from the ready looks.
    #[props(default)]
    preset: TextEffectPreset,
    /// How long the first segment waits, in seconds.
    #[props(default)]
    delay: f64,
    /// How fast the segments follow each other: 2 is twice as fast.
    #[props(default = 1.0)]
    speed_reveal: f64,
    /// How fast each segment moves: 2 is twice as fast.
    #[props(default = 1.0)]
    speed_segment: f64,
    /// Shows the text, or makes it leave.
    #[props(default = true)]
    trigger: bool,
    /// Called once the segments have all entered, and once they have all
    /// left.
    on_animation_complete: Option<EventHandler<()>>,
    /// Called when the segments start to enter or to leave.
    on_animation_start: Option<EventHandler<()>>,
    /// Classes of a wrapper around each segment, such as one that clips it.
    #[props(into)]
    segment_wrapper_class: Option<String>,
    /// How the whole text fades in.
    #[props(default = DEFAULT_FADE)]
    container_transition: Transition,
    /// How each segment moves, instead of `speed_segment`.
    segment_transition: Option<Transition>,
    #[props(into)] style: Option<String>,
) -> Element {
    let variants = variants.unwrap_or_else(|| variants_of(preset));
    let duration = SEGMENT_DURATION / speed_segment;
    let default_transition = segment_transition_of(variants.transition, duration);
    let default_stagger = default_stagger_of(per) / speed_reveal;
    let plan = Plan {
        hidden: variants.hidden,
        visible: variants.visible,
        exit: variants.exit,
        transition: segment_transition.unwrap_or(default_transition),
        stagger: variants.stagger.unwrap_or(default_stagger),
        delay,
    };
    let count = count_of(&text, per);
    let total = plan.total_of(count);
    let mut latest_total = use_hook(|| CopyValue::new(total));
    latest_total.set(total);
    let mut has_played = use_hook(|| CopyValue::new(false));
    // A text hidden from the start has nothing to play.
    let tell = use_reactive((&trigger,), move |(is_shown,)| {
        let is_first = !*has_played.peek();
        let has_nothing_to_play = is_first && !is_shown;
        if has_nothing_to_play {
            return;
        }
        has_played.set(true);
        if let Some(on_animation_start) = on_animation_start {
            on_animation_start.call(());
        }
        let Some(on_animation_complete) = on_animation_complete else {
            return;
        };
        let total_ms = *latest_total.peek() * MILLISECONDS_PER_SECOND;
        let timeout = start_timeout(move || on_animation_complete.call(()), total_ms as u64);
        on_cleanup(move || timeout.clear());
    });
    use_cleanup_effect(tell);
    let shown: Vec<u8> = trigger.then_some(0).into_iter().collect();
    let list = use_entering_presence_list(&shown, |key: &u8| *key, PresenceMode::PopLayout);

    rsx! {
        for row in list.rows() {
            EffectText {
                key: "{row.key}",
                presence: row.presence,
                text: text.clone(),
                per,
                element: r#as,
                class: class.clone(),
                style: style.clone(),
                segment_class: segment_wrapper_class.clone(),
                plan: plan.clone(),
                container_transition,
                is_shown: trigger,
            }
        }
    }
}

fn phase_of(has_entered: bool, is_shown: bool) -> Phase {
    if !has_entered {
        return Phase::Hidden;
    }
    if is_shown {
        return Phase::Visible;
    }
    Phase::Leaving
}

/// The text while it is on the page: entering, at rest or leaving.
#[component]
fn EffectText(
    presence: PresenceRow,
    text: String,
    per: TextEffectPer,
    element: TextEffectAs,
    class: Option<String>,
    style: Option<String>,
    segment_class: Option<String>,
    plan: Plan,
    container_transition: Transition,
    is_shown: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let has_entered = use_entrance();
    let count = count_of(&text, per);
    let motion = container_motion_of(container_transition, plan.total_of(count));
    let presence = use_row_presence(presence, motion);
    let phase = phase_of(has_entered(), is_shown);
    let mut segments = Vec::new();
    let mut place = 0;
    for segment in segments_of(&text, per) {
        let first_index = place;
        place += segment_length_of(&segment, per);
        let style_of = |index: usize| plan.style_of(phase, index, count, reduce);
        let content = segment_view(&segment, first_index, per, style_of);
        segments.push(wrapped_view(content, per, segment_class.as_deref()));
    }
    let is_by_line = per == TextEffectPer::Line;
    let content = rsx! {
        if !is_by_line {
            span { class: "sr-only", "{text}" }
        }
        for segment in segments {
            {segment}
        }
    };
    let root_style = joined_style(style, presence.style());

    match element {
        TextEffectAs::H3 => rsx! {
            h3 {
                class,
                style: root_style,
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                {content}
            }
        },
        TextEffectAs::P => rsx! {
            p {
                class,
                style: root_style,
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                {content}
            }
        },
    }
}

/// How many places of the stagger a segment takes.
fn segment_length_of(segment: &str, per: TextEffectPer) -> usize {
    if per == TextEffectPer::Char {
        return segment.chars().count();
    }
    1
}

fn segment_view(
    segment: &str,
    first_index: usize,
    per: TextEffectPer,
    style_of: impl Fn(usize) -> String,
) -> Element {
    match per {
        TextEffectPer::Line => rsx! {
            span { class: "block", style: style_of(first_index), "{segment}" }
        },
        TextEffectPer::Word => rsx! {
            span {
                "aria-hidden": "true",
                class: SEGMENT_CLASS,
                style: style_of(first_index),
                "{segment}"
            }
        },
        TextEffectPer::Char => rsx! {
            span { class: SEGMENT_CLASS,
                for (offset, character) in segment.chars().enumerate() {
                    span {
                        key: "{offset}",
                        "aria-hidden": "true",
                        class: SEGMENT_CLASS,
                        style: style_of(first_index + offset),
                        "{character}"
                    }
                }
            }
        },
    }
}

fn wrapper_class_of(per: TextEffectPer) -> &'static str {
    if per == TextEffectPer::Line {
        return "block";
    }
    "inline-block"
}

/// The segment in its wrapper, when the caller gives one a class.
fn wrapped_view(content: Element, per: TextEffectPer, segment_class: Option<&str>) -> Element {
    let Some(segment_class) = segment_class else {
        return content;
    };
    let class = cn(&[wrapper_class_of(per), segment_class]);
    rsx! {
        span { class, {content} }
    }
}

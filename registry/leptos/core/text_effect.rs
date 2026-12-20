use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::{
    CubicBezier, Look, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_entering_presence_list, use_entrance, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
#[derive(Clone)]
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

/// What the element and its segments read from the effect.
#[derive(Clone, Copy)]
struct EffectParts {
    text: Signal<String>,
    per: TextEffectPer,
    element: TextEffectAs,
    class: MaybeProp<String>,
    style: MaybeProp<String>,
    segment_class: Option<StoredValue<String>>,
    plan: StoredValue<Plan>,
    container_transition: Transition,
    trigger: Signal<bool>,
    should_reduce_motion: Signal<bool>,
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
    #[prop(into)]
    text: Signal<String>,
    /// What moves on its own.
    #[prop(optional)]
    per: TextEffectPer,
    /// The element the text is drawn in.
    #[prop(optional)]
    r#as: TextEffectAs,
    /// How the segments look and move, instead of `preset`.
    #[prop(optional)]
    variants: Option<TextEffectVariants>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// How the segments move, from the ready looks.
    #[prop(optional)]
    preset: TextEffectPreset,
    /// How long the first segment waits, in seconds.
    #[prop(optional)]
    delay: f64,
    /// How fast the segments follow each other: 2 is twice as fast.
    #[prop(default = 1.0)]
    speed_reveal: f64,
    /// How fast each segment moves: 2 is twice as fast.
    #[prop(default = 1.0)]
    speed_segment: f64,
    /// Shows the text, or makes it leave.
    #[prop(into, default = Signal::stored(true))]
    trigger: Signal<bool>,
    /// Called once the segments have all entered, and once they have all
    /// left.
    #[prop(into, optional)]
    on_animation_complete: Option<Callback<()>>,
    /// Called when the segments start to enter or to leave.
    #[prop(into, optional)]
    on_animation_start: Option<Callback<()>>,
    /// Classes of a wrapper around each segment, such as one that clips it.
    #[prop(into, optional)]
    segment_wrapper_class: Option<String>,
    /// How the whole text fades in.
    #[prop(default = DEFAULT_FADE)]
    container_transition: Transition,
    /// How each segment moves, instead of `speed_segment`.
    #[prop(optional)]
    segment_transition: Option<Transition>,
    #[prop(into, optional)] style: MaybeProp<String>,
) -> impl IntoView {
    let variants = variants.unwrap_or_else(|| variants_of(preset));
    let duration = SEGMENT_DURATION / speed_segment;
    let default_transition = segment_transition_of(variants.transition, duration);
    let default_stagger = default_stagger_of(per) / speed_reveal;
    let plan = StoredValue::new(Plan {
        hidden: variants.hidden,
        visible: variants.visible,
        exit: variants.exit,
        transition: segment_transition.unwrap_or(default_transition),
        stagger: variants.stagger.unwrap_or(default_stagger),
        delay,
    });
    let parts = EffectParts {
        text,
        per,
        element: r#as,
        class,
        style,
        segment_class: segment_wrapper_class.map(StoredValue::new),
        plan,
        container_transition,
        trigger,
        should_reduce_motion: use_prefers_reduced_motion(),
    };
    // Effects run after mount, and never on the server. A text hidden from
    // the start has nothing to play.
    Effect::new(move |was_shown: Option<bool>| {
        let is_shown = trigger.get();
        let is_first = was_shown.is_none();
        let has_nothing_to_play = is_first && !is_shown;
        if has_nothing_to_play {
            return is_shown;
        }
        if let Some(on_animation_start) = on_animation_start {
            on_animation_start.run(());
        }
        let Some(on_animation_complete) = on_animation_complete else {
            return is_shown;
        };
        let count = text.with_untracked(|text| count_of(text, per));
        let total = plan.with_value(|plan| plan.total_of(count));
        let total_ms = total * MILLISECONDS_PER_SECOND;
        let timeout = start_timeout(move || on_animation_complete.run(()), total_ms as u64);
        on_cleanup(move || timeout.clear());
        is_shown
    });
    let shown = Signal::derive(move || {
        let is_shown = trigger.get();
        is_shown.then_some(0_u8).into_iter().collect::<Vec<_>>()
    });
    let list = use_entering_presence_list(shown, |key: &u8| *key, PresenceMode::PopLayout);

    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            <EffectText presence=row.presence parts=parts />
        </For>
    }
}

/// The text while it is on the page: entering, at rest or leaving.
#[component]
fn EffectText(presence: PresenceRow, parts: EffectParts) -> impl IntoView {
    let has_entered = use_entrance();
    let count = Memo::new(move |_| parts.text.with(|text| count_of(text, parts.per)));
    let motion = Signal::derive(move || {
        let count = count.get();
        let exit_duration = parts.plan.with_value(|plan| plan.total_of(count));
        container_motion_of(parts.container_transition, exit_duration)
    });
    let presence = use_row_presence(presence, motion);
    let phase = Memo::new(move |_| {
        let is_shown = parts.trigger.get();
        if !has_entered.get() {
            return Phase::Hidden;
        }
        if is_shown {
            return Phase::Visible;
        }
        Phase::Leaving
    });
    let segment_style = move |index: usize| {
        let phase = phase.get();
        let count = count.get();
        let reduce = parts.should_reduce_motion.get();
        parts
            .plan
            .with_value(|plan| plan.style_of(phase, index, count, reduce))
    };
    let segments = move || {
        let segments = parts.text.with(|text| segments_of(text, parts.per));
        let mut views = Vec::new();
        let mut place = 0;
        for segment in segments {
            let first_index = place;
            place += segment_length_of(&segment, parts.per);
            let content = segment_view(segment, first_index, parts.per, segment_style);
            views.push(wrapped_view(content, parts));
        }
        views
    };
    let is_by_line = parts.per == TextEffectPer::Line;
    let spoken_text = (!is_by_line).then(|| {
        let text = parts.text;
        view! { <span class="sr-only">{move || text.get()}</span> }
    });
    let content = view! {
        {spoken_text}
        {segments}
    };
    let root_class = move || parts.class.get();
    let root_style = move || joined_style(parts.style.get(), presence.style());

    match parts.element {
        TextEffectAs::H3 => view! {
            <h3 {..custom_attribute("class", root_class)} style=root_style node_ref=presence.node()>
                {content}
            </h3>
        }
        .into_any(),
        TextEffectAs::P => view! {
            <p {..custom_attribute("class", root_class)} style=root_style node_ref=presence.node()>
                {content}
            </p>
        }
        .into_any(),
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
    segment: String,
    first_index: usize,
    per: TextEffectPer,
    style_of: impl Fn(usize) -> String + Copy + Send + Sync + 'static,
) -> AnyView {
    match per {
        TextEffectPer::Line => view! {
            <span class="block" style=move || style_of(first_index)>
                {segment}
            </span>
        }
        .into_any(),
        TextEffectPer::Word => view! {
            <span aria-hidden="true" class=SEGMENT_CLASS style=move || style_of(first_index)>
                {segment}
            </span>
        }
        .into_any(),
        TextEffectPer::Char => {
            let mut letters = Vec::new();
            for (offset, character) in segment.chars().enumerate() {
                let index = first_index + offset;
                letters.push(view! {
                    <span aria-hidden="true" class=SEGMENT_CLASS style=move || style_of(index)>
                        {character.to_string()}
                    </span>
                });
            }
            view! { <span class=SEGMENT_CLASS>{letters}</span> }.into_any()
        }
    }
}

fn wrapper_class_of(per: TextEffectPer) -> &'static str {
    if per == TextEffectPer::Line {
        return "block";
    }
    "inline-block"
}

/// The segment in its wrapper, when the caller gives one a class.
fn wrapped_view(content: AnyView, parts: EffectParts) -> AnyView {
    let Some(segment_class) = parts.segment_class else {
        return content;
    };
    let default_class = wrapper_class_of(parts.per);
    let class = segment_class.with_value(|class| cn(&[default_class, class]));
    view! { <span class=class>{content}</span> }.into_any()
}

use std::sync::Arc;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, RollTiming, SlotPlan, Target,
    Transition, WordRollState, node_key, use_entering_presence_list, use_presence_list,
    use_row_presence, word_key, words_of_text,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

pub use ndekoui_leptos::motion::WordRollDirection;

const ENTER_DURATION: f64 = 0.28;

const EXIT_DURATION: f64 = 0.2;

const ENTER_STAGGER: f64 = 0.07;

const EXIT_STAGGER: f64 = 0.05;

const ENTER_EASE: CubicBezier = CubicBezier::new(0.22, 1.0, 0.36, 1.0);

/// motion's `easeIn`.
const EASE_IN: CubicBezier = CubicBezier::new(0.42, 0.0, 1.0, 1.0);

const FADE_EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const BLURRED: &str = "blur(4px)";

const SHARP: &str = "blur(0px)";

const RESTING: &str = "translateY(0%)";

const BELOW: &str = "translateY(110%)";

const ABOVE: &str = "translateY(-110%)";

const TIMING: RollTiming = RollTiming {
    exit_duration: EXIT_DURATION,
    exit_stagger: EXIT_STAGGER,
    enter_stagger: ENTER_STAGGER,
};

const ROLL_IN: Transition = Transition::tween(ENTER_DURATION, ENTER_EASE);

const ROLL_OUT: Transition = Transition::tween(EXIT_DURATION, EASE_IN);

const FADE_IN: Transition = Transition::tween(0.15, FADE_EASE);

const FADE_OUT: Transition = Transition::tween(0.1, FADE_EASE);

const SHOWN: Target = Target {
    css: &[("transform", RESTING), ("filter", SHARP)],
    ..Target::NONE
};

const UNDER_SLOT: Target = Target {
    css: &[("transform", BELOW), ("filter", BLURRED)],
    ..Target::NONE
};

const OVER_SLOT: Target = Target {
    css: &[("transform", ABOVE), ("filter", BLURRED)],
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// Under reduced motion, the words fade to their new wording without
/// moving.
const FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

const ROOT_CLASS: &str = "inline-flex items-baseline whitespace-nowrap";

const LABEL_CLASS: &str = "invisible col-start-1 row-start-1 whitespace-pre";

/// A word of a roll, as `words` takes it: a text that rolls as one, spaces
/// included, or a view with a key of its own.
#[allow(dead_code, reason = "an app uses only some of the kinds of words")]
#[derive(Clone)]
pub enum WordRollWord {
    Text(String),
    /// A view that keeps its place while its own content changes, such as
    /// a `MotionNumber` inside a phrase, and rolls only when its key
    /// changes.
    Node {
        key: String,
        /// What screen readers hear for it.
        text: String,
        view: WordView,
    },
}

#[allow(dead_code, reason = "an app uses only some of the kinds of words")]
impl WordRollWord {
    /// A view with a key of its own. The view runs once, when its slot draws
    /// it: read signals inside it for content that changes while its key
    /// stays.
    pub fn node<V>(
        key: impl Into<String>,
        text: impl Into<String>,
        view: impl Fn() -> V + Send + Sync + 'static,
    ) -> Self
    where
        V: IntoView + 'static,
    {
        let key = key.into();
        let text = text.into();
        let view = WordView::new(view);
        Self::Node { key, text, view }
    }
}

impl From<&str> for WordRollWord {
    fn from(text: &str) -> Self {
        let owned = text.to_string();
        Self::Text(owned)
    }
}

impl From<String> for WordRollWord {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// The view of a node word. Two match when they are the same view.
#[derive(Clone)]
pub struct WordView(Arc<dyn Fn() -> AnyView + Send + Sync>);

impl WordView {
    fn new<V>(view: impl Fn() -> V + Send + Sync + 'static) -> Self
    where
        V: IntoView + 'static,
    {
        let any_view = move || view().into_any();
        Self(Arc::new(any_view))
    }

    fn run(&self) -> AnyView {
        let view = &self.0;
        view()
    }
}

impl PartialEq for WordView {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// A word as the roll draws it.
#[derive(Clone, PartialEq)]
struct RollItem {
    /// `word:` and its text, or `node:` and its key: a slot rolls when the
    /// key of its word changes.
    key: String,
    /// What screen readers hear for it.
    text: String,
    /// The view of a node word. A text word shows its text.
    view: Option<WordView>,
}

/// What the slots and their rows read from the roll.
#[derive(Clone, Copy)]
struct RollParts {
    items: Memo<Vec<RollItem>>,
    state: Memo<WordRollState>,
    plans: Memo<Vec<SlotPlan>>,
    direction: Signal<WordRollDirection>,
    should_reduce_motion: Signal<bool>,
}

/// The motion a row plays, and whether its word had gone from its slot
/// when the motion was made.
#[derive(Clone, Copy, PartialEq)]
struct RowMotion {
    motion: PresenceMotion,
    is_leaving: bool,
}

fn item_of(word: WordRollWord) -> RollItem {
    match word {
        WordRollWord::Text(text) => {
            let key = word_key(&text);
            RollItem {
                key,
                text,
                view: None,
            }
        }
        WordRollWord::Node { key, text, view } => {
            let roll_key = node_key(&key);
            RollItem {
                key: roll_key,
                text,
                view: Some(view),
            }
        }
    }
}

/// The words of `words`, or else of `text`, split on spaces.
fn items_of(text: Option<String>, words: Option<Vec<WordRollWord>>) -> Vec<RollItem> {
    if let Some(words) = words {
        return words.into_iter().map(item_of).collect();
    }
    let text = text.unwrap_or_default();
    let mut items = Vec::new();
    for text_word in words_of_text(&text) {
        let owned = text_word.to_string();
        let word = WordRollWord::Text(owned);
        let item = item_of(word);
        items.push(item);
    }
    items
}

fn keys_of(items: &[RollItem]) -> Vec<String> {
    let mut keys = Vec::new();
    for item in items {
        let key = item.key.clone();
        keys.push(key);
    }
    keys
}

/// The roll's state once it has seen `keys` and `value`, from the state of
/// its last change, as the component updates its state while it renders.
fn next_state_of(
    last: Option<&WordRollState>,
    keys: Vec<String>,
    value: Option<f64>,
) -> WordRollState {
    let Some(last) = last else {
        return WordRollState::first(keys, value);
    };
    let mut next = last.clone();
    next.follow(&keys, value);
    next
}

/// The sentence screen readers hear: `accessible_text`, or every word.
fn spoken_text_of(accessible_text: Option<String>, items: &[RollItem]) -> String {
    if let Some(accessible_text) = accessible_text {
        return accessible_text;
    }
    let mut texts = Vec::new();
    for item in items {
        let text = item.text.as_str();
        texts.push(text);
    }
    texts.join(" ")
}

fn has_labels_in(labels: Option<&[String]>) -> bool {
    let Some(labels) = labels else {
        return false;
    };
    !labels.is_empty()
}

fn label_spans_of(labels: Option<Vec<String>>) -> impl IntoView {
    let labels = labels.unwrap_or_default();
    labels.into_iter().map(label_span_of).collect_view()
}

fn label_span_of(label: String) -> impl IntoView {
    view! { <span class=LABEL_CLASS>{label}</span> }
}

/// The word a slot draws: the one at its index, if the label has one.
fn slot_items_of(items: &[RollItem], index: usize) -> Vec<RollItem> {
    let item = items.get(index);
    item.into_iter().cloned().collect()
}

fn key_of_item(item: &RollItem) -> String {
    item.key.clone()
}

fn is_key_at(items: &[RollItem], index: usize, key: &str) -> bool {
    let item = items.get(index);
    item.is_some_and(|item| item.key == key)
}

/// The plan of the slot at `index`, or no delay at all.
fn plan_at(plans: &[SlotPlan], index: usize) -> SlotPlan {
    let plan = plans.get(index);
    let at_rest = SlotPlan {
        index,
        enter_delay: 0.0,
        exit_delay: 0.0,
    };
    plan.copied().unwrap_or(at_rest)
}

/// Where a new word rises from: below the slot when the words roll up.
fn entering_look_of(direction: WordRollDirection) -> Target {
    if direction == WordRollDirection::Down {
        return OVER_SLOT;
    }
    UNDER_SLOT
}

/// Where an old word goes: above the slot when the words roll up.
fn leaving_look_of(direction: WordRollDirection) -> Target {
    if direction == WordRollDirection::Down {
        return UNDER_SLOT;
    }
    OVER_SLOT
}

/// How a slot's words move: they roll and blur in `direction`, each after
/// the delay its plan gives it, or fade under reduced motion.
fn word_motion_of(
    direction: WordRollDirection,
    plan: SlotPlan,
    should_reduce_motion: bool,
) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    let initial = entering_look_of(direction);
    let exit = leaving_look_of(direction);
    PresenceMotion {
        initial,
        animate: SHOWN,
        exit,
        transition: ROLL_IN,
        delay: plan.enter_delay,
        exit_transition: ROLL_OUT,
        exit_delay: plan.exit_delay,
    }
}

/// The motion of a row once its slot shows its word, `is_current`, or not.
/// A row whose word has gone keeps the motion it started leaving with, as
/// motion keeps an exit once it has started, and takes the fresh one again
/// if its word comes back.
fn next_row_motion(last: Option<RowMotion>, is_current: bool, fresh: PresenceMotion) -> RowMotion {
    let is_leaving = !is_current;
    if let Some(last) = last {
        let keeps_exit = last.is_leaving && is_leaving;
        if keeps_exit {
            return last;
        }
    }
    RowMotion {
        motion: fresh,
        is_leaving,
    }
}

fn leading_space_of(index: usize) -> Option<&'static str> {
    if index == 0 {
        return None;
    }
    Some(" ")
}

fn content_of(word: RollItem) -> AnyView {
    match word.view {
        Some(view) => view.run(),
        None => word.text.into_any(),
    }
}

/// A short label whose changed words roll out while the others stay, and
/// whose new words rise in their place, in the direction of the change.
/// Without `labels`, the width eases to the new words; with them, the
/// widest label holds the width. With neither `direction` nor `value`, the
/// words roll up. Screen readers hear the whole label once, and under
/// reduced motion the words fade to their new wording without moving.
#[component]
pub fn WordRoll(
    /// The label to show, split into words on spaces. Use either `text` or
    /// `words`.
    #[prop(into, optional)]
    text: MaybeProp<String>,
    /// The words as a list: a text entry rolls as one word, spaces
    /// included, and `WordRollWord::node` places a view in the phrase.
    #[prop(into, optional)]
    words: MaybeProp<Vec<WordRollWord>>,
    /// Every label the component can show. The widest one sets the width,
    /// so nothing around it moves.
    #[prop(into, optional)]
    labels: MaybeProp<Vec<String>>,
    /// Forces the direction of the roll. `Up` sends the old words up and
    /// brings the new ones from below.
    #[prop(into, optional)]
    direction: MaybeProp<WordRollDirection>,
    /// A number the label follows, such as a seat count: when it grows the
    /// words roll up, when it shrinks they roll down.
    #[prop(into, optional)]
    value: MaybeProp<f64>,
    /// The sentence read by screen readers instead of the visible words,
    /// for a label that changes on its own.
    #[prop(into, optional)]
    accessible_text: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let items = Memo::new(move |_| items_of(text.get(), words.get()));
    let keys = Memo::new(move |_| items.with(|items| keys_of(items)));
    let state = Memo::new(move |last: Option<&WordRollState>| {
        let current_keys = keys.get();
        let current_value = value.get();
        next_state_of(last, current_keys, current_value)
    });
    let plans = Memo::new(move |_| {
        let current_keys = keys.get();
        state.with(|state| state.plans(&current_keys, &TIMING))
    });
    let roll_direction = Signal::derive(move || {
        let forced = direction.get();
        state.with(|state| state.direction(forced))
    });
    let parts = RollParts {
        items,
        state,
        plans,
        direction: roll_direction,
        should_reduce_motion,
    };

    let slot_count = move || plans.with(Vec::len);
    let slots = move || {
        view! {
            <For each=move || 0..slot_count() key=|index| *index let:index>
                <WordSlot index=index parts=parts />
            </For>
        }
    };
    let has_labels = Memo::new(move |_| labels.with(|labels| has_labels_in(labels.as_deref())));
    let frame = move || {
        let shows_labels = has_labels.get();
        if shows_labels {
            let label_spans = move || label_spans_of(labels.get());
            return view! {
                <span aria-hidden="true" class="inline-grid">
                    {label_spans}
                    <span class="col-start-1 row-start-1 flex items-baseline">{slots()}</span>
                </span>
            }
            .into_any();
        }
        view! {
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="flex items-baseline"
                aria_hidden="true"
            >
                {slots()}
            </AnimatedSize>
        }
        .into_any()
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let spoken_text = move || {
        let accessible = accessible_text.get();
        let spoken = items.with(|items| spoken_text_of(accessible, items));
        // React draws nothing for an empty text, Leptos a space.
        let has_text = !spoken.is_empty();
        has_text.then_some(spoken)
    };

    view! {
        <span class=root_class>
            <span class="sr-only">{spoken_text}</span>
            {frame}
        </span>
    }
}

/// One place of the label: it draws the word at its index, and rolls when
/// that word changes. A slot stays once its word has gone.
#[component]
fn WordSlot(index: usize, parts: RollParts) -> impl IntoView {
    let items = Signal::derive(move || parts.items.with(|items| slot_items_of(items, index)));
    let is_added_later = parts
        .state
        .with_untracked(|state| state.is_added_later(index));
    // A slot keeps its index, so it always takes the same list. The first
    // word of a slot added after the first render rises in.
    let list = if is_added_later {
        use_entering_presence_list(items, key_of_item, PresenceMode::Wait)
    } else {
        use_presence_list(items, key_of_item, PresenceMode::Wait)
    };

    view! {
        <span class="flex overflow-y-clip">
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <WordRow index=index word=row.item presence=row.presence parts=parts />
            </For>
        </span>
    }
}

/// A word in its slot, rolling in and out.
#[component]
fn WordRow(index: usize, word: RollItem, presence: PresenceRow, parts: RollParts) -> impl IntoView {
    let key = word.key.clone();
    let row_motion = Memo::new(move |last: Option<&RowMotion>| {
        let is_current = parts.items.with(|items| is_key_at(items, index, &key));
        let plan = parts.plans.with(|plans| plan_at(plans, index));
        let direction = parts.direction.get();
        let should_reduce_motion = parts.should_reduce_motion.get();
        let fresh = word_motion_of(direction, plan, should_reduce_motion);
        let last = last.copied();
        next_row_motion(last, is_current, fresh)
    });
    let motion = Signal::derive(move || row_motion.get().motion);
    let presence = use_row_presence(presence, motion);
    let leading_space = leading_space_of(index);
    let content = content_of(word);

    view! {
        <span
            class="block whitespace-pre"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {leading_space}
            {content}
        </span>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, RollTiming, SlotPlan, Target,
    Transition, WordRollState, node_key, use_entering_presence_list, use_presence_list,
    use_row_presence, word_key, words_of_text,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

pub use ndekoui_dioxus::motion::WordRollDirection;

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
/// included, or a node with a key of its own.
#[allow(dead_code, reason = "an app uses only some of the kinds of words")]
#[derive(Clone, PartialEq)]
pub enum WordRollWord {
    Text(String),
    /// A node that keeps its place while its own content changes, such as
    /// a `MotionNumber` inside a phrase, and rolls only when its key
    /// changes.
    Node {
        key: String,
        /// What screen readers hear for it.
        text: String,
        node: Element,
    },
}

#[allow(dead_code, reason = "an app uses only some of the kinds of words")]
impl WordRollWord {
    /// A node with a key of its own.
    pub fn node(key: impl Into<String>, text: impl Into<String>, node: Element) -> Self {
        let key = key.into();
        let text = text.into();
        Self::Node { key, text, node }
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

/// A word as the roll draws it.
#[derive(Clone, PartialEq)]
struct RollItem {
    /// `word:` and its text, or `node:` and its key: a slot rolls when the
    /// key of its word changes.
    key: String,
    /// What screen readers hear for it.
    text: String,
    /// The node of a node word. A text word shows its text.
    node: Option<Element>,
}

/// What a slot draws: its plan, its word, and whether it came after the
/// first render.
struct SlotDraw {
    plan: SlotPlan,
    item: Option<RollItem>,
    is_added_later: bool,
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
                node: None,
            }
        }
        WordRollWord::Node { key, text, node } => {
            let roll_key = node_key(&key);
            RollItem {
                key: roll_key,
                text,
                node: Some(node),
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

/// What each slot draws, once the state has seen the words.
fn slot_draws_of(state: &WordRollState, plans: Vec<SlotPlan>, items: &[RollItem]) -> Vec<SlotDraw> {
    let mut draws = Vec::new();
    for plan in plans {
        let item = items.get(plan.index);
        let item = item.cloned();
        let is_added_later = state.is_added_later(plan.index);
        let draw = SlotDraw {
            plan,
            item,
            is_added_later,
        };
        draws.push(draw);
    }
    draws
}

fn has_labels_in(labels: Option<&[String]>) -> bool {
    let Some(labels) = labels else {
        return false;
    };
    !labels.is_empty()
}

/// The word a slot draws: the one at its index, if the label has one.
fn slot_items_of(item: Option<&RollItem>) -> Vec<RollItem> {
    item.into_iter().cloned().collect()
}

fn key_of_item(item: &RollItem) -> String {
    item.key.clone()
}

fn is_current_key(current_key: Option<&str>, key: &str) -> bool {
    current_key == Some(key)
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

fn content_of(word: RollItem) -> Element {
    match word.node {
        Some(node) => node,
        None => rsx! { "{word.text}" },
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
    #[props(into)]
    text: Option<String>,
    /// The words as a list: a text entry rolls as one word, spaces
    /// included, and `WordRollWord::node` places a node in the phrase.
    words: Option<Vec<WordRollWord>>,
    /// Every label the component can show. The widest one sets the width,
    /// so nothing around it moves.
    labels: Option<Vec<String>>,
    /// Forces the direction of the roll. `Up` sends the old words up and
    /// brings the new ones from below.
    direction: Option<WordRollDirection>,
    /// A number the label follows, such as a seat count: when it grows the
    /// words roll up, when it shrinks they roll down.
    value: Option<f64>,
    /// The sentence read by screen readers instead of the visible words,
    /// for a label that changes on its own.
    #[props(into)]
    accessible_text: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let items = items_of(text, words);
    let keys = keys_of(&items);
    let mut state = use_hook(|| CopyValue::new(WordRollState::first(keys.clone(), value)));
    // The state follows the words while the roll renders, as the component
    // updates its state during render.
    state.write().follow(&keys, value);
    let roll = state.cloned();
    let roll_direction = roll.direction(direction);
    let reduces_motion = should_reduce_motion();
    let plans = roll.plans(&keys, &TIMING);
    let draws = slot_draws_of(&roll, plans, &items);
    let spoken_text = spoken_text_of(accessible_text, &items);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        span { class: root_class,
            span { class: "sr-only", "{spoken_text}" }
            RollFrame { labels,
                for draw in draws {
                    WordSlot {
                        key: "{draw.plan.index}",
                        plan: draw.plan,
                        item: draw.item,
                        direction: roll_direction,
                        should_reduce_motion: reduces_motion,
                        is_added_later: draw.is_added_later,
                    }
                }
            }
        }
    }
}

/// Holds the slots: the widest of `labels` sets the width, or the width
/// eases to the words.
#[component]
fn RollFrame(labels: Option<Vec<String>>, children: Element) -> Element {
    let has_labels = has_labels_in(labels.as_deref());
    if !has_labels {
        return rsx! {
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "flex items-baseline",
                aria_hidden: "true",
                {children}
            }
        };
    }
    let labels = labels.unwrap_or_default();

    rsx! {
        span { aria_hidden: "true", class: "inline-grid",
            for (index, label) in labels.into_iter().enumerate() {
                span { key: "{index}-{label}", class: LABEL_CLASS, "{label}" }
            }
            span { class: "col-start-1 row-start-1 flex items-baseline", {children} }
        }
    }
}

/// One place of the label: it draws the word at its index, and rolls when
/// that word changes. A slot stays once its word has gone.
#[component]
fn WordSlot(
    plan: SlotPlan,
    item: Option<RollItem>,
    direction: WordRollDirection,
    should_reduce_motion: bool,
    is_added_later: bool,
) -> Element {
    let items = slot_items_of(item.as_ref());
    // A slot keeps its index, so it always takes the same list. The first
    // word of a slot added after the first render rises in.
    let list = if is_added_later {
        use_entering_presence_list(&items, key_of_item, PresenceMode::Wait)
    } else {
        use_presence_list(&items, key_of_item, PresenceMode::Wait)
    };
    let current_key = item.map(|item| item.key);
    let motion = word_motion_of(direction, plan, should_reduce_motion);
    let rows = list.rows();

    rsx! {
        span { class: "flex overflow-y-clip",
            for row in rows {
                WordRow {
                    key: "{row.key}",
                    index: plan.index,
                    is_current: is_current_key(current_key.as_deref(), &row.key),
                    word: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// A word in its slot, rolling in and out.
#[component]
fn WordRow(
    index: usize,
    is_current: bool,
    word: RollItem,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let mut kept = use_hook(|| CopyValue::new(None));
    let last = *kept.peek();
    let row_motion = next_row_motion(last, is_current, motion);
    kept.set(Some(row_motion));
    let presence = use_row_presence(presence, row_motion.motion);
    let leading_space = leading_space_of(index);
    let content = content_of(word);

    rsx! {
        span {
            class: "block whitespace-pre",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {leading_space}
            {content}
        }
    }
}

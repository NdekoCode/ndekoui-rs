use std::cell::RefCell;
use std::rc::Rc;

use ndekoui_gpui::motion::{
    Carry, CubicBezier, PresenceMode, PresenceMotion, PresenceRow, RollTiming, SlotPlan, Target,
    Transition, WordRollState, node_key, use_entering_presence_list, use_presence_list,
    use_row_presence, word_key, words_of_text,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

pub use ndekoui_gpui::motion::WordRollDirection;

const ENTER_DURATION: f64 = 0.28;

const EXIT_DURATION: f64 = 0.2;

const ENTER_STAGGER: f64 = 0.07;

const EXIT_STAGGER: f64 = 0.05;

const ENTER_EASE: CubicBezier = CubicBezier::new(0.22, 1.0, 0.36, 1.0);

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

const FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

/// An element is drawn once. A word that leaves after its last draw is written with its text.
type SharedNode = Rc<RefCell<Option<AnyElement>>>;

#[allow(dead_code, reason = "an app uses only some of the kinds of words")]
#[derive(Clone)]
pub enum WordRollWord {
    Text(String),
    Node {
        key: String,
        text: String,
        node: SharedNode,
    },
}

#[allow(dead_code, reason = "an app uses only some of the kinds of words")]
impl WordRollWord {
    pub fn node(key: impl Into<String>, text: impl Into<String>, node: impl IntoElement) -> Self {
        let node = node.into_any_element();
        Self::Node {
            key: key.into(),
            text: text.into(),
            node: Rc::new(RefCell::new(Some(node))),
        }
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

#[derive(Clone)]
struct RollItem {
    key: String,
    text: String,
    node: Option<SharedNode>,
}

#[derive(Clone, Copy)]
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

fn items_of(text: Option<SharedString>, words: Option<Vec<WordRollWord>>) -> Vec<RollItem> {
    if let Some(words) = words {
        return words.into_iter().map(item_of).collect();
    }
    let text = text.unwrap_or_default();
    let mut items = Vec::new();
    for text_word in words_of_text(&text) {
        let word = WordRollWord::from(text_word);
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

fn spoken_text_of(accessible_text: Option<SharedString>, items: &[RollItem]) -> SharedString {
    if let Some(accessible_text) = accessible_text {
        return accessible_text;
    }
    let mut texts = Vec::new();
    for item in items {
        let text = item.text.as_str();
        texts.push(text);
    }
    let joined = texts.join(" ");
    SharedString::from(joined)
}

fn key_of_item(item: &RollItem) -> String {
    item.key.clone()
}

fn entering_look_of(direction: WordRollDirection) -> Target {
    if direction == WordRollDirection::Down {
        return OVER_SLOT;
    }
    UNDER_SLOT
}

fn leaving_look_of(direction: WordRollDirection) -> Target {
    if direction == WordRollDirection::Down {
        return UNDER_SLOT;
    }
    OVER_SLOT
}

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

fn content_of(word: RollItem, index: usize) -> AnyElement {
    let node = word.node.and_then(|node| node.borrow_mut().take());
    let is_first = index == 0;
    let Some(node) = node else {
        let mut text = word.text;
        if !is_first {
            text.insert(0, ' ');
        }
        return SharedString::from(text).into_any_element();
    };
    if is_first {
        return node;
    }
    div()
        .flex()
        .items_baseline()
        .child(" ")
        // A box with a look tells the row where its line of text stands.
        .child(div().look(Look::new()).child(node))
        .into_any_element()
}

pub struct WordRoll {
    key: Key,
    text: Option<SharedString>,
    words: Option<Vec<WordRollWord>>,
    labels: Option<Vec<String>>,
    direction: Option<WordRollDirection>,
    value: Option<f64>,
    accessible_text: Option<SharedString>,
    look: Look,
}

component!(WordRoll);
ndekoui_gpui::default_new!(WordRoll);

impl WordRoll {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: None,
            words: None,
            labels: None,
            direction: None,
            value: None,
            accessible_text: None,
            look: Look::new(),
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn words(mut self, words: Vec<WordRollWord>) -> Self {
        self.words = Some(words);
        self
    }

    pub fn labels(mut self, labels: Vec<String>) -> Self {
        self.labels = Some(labels);
        self
    }

    pub fn direction(mut self, direction: WordRollDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn accessible_text(mut self, accessible_text: impl Into<SharedString>) -> Self {
        self.accessible_text = Some(accessible_text.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for WordRoll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let value = self.value;
        let items = items_of(self.text, self.words);
        let keys = keys_of(&items);
        let first_keys = keys.clone();
        let state = use_hook(window, cx, || {
            CopyValue::new(WordRollState::first(first_keys, value))
        });
        state.write().follow(&keys, value);
        let roll = state.get();
        let direction = roll.direction(self.direction);
        let mut slots = Vec::new();
        for plan in roll.plans(&keys, &TIMING) {
            let slot = WordSlot {
                key: Key::here().named(plan.index),
                plan,
                item: items.get(plan.index).cloned(),
                direction,
                should_reduce_motion,
                is_added_later: roll.is_added_later(plan.index),
            };
            slots.push(slot);
        }
        let spoken_text = spoken_text_of(self.accessible_text, &items);
        let labels = self.labels.unwrap_or_default();
        let look = Look::new()
            .flex()
            .w_fit()
            .items_baseline()
            .whitespace_nowrap();
        div()
            .look(cn([look, self.look]))
            .child(div().look(Look::new().sr_only()).child(spoken_text))
            .child(roll_frame(labels, slots))
    }
}

fn label_view(label: String) -> impl IntoElement {
    div().h_0().invisible().child(label)
}

/// Without labels the width follows the words. With labels it is the width of the longest one.
fn roll_frame(labels: Vec<String>, slots: Vec<WordSlot>) -> AnyElement {
    let has_labels = !labels.is_empty();
    if !has_labels {
        return AnimatedSize::new()
            .r#as(AnimatedSizeAs::Span)
            .axis(SizeAxis::Width)
            .content_look(Look::new().flex().items_baseline())
            .children(slots)
            .into_any_element();
    }
    let words = div().flex().items_baseline().children(slots);
    let labels = labels.into_iter().map(label_view);
    div()
        .flex()
        .flex_col()
        .child(words)
        .children(labels)
        .into_any_element()
}

struct WordSlot {
    key: Key,
    plan: SlotPlan,
    item: Option<RollItem>,
    direction: WordRollDirection,
    should_reduce_motion: bool,
    is_added_later: bool,
}

component!(WordSlot);

impl RenderOnce for WordSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items: Vec<RollItem> = self.item.iter().cloned().collect();
        let list = if self.is_added_later {
            use_entering_presence_list(window, cx, &items, key_of_item, PresenceMode::Wait)
        } else {
            use_presence_list(window, cx, &items, key_of_item, PresenceMode::Wait)
        };
        let current_key = self.item.as_ref().map(|item| item.key.clone());
        let motion = word_motion_of(self.direction, self.plan, self.should_reduce_motion);
        let mut rows = Vec::new();
        for row in list.rows() {
            let is_current = current_key.as_ref() == Some(&row.key);
            let row_key = SharedString::from(row.key);
            let mut word = row.item;
            // What the list keeps from an earlier draw cannot be drawn again.
            word.node = None;
            if is_current {
                word = self.item.clone().unwrap_or(word);
            }
            let word_row = WordRow {
                key: Key::here().named(row_key),
                index: self.plan.index,
                is_current,
                word,
                presence: row.presence,
                motion,
            };
            rows.push(word_row);
        }
        div().flex().overflow_y_hidden().children(rows)
    }
}

struct WordRow {
    key: Key,
    index: usize,
    is_current: bool,
    word: RollItem,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(WordRow);

impl RenderOnce for WordRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kept = use_hook(window, cx, || CopyValue::new(None::<RowMotion>));
        let last = *kept.peek();
        let row_motion = next_row_motion(last, self.is_current, self.motion);
        kept.set(Some(row_motion));
        let presence = use_row_presence(window, cx, self.presence, row_motion.motion);
        let content = content_of(self.word, self.index);
        div().look(presence.look()).child(content).carried(presence)
    }
}

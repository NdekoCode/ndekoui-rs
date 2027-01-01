use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DeckState {
    front: usize,
    out: Option<usize>,
    is_returning: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeckAction {
    Leave,
    Summon,
    Jump(isize),
    Land,
}

const RESTING: DeckState = DeckState {
    front: 0,
    out: None,
    is_returning: false,
};

pub fn wrap_index(index: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let count = count as isize;
    let wrapped = index.rem_euclid(count);
    wrapped as usize
}

pub fn depth_of(index: usize, front: usize, count: usize) -> usize {
    let index = index as isize;
    let front = front as isize;
    let behind = index - front;
    wrap_index(behind, count)
}

fn landed(deck: DeckState) -> DeckState {
    let Some(out) = deck.out else {
        return deck;
    };
    if deck.is_returning {
        return DeckState {
            front: out,
            out: None,
            is_returning: false,
        };
    }
    DeckState {
        front: deck.front,
        out: None,
        is_returning: false,
    }
}

fn reduce_deck(deck: DeckState, action: DeckAction, count: usize) -> DeckState {
    let settled = landed(deck);
    let front = settled.front as isize;
    match action {
        DeckAction::Land => settled,
        DeckAction::Jump(direction) => {
            let stepped = front + direction;
            let front = wrap_index(stepped, count);
            DeckState {
                front,
                out: None,
                is_returning: false,
            }
        }
        DeckAction::Leave => {
            let stepped = front + 1;
            let next_front = wrap_index(stepped, count);
            DeckState {
                front: next_front,
                out: Some(settled.front),
                is_returning: false,
            }
        }
        DeckAction::Summon => {
            let before = front - 1;
            let out = wrap_index(before, count);
            DeckState {
                front: settled.front,
                out: Some(out),
                is_returning: true,
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct Deck {
    state: Signal<DeckState>,
    count: usize,
    leave_ms: u64,
    should_reduce_motion: ReadSignal<bool>,
    timeouts: Timeouts,
}

impl Deck {
    pub fn front(&self) -> usize {
        let front = self.state.read().front;
        let front = front as isize;
        wrap_index(front, self.count)
    }

    pub fn out(&self) -> Option<usize> {
        self.state.read().out
    }

    pub fn is_returning(&self) -> bool {
        self.state.read().is_returning
    }

    fn dispatch(&self, action: DeckAction) {
        let state = self.state;
        let current = *state.peek();
        let reduced = reduce_deck(current, action, self.count);
        state.set(reduced);
    }

    fn can_turn(&self) -> bool {
        self.count > 1
    }

    pub fn next(&self) {
        if !self.can_turn() {
            return;
        }
        self.timeouts.clear_all();
        let should_reduce_motion = *self.should_reduce_motion.peek();
        if should_reduce_motion {
            self.dispatch(DeckAction::Jump(1));
            return;
        }
        self.dispatch(DeckAction::Leave);
        let deck = *self;
        self.timeouts
            .schedule(move || deck.dispatch(DeckAction::Land), self.leave_ms);
    }

    pub fn previous(&self) {
        if !self.can_turn() {
            return;
        }
        self.timeouts.clear_all();
        let should_reduce_motion = *self.should_reduce_motion.peek();
        if should_reduce_motion {
            self.dispatch(DeckAction::Jump(-1));
            return;
        }
        self.dispatch(DeckAction::Summon);
    }
}

async fn land_after_paint(deck: Deck, shown: DeckState) {
    let mut frames = Frames::start();
    let _ = frames.next().await;
    let _ = frames.next().await;
    let current = *deck.state.peek();
    let is_same = current == shown;
    if is_same {
        deck.dispatch(DeckAction::Land);
    }
}

#[track_caller]
pub fn use_deck(window: &mut Window, cx: &mut App, count: usize, leave_ms: u64) -> Deck {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let state = use_signal(window, cx, || RESTING);
    let timeouts = use_timeouts(window, cx);
    let deck = Deck {
        state,
        count,
        leave_ms,
        should_reduce_motion,
        timeouts,
    };
    use_effect(window, cx, {
        let deck = deck.clone();
        move || {
            let shown = state();
            if !shown.is_returning {
                return;
            }
            spawn(land_after_paint(deck, shown));
        }
    });
    deck
}

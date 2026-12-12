//! A deck that turns one card at a time. Going forward, the front card is
//! held out while the others step up, then it joins the back. Going back,
//! the last card is placed out first and comes to the front from there.
//! Each piece draws the out pose its own way: dropped, swung aside.

use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DeckState {
    front: usize,
    /// The card held out of the deck for a moment: the one that left the
    /// front, or the one about to come back to it.
    out: Option<usize>,
    /// The out card waits in its pose, then comes back to the front from
    /// there.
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

/// An index that runs past either end of a list comes back in at the
/// other end.
pub fn wrap_index(index: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let count = count as isize;
    let wrapped = index.rem_euclid(count);
    wrapped as usize
}

/// How many cards sit in front of this one: 0 for the front card.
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

/// The deck `use_deck` gives: where each card stands, and the two turns.
#[derive(Clone, Copy)]
pub struct Deck {
    state: RwSignal<DeckState>,
    count: usize,
    leave_ms: u64,
    should_reduce_motion: Signal<bool>,
    timeouts: Timeouts,
}

impl Deck {
    /// The card at the front.
    pub fn front(&self) -> usize {
        let front = self.state.with(|state| state.front);
        let front = front as isize;
        wrap_index(front, self.count)
    }

    /// The card held out of the deck, if one is.
    pub fn out(&self) -> Option<usize> {
        self.state.with(|state| state.out)
    }

    /// Whether the out card is about to come back to the front.
    pub fn is_returning(&self) -> bool {
        self.state.with(|state| state.is_returning)
    }

    fn dispatch(&self, action: DeckAction) {
        let current = self.state.get_untracked();
        let reduced = reduce_deck(current, action, self.count);
        self.state.set(reduced);
    }

    fn can_turn(&self) -> bool {
        self.count > 1
    }

    /// The front card leaves to the back.
    pub fn next(&self) {
        if !self.can_turn() {
            return;
        }
        self.timeouts.clear_all();
        let should_reduce_motion = self.should_reduce_motion.get_untracked();
        if should_reduce_motion {
            self.dispatch(DeckAction::Jump(1));
            return;
        }
        self.dispatch(DeckAction::Leave);
        let deck = *self;
        self.timeouts
            .schedule(move || deck.dispatch(DeckAction::Land), self.leave_ms);
    }

    /// The last card comes back to the front.
    pub fn previous(&self) {
        if !self.can_turn() {
            return;
        }
        self.timeouts.clear_all();
        let should_reduce_motion = self.should_reduce_motion.get_untracked();
        if should_reduce_motion {
            self.dispatch(DeckAction::Jump(-1));
            return;
        }
        self.dispatch(DeckAction::Summon);
    }
}

/// Reading a layout value applies the pose the page holds now.
fn apply_pose() {
    let body = document().body();
    let Some(body) = body else {
        return;
    };
    let _ = body.get_bounding_client_rect();
}

/// A deck of `count` cards whose front card takes `leave_ms` to leave.
pub fn use_deck(count: usize, leave_ms: u64) -> Deck {
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = RwSignal::new(RESTING);
    let timeouts = use_timeouts();
    let deck = Deck {
        state,
        count,
        leave_ms,
        should_reduce_motion,
        timeouts,
    };
    // A transition starts from the last pose the browser applied. Applying
    // the out pose now makes the card travel from there and not from the
    // back of the deck. Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let shown = state.get();
        if !shown.is_returning {
            return;
        }
        apply_pose();
        request_animation_frame(move || {
            let current = state.get_untracked();
            let is_same = current == shown;
            if is_same {
                deck.dispatch(DeckAction::Land);
            }
        });
    });
    deck
}

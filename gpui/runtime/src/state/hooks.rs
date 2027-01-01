use std::cell::{Cell, RefCell};
use std::panic::Location;
use std::rc::Rc;

use gpui::{App, Window};

use super::owner::{self, Owner};
use super::reactive::Reader;
use super::signal::as_typed_mut;
use super::slot::Slot;
use super::{Memo, Signal};
use crate::callback::Callback;

/// Makes a value on the first draw and hands it back on the next ones.
#[track_caller]
pub fn use_hook<T: Clone + 'static>(
    window: &mut Window,
    cx: &mut App,
    init: impl FnOnce() -> T,
) -> T {
    let place = Location::caller();
    let owner = Owner::of_hook(window, cx);
    owner.hook(place, init)
}

#[track_caller]
pub fn use_signal<T: 'static>(
    window: &mut Window,
    cx: &mut App,
    init: impl FnOnce() -> T,
) -> Signal<T> {
    use_hook(window, cx, || {
        let value = init();
        Signal::new(value)
    })
}

/// Runs after the draw, and again after a draw that follows a change of a signal it read. The
/// closure that runs is the one of the last draw.
#[track_caller]
pub fn use_effect(window: &mut Window, cx: &mut App, work: impl FnMut() + 'static) {
    let place = Location::caller();
    let owner = Owner::of_hook(window, cx);
    let effect = owner::effect_of(&owner, place);
    effect.set_work(Box::new(work));
}

/// An effect that also runs again when `deps` differs from the last draw.
#[track_caller]
pub fn use_reactive_effect<D: PartialEq + Clone + 'static>(
    window: &mut Window,
    cx: &mut App,
    deps: D,
    mut work: impl FnMut(D) + 'static,
) {
    let place = Location::caller();
    let owner = Owner::of_hook(window, cx);
    let kept = owner.hook(place, || Signal::new_quiet(&owner, deps.clone()));
    let is_same = *kept.peek() == deps;
    if !is_same {
        kept.set(deps);
    }
    let effect = owner::effect_of(&owner, place);
    effect.set_work(Box::new(move || {
        let deps = kept.get();
        work(deps);
    }));
}

/// Runs once, when the component stops being drawn. Its signals can still be read then.
#[track_caller]
pub fn use_drop(window: &mut Window, cx: &mut App, work: impl FnOnce() + 'static) {
    use_hook(window, cx, || {
        if let Some(owner) = Owner::current() {
            owner.on_drop(work);
        }
    });
}

type Compute<T> = Rc<RefCell<Rc<dyn Fn() -> T>>>;

#[derive(Clone)]
struct KeptMemo<T: 'static> {
    memo: Memo<T>,
    compute: Compute<T>,
}

/// A value computed from signals, computed again when it is read after one of them changed.
#[track_caller]
pub fn use_memo<T: PartialEq + Clone + 'static>(
    window: &mut Window,
    cx: &mut App,
    compute: impl Fn() -> T + 'static,
) -> Memo<T> {
    let place = Location::caller();
    let owner = Owner::of_hook(window, cx);
    let compute: Rc<dyn Fn() -> T> = Rc::new(compute);
    let kept = owner.hook(place, || new_memo(&owner, compute.clone()));
    kept.compute.replace(compute);
    kept.memo
}

fn new_memo<T: PartialEq + 'static>(owner: &Rc<Owner>, first: Rc<dyn Fn() -> T>) -> KeptMemo<T> {
    let marked: Rc<Cell<Option<&'static Slot>>> = Rc::new(Cell::new(None));
    let marked_slot = marked.clone();
    let reader = Reader::new(move || {
        if let Some(slot) = marked_slot.get() {
            slot.mark_readers();
        }
    });
    let value = reader.run(|| first());
    let memo = Signal::new_quiet(owner, value);
    marked.set(Some(memo.slot()));
    let compute = Rc::new(RefCell::new(first));
    let latest = compute.clone();
    let refresh = move || refresh_memo(memo.slot(), &reader, &latest);
    memo.slot().set_refresh(Rc::new(refresh));
    KeptMemo { memo, compute }
}

fn refresh_memo<T: PartialEq + 'static>(slot: &Slot, reader: &Rc<Reader>, compute: &Compute<T>) {
    let was_marked = reader.take_mark();
    let is_up_to_date = !was_marked || !reader.has_news();
    if is_up_to_date {
        return;
    }
    let compute = compute.borrow().clone();
    let next = reader.run(|| compute());
    let mut held = slot.value().borrow_mut();
    let Some(current) = as_typed_mut::<T>(&mut held) else {
        return;
    };
    let is_same = *current == next;
    if is_same {
        return;
    }
    *current = next;
    slot.advance();
}

type Latest<A, R> = Rc<RefCell<Rc<dyn Fn(A) -> R>>>;

/// One callback for the life of the component, which runs the closure of the last draw.
#[track_caller]
pub fn use_callback<A: 'static, R: 'static>(
    window: &mut Window,
    cx: &mut App,
    run: impl Fn(A) -> R + 'static,
) -> Callback<A, R> {
    let run: Rc<dyn Fn(A) -> R> = Rc::new(run);
    let first = run.clone();
    let (callback, latest) = use_hook(window, cx, || {
        let latest: Latest<A, R> = Rc::new(RefCell::new(first));
        let called = latest.clone();
        let callback = Callback::new(move |value| {
            let run = called.borrow().clone();
            run(value)
        });
        (callback, latest)
    });
    latest.replace(run);
    callback
}

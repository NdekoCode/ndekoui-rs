use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::task::{Context, Poll};

use super::CopyValue;
use super::owner::{self, Owner};
use super::runtime;
use super::slot::Slot;

thread_local! {
    static LOOSE_COUNT: Cell<usize> = const { Cell::new(0) };
    static RETIRED: RefCell<Vec<&'static Slot>> = const { RefCell::new(Vec::new()) };
    static IS_LOOSE_RUNNING: Cell<bool> = const { Cell::new(false) };
    static TOUCHED: RefCell<Option<Weak<Owner>>> = const { RefCell::new(None) };
}

/// Work in progress on the main thread. It stops with the component that started it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Task {
    running: CopyValue<Option<gpui::Task<()>>>,
}

impl Task {
    pub fn cancel(self) {
        let running = self.take();
        drop(running);
    }

    fn take(self) -> Option<gpui::Task<()>> {
        let Ok(mut running) = self.running.try_write() else {
            return None;
        };
        running.take()
    }

    fn let_go(self) {
        if let Some(running) = self.take() {
            running.detach();
        }
    }
}

/// A task started by a plain event handler: no component is known to own it. It joins the
/// component of the first value it touches. Until then, no freed value is given back, so that the
/// task never reads one.
struct Loose;

impl Loose {
    fn new() -> Self {
        let count = LOOSE_COUNT.get() + 1;
        LOOSE_COUNT.set(count);
        Self
    }
}

impl Drop for Loose {
    fn drop(&mut self) {
        let count = LOOSE_COUNT.get() - 1;
        LOOSE_COUNT.set(count);
    }
}

/// Gives the values back once the draw is over: the components it drops go in no order, and the
/// last work of one may still read the values of another.
pub(crate) fn free_retired() {
    let has_loose_tasks = LOOSE_COUNT.get() > 0;
    if has_loose_tasks {
        return;
    }
    let retired = RETIRED.take();
    for slot in retired {
        slot.free();
    }
}

/// The values of a component that is gone, freed at the end of the draw.
pub(crate) fn retire(slots: Vec<&'static Slot>) {
    RETIRED.with_borrow_mut(|retired| retired.extend(slots));
}

pub(crate) fn touch(slot: &Slot) {
    if !IS_LOOSE_RUNNING.get() {
        return;
    }
    let Some(owner) = slot.owner() else {
        return;
    };
    TOUCHED.with_borrow_mut(|touched| {
        touched.get_or_insert(owner);
    });
}

struct Running {
    future: Pin<Box<dyn Future<Output = ()>>>,
    owner: Option<Weak<Owner>>,
    loose: Option<Loose>,
    task: Task,
}

impl Running {
    fn step(&mut self, cx: &mut Context<'_>) -> Poll<()> {
        let owner = self.owner.as_ref().and_then(Weak::upgrade);
        let is_loose = self.loose.is_some();
        let was_loose = IS_LOOSE_RUNNING.replace(is_loose);
        let result = owner::enter(owner, || self.future.as_mut().poll(cx));
        IS_LOOSE_RUNNING.set(was_loose);
        result
    }

    /// Whether the task goes on.
    fn join(&mut self, owner: Weak<Owner>) -> bool {
        let Some(alive) = owner.upgrade() else {
            return false;
        };
        alive.keep_task(self.task);
        self.owner = Some(owner);
        self.loose = None;
        true
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let owner = self.owner.as_ref().and_then(Weak::upgrade);
        if let Some(owner) = owner {
            owner.forget_task(self.task);
        }
        self.task.running.slot().free();
    }
}

impl Future for Running {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let result = self.step(cx);
        if result.is_ready() {
            self.task.let_go();
            return result;
        }
        let touched = TOUCHED.take();
        let Some(owner) = touched else {
            return Poll::Pending;
        };
        let goes_on = self.join(owner);
        if goes_on {
            return Poll::Pending;
        }
        self.task.let_go();
        Poll::Ready(())
    }
}

pub fn spawn(future: impl Future<Output = ()> + 'static) -> Task {
    let owner = Owner::current();
    let task = Task {
        running: CopyValue::new_detached(None),
    };
    let loose = match &owner {
        Some(_) => None,
        None => Some(Loose::new()),
    };
    let running = Running {
        future: Box::pin(future),
        owner: owner.as_ref().map(Rc::downgrade),
        loose,
        task,
    };
    let started = runtime::executor().spawn(running);
    task.running.set(Some(started));
    if let Some(owner) = owner {
        owner.keep_task(task);
    }
    task
}

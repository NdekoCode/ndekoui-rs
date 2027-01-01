use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use gpui::EntityId;

use super::owner::Owner;
use super::reactive::Reader;
use super::runtime;

thread_local! {
    static FREE: RefCell<Vec<&'static Slot>> = const { RefCell::new(Vec::new()) };
}

/// What a write asks to draw again.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Redraw {
    Nothing,
    View(EntityId),
    Everything,
}

/// The place of one value. Slots are never given back to the system: a freed one serves the next
/// value, under a new generation that makes the old handles stale.
pub(crate) struct Slot {
    generation: Cell<u64>,
    version: Cell<u64>,
    value: RefCell<Option<Box<dyn Any>>>,
    redraw: Cell<Redraw>,
    is_tracked: Cell<bool>,
    owner: RefCell<Option<Weak<Owner>>>,
    readers: RefCell<Vec<Weak<Reader>>>,
    refresh: RefCell<Option<Rc<dyn Fn()>>>,
}

impl Slot {
    fn vacant() -> Self {
        Self {
            generation: Cell::new(0),
            version: Cell::new(0),
            value: RefCell::new(None),
            redraw: Cell::new(Redraw::Nothing),
            is_tracked: Cell::new(false),
            owner: RefCell::new(None),
            readers: RefCell::new(Vec::new()),
            refresh: RefCell::new(None),
        }
    }

    pub fn take(redraw: Redraw, is_tracked: bool) -> &'static Self {
        let freed = FREE.with_borrow_mut(Vec::pop);
        let slot = freed.unwrap_or_else(|| Box::leak(Box::new(Self::vacant())));
        slot.redraw.set(redraw);
        slot.is_tracked.set(is_tracked);
        slot
    }

    pub fn free(&'static self) {
        let next_generation = self.generation.get() + 1;
        self.generation.set(next_generation);
        self.owner.take();
        self.readers.take();
        self.refresh.take();
        let Ok(mut held) = self.value.try_borrow_mut() else {
            return;
        };
        let value = held.take();
        drop(held);
        drop(value);
        FREE.with_borrow_mut(|free| free.push(self));
    }

    pub fn value(&self) -> &RefCell<Option<Box<dyn Any>>> {
        &self.value
    }

    pub fn generation(&self) -> u64 {
        self.generation.get()
    }

    pub fn version(&self) -> u64 {
        self.version.get()
    }

    pub fn owner(&self) -> Option<Weak<Owner>> {
        self.owner.borrow().clone()
    }

    pub fn set_owner(&self, owner: Weak<Owner>) {
        self.owner.replace(Some(owner));
    }

    pub fn is_tracked(&self) -> bool {
        self.is_tracked.get()
    }

    /// The work that brings a memo up to date, done before each read.
    pub fn set_refresh(&self, refresh: Rc<dyn Fn()>) {
        self.refresh.replace(Some(refresh));
    }

    pub fn refresh(&self) {
        let refresh = self.refresh.borrow().clone();
        if let Some(refresh) = refresh {
            refresh();
        }
    }

    pub fn add_reader(&self, reader: Weak<Reader>) {
        self.readers.borrow_mut().push(reader);
    }

    pub fn remove_reader(&self, reader: &Weak<Reader>) {
        let mut readers = self.readers.borrow_mut();
        readers.retain(|known| !known.ptr_eq(reader));
    }

    pub fn mark_readers(&self) {
        let readers = self.readers.borrow().clone();
        for reader in readers {
            if let Some(reader) = reader.upgrade() {
                reader.mark();
            }
        }
    }

    pub fn advance(&self) {
        let next_version = self.version.get() + 1;
        self.version.set(next_version);
    }

    pub fn changed(&self) {
        self.advance();
        self.mark_readers();
        runtime::ask_redraw(self.redraw.get());
    }
}

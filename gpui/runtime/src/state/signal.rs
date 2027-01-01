use std::any::Any;
use std::cell::{Ref, RefMut};
use std::fmt::{Debug, Display, Formatter};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::owner::Owner;
use super::slot::{Redraw, Slot};
use super::{reactive, task};

const FREED: &str = "the component that made this value is no longer drawn";
const BEING_WRITTEN: &str = "this value is being written: end the write before you read it";
const BEING_READ: &str = "this value is being read or written: end that before you write it";

/// The value was freed, or another piece of code holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unreadable;

pub struct Redraws;

pub struct Kept;

/// A `Copy` handle on a value of the main thread. Used through [`Signal`] and [`CopyValue`].
pub struct Handle<T: 'static, K: 'static> {
    slot: &'static Slot,
    generation: u64,
    kind: PhantomData<fn() -> (T, K)>,
}

/// A value whose writes redraw the view and run again the effects and memos that read it.
pub type Signal<T> = Handle<T, Redraws>;

/// A value kept between two draws, whose writes nobody follows.
pub type CopyValue<T> = Handle<T, Kept>;

pub type Memo<T> = Signal<T>;

pub type ReadSignal<T> = Signal<T>;

impl<T, K> Clone for Handle<T, K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, K> Copy for Handle<T, K> {}

impl<T, K> PartialEq for Handle<T, K> {
    fn eq(&self, other: &Self) -> bool {
        let is_same_slot = std::ptr::eq(self.slot, other.slot);
        let is_same_generation = self.generation == other.generation;
        is_same_slot && is_same_generation
    }
}

impl<T, K> Eq for Handle<T, K> {}

impl<T, K> Debug for Handle<T, K> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Handle").finish_non_exhaustive()
    }
}

impl<T: Display, K> Display for Handle<T, K> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        let value = self.read();
        Display::fmt(&*value, formatter)
    }
}

impl<T: 'static> Signal<T> {
    /// Belongs to the component being drawn, or to the one whose effect, task or callback runs.
    pub fn new(value: T) -> Self {
        let owner = Owner::current();
        let Some(owner) = owner else {
            return Self::new_detached(value);
        };
        let redraw = Redraw::View(owner.view());
        let slot = Slot::take(redraw, true);
        owner.keep_slot(slot);
        Self::placed(slot, value)
    }

    /// Belongs to nobody: lives as long as the application, and a write redraws every window.
    pub fn new_detached(value: T) -> Self {
        let slot = Slot::take(Redraw::Everything, true);
        Self::placed(slot, value)
    }

    /// Followed by effects and memos, without a redraw of its own.
    pub(super) fn new_quiet(owner: &Rc<Owner>, value: T) -> Self {
        let slot = Slot::take(Redraw::Nothing, true);
        owner.keep_slot(slot);
        Self::placed(slot, value)
    }
}

impl<T: 'static> CopyValue<T> {
    /// Belongs to the component being drawn, or to the one whose effect, task or callback runs.
    pub fn new(value: T) -> Self {
        let slot = Slot::take(Redraw::Nothing, false);
        if let Some(owner) = Owner::current() {
            owner.keep_slot(slot);
        }
        Self::placed(slot, value)
    }

    /// Belongs to nobody: lives as long as the application.
    pub fn new_detached(value: T) -> Self {
        let slot = Slot::take(Redraw::Nothing, false);
        Self::placed(slot, value)
    }
}

impl<T: 'static, K: 'static> Handle<T, K> {
    fn placed(slot: &'static Slot, value: T) -> Self {
        slot.value().replace(Some(Box::new(value)));
        Self {
            slot,
            generation: slot.generation(),
            kind: PhantomData,
        }
    }

    pub(super) fn slot(&self) -> &'static Slot {
        self.slot
    }

    fn is_alive(&self) -> bool {
        self.slot.generation() == self.generation
    }

    fn borrow(&self) -> Result<Ref<'static, T>, Unreadable> {
        task::touch(self.slot);
        let held = self.slot.value().try_borrow();
        let held = held.map_err(|_| Unreadable)?;
        let typed = Ref::filter_map(held, as_typed::<T>);
        typed.map_err(|_| Unreadable)
    }

    fn borrow_mut(&self) -> Result<RefMut<'static, T>, Unreadable> {
        task::touch(self.slot);
        let held = self.slot.value().try_borrow_mut();
        let held = held.map_err(|_| Unreadable)?;
        let typed = RefMut::filter_map(held, as_typed_mut::<T>);
        typed.map_err(|_| Unreadable)
    }

    pub fn try_peek(&self) -> Result<Ref<'static, T>, Unreadable> {
        if !self.is_alive() {
            return Err(Unreadable);
        }
        self.slot.refresh();
        self.borrow()
    }

    pub fn try_read(&self) -> Result<Ref<'static, T>, Unreadable> {
        let value = self.try_peek()?;
        reactive::track(self.slot);
        Ok(value)
    }

    pub fn try_write(&self) -> Result<WriteRef<T>, Unreadable> {
        if !self.is_alive() {
            return Err(Unreadable);
        }
        let value = self.borrow_mut()?;
        Ok(WriteRef {
            value,
            slot: self.slot,
        })
    }

    /// Reads the value. The effect or memo that runs follows it from now on.
    #[track_caller]
    pub fn read(&self) -> Ref<'static, T> {
        let value = self.try_read();
        value.unwrap_or_else(|_| self.refuse(BEING_WRITTEN))
    }

    /// Reads the value, and nobody follows it.
    #[track_caller]
    pub fn peek(&self) -> Ref<'static, T> {
        let value = self.try_peek();
        value.unwrap_or_else(|_| self.refuse(BEING_WRITTEN))
    }

    #[track_caller]
    pub fn write(&self) -> WriteRef<T> {
        let value = self.try_write();
        value.unwrap_or_else(|_| self.refuse(BEING_READ))
    }

    #[track_caller]
    fn refuse(&self, held: &str) -> ! {
        let is_alive = self.is_alive();
        assert!(is_alive, "{FREED}");
        panic!("{held}");
    }

    /// Does nothing once the component that made the value is gone.
    #[track_caller]
    pub fn set(&self, value: T) {
        if !self.is_alive() {
            return;
        }
        let mut current = self.write();
        let previous = std::mem::replace(&mut *current, value);
        drop(current);
        drop(previous);
    }

    #[track_caller]
    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> R {
        let value = self.read();
        read(&value)
    }

    #[track_caller]
    pub fn with_mut<R>(&self, change: impl FnOnce(&mut T) -> R) -> R {
        let mut value = self.write();
        change(&mut value)
    }

    #[track_caller]
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        let value = self.read();
        T::clone(&value)
    }

    #[track_caller]
    pub fn cloned(&self) -> T
    where
        T: Clone,
    {
        self.get()
    }
}

impl<K: 'static> Handle<bool, K> {
    #[track_caller]
    pub fn toggle(&self) {
        let is_on = *self.peek();
        self.set(!is_on);
    }
}

fn as_typed<T: 'static>(held: &Option<Box<dyn Any>>) -> Option<&T> {
    let value = held.as_deref()?;
    value.downcast_ref()
}

pub(super) fn as_typed_mut<T: 'static>(held: &mut Option<Box<dyn Any>>) -> Option<&mut T> {
    let value = held.as_deref_mut()?;
    value.downcast_mut()
}

/// The value under change. Dropping it tells the readers and asks for the redraw.
pub struct WriteRef<T: 'static> {
    value: RefMut<'static, T>,
    slot: &'static Slot,
}

impl<T> Deref for WriteRef<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for WriteRef<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T> Drop for WriteRef<T> {
    fn drop(&mut self) {
        self.slot.changed();
    }
}

/// Lets `signal()` stand for `signal.get()`.
impl<T: Clone, K> Deref for Handle<T, K> {
    type Target = dyn Fn() -> T;

    fn deref(&self) -> &Self::Target {
        let stand_in = MaybeUninit::<Self>::uninit();
        let closure = move || {
            // SAFETY: the closure is only ever called through the pointer made below, where its
            // one capture is the live handle behind `self`.
            let handle = unsafe { stand_in.assume_init_ref() };
            handle.get()
        };
        let closure_size = size_of_val(&closure);
        assert_eq!(closure_size, size_of::<Self>());
        let callable = as_type_of(&closure, std::ptr::from_ref(self));
        // SAFETY: the closure captures one `MaybeUninit<Self>` and has the size of `Self`, so a
        // `Self` has its layout, and the borrow keeps the lifetime of `self`.
        unsafe { &*callable }
    }
}

fn as_type_of<C, T>(_like: &C, pointer: *const T) -> *const C {
    pointer.cast()
}

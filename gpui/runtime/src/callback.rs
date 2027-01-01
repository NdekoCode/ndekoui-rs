use std::fmt::{Debug, Formatter};
use std::rc::{Rc, Weak};

use crate::state::owner::Owner;

/// A function handed to a component. It runs as part of the component that made it: a task it
/// starts stops with that component.
pub struct Callback<A = (), R = ()> {
    run: Rc<dyn Fn(A) -> R>,
    owner: Option<Weak<Owner>>,
}

pub type EventHandler<A = ()> = Callback<A>;

impl<A: 'static, R: 'static> Callback<A, R> {
    pub fn new(run: impl Fn(A) -> R + 'static) -> Self {
        let owner = Owner::current();
        Self {
            run: Rc::new(run),
            owner: owner.as_ref().map(Rc::downgrade),
        }
    }

    pub fn call(&self, value: A) -> R {
        let owner = self.owner.as_ref().and_then(Weak::upgrade);
        let Some(owner) = owner else {
            return (self.run)(value);
        };
        owner.enter(|| (self.run)(value))
    }
}

impl<A, R> Clone for Callback<A, R> {
    fn clone(&self) -> Self {
        Self {
            run: self.run.clone(),
            owner: self.owner.clone(),
        }
    }
}

impl<A, R> PartialEq for Callback<A, R> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.run, &other.run)
    }
}

impl<A, R> Debug for Callback<A, R> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Callback").finish_non_exhaustive()
    }
}

impl<A: 'static, R: 'static, F: Fn(A) -> R + 'static> From<F> for Callback<A, R> {
    fn from(run: F) -> Self {
        Self::new(run)
    }
}

use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::Location;
use std::rc::Rc;

use gpui::{AnyWindowHandle, App, ElementId, EntityId, SharedString, Window};

use super::slot::Slot;
use super::task::{self, Task};
use super::{reactive::Effect, runtime};

const OWNER: &str = "ndekoui-owner";

thread_local! {
    static CURRENT: RefCell<Option<Rc<Owner>>> = const { RefCell::new(None) };
}

/// The call place of a hook, its type, and how many times that place was reached before.
type HookKey = (Location<'static>, TypeId, usize);

type Drops = Vec<Box<dyn FnOnce()>>;

/// Everything one drawn component holds. GPUI keeps it as element state, so it is dropped on the
/// first frame that no longer draws the component.
pub(crate) struct Owner {
    view: EntityId,
    window: AnyWindowHandle,
    draw: Cell<u64>,
    calls: RefCell<HashMap<(Location<'static>, TypeId), usize>>,
    hooks: RefCell<HashMap<HookKey, Rc<dyn Any>>>,
    slots: RefCell<Vec<&'static Slot>>,
    tasks: RefCell<Vec<Task>>,
    drops: RefCell<Drops>,
    key_listeners: RefCell<Vec<Rc<dyn Fn()>>>,
}

impl Owner {
    fn new(window: &Window, cx: &App) -> Rc<Self> {
        runtime::keep_app(cx);
        Rc::new(Self {
            view: window.current_view(),
            window: window.window_handle(),
            draw: Cell::new(0),
            calls: RefCell::new(HashMap::new()),
            hooks: RefCell::new(HashMap::new()),
            slots: RefCell::new(Vec::new()),
            tasks: RefCell::new(Vec::new()),
            drops: RefCell::new(Vec::new()),
            key_listeners: RefCell::new(Vec::new()),
        })
    }

    /// The owner kept at this place of the element tree.
    pub fn at_this_place(window: &mut Window, cx: &App) -> Rc<Self> {
        window.with_global_id(ElementId::from(OWNER), |id, window| {
            window.with_element_state(id, |kept: Option<Rc<Self>>, window| {
                let owner = kept.unwrap_or_else(|| Self::new(window, cx));
                (owner.clone(), owner)
            })
        })
    }

    /// The component being rendered, or the place itself when a plain view calls a hook.
    pub fn of_hook(window: &mut Window, cx: &mut App) -> Rc<Self> {
        runtime::begin_draw(window, cx);
        let view = window.current_view();
        let current = Self::current().filter(|owner| owner.view == view);
        let owner = current.unwrap_or_else(|| Self::at_this_place(window, cx));
        let draw = runtime::draw_number();
        let is_first_call = owner.draw.replace(draw) != draw;
        if is_first_call {
            owner.restart_calls();
        }
        owner
    }

    pub fn current() -> Option<Rc<Self>> {
        CURRENT.with_borrow(Clone::clone)
    }

    pub fn enter<R>(self: &Rc<Self>, work: impl FnOnce() -> R) -> R {
        enter(Some(self.clone()), work)
    }

    pub fn view(&self) -> EntityId {
        self.view
    }

    pub fn window(&self) -> AnyWindowHandle {
        self.window
    }

    pub fn start_render(&self) {
        let draw = runtime::draw_number();
        self.draw.set(draw);
        self.restart_calls();
    }

    fn restart_calls(&self) {
        self.calls.borrow_mut().clear();
    }

    /// What the hook made on the first draw, made now if this is the first draw.
    pub fn hook<T: Clone + 'static>(
        self: &Rc<Self>,
        place: &'static Location<'static>,
        init: impl FnOnce() -> T,
    ) -> T {
        let key = self.next_key::<T>(place);
        let kept = self.hooks.borrow().get(&key).cloned();
        let typed = kept.and_then(|kept| kept.downcast::<T>().ok());
        if let Some(value) = typed {
            return T::clone(&value);
        }
        let value = self.enter(init);
        let kept = Rc::new(value.clone());
        self.hooks.borrow_mut().insert(key, kept);
        value
    }

    fn next_key<T: 'static>(&self, place: &'static Location<'static>) -> HookKey {
        let kind = TypeId::of::<T>();
        let mut calls = self.calls.borrow_mut();
        let count = calls.entry((*place, kind)).or_insert(0);
        let index = *count;
        *count += 1;
        (*place, kind, index)
    }

    pub fn keep_slot(self: &Rc<Self>, slot: &'static Slot) {
        slot.set_owner(Rc::downgrade(self));
        self.slots.borrow_mut().push(slot);
    }

    pub fn keep_task(&self, task: Task) {
        self.tasks.borrow_mut().push(task);
    }

    pub fn forget_task(&self, task: Task) {
        self.tasks.borrow_mut().retain(|kept| *kept != task);
    }

    pub fn on_drop(&self, work: impl FnOnce() + 'static) {
        self.drops.borrow_mut().push(Box::new(work));
    }

    /// Called for each key pressed or released while the focus is inside the component.
    pub fn on_key(&self, listener: Rc<dyn Fn()>) {
        self.key_listeners.borrow_mut().push(listener);
    }

    pub fn key_listeners(&self) -> Vec<Rc<dyn Fn()>> {
        self.key_listeners.borrow().clone()
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        let drops = self.drops.take();
        for work in drops {
            enter(None, work);
        }
        let tasks = self.tasks.take();
        for task in tasks {
            task.cancel();
        }
        let hooks = self.hooks.take();
        drop(hooks);
        let slots = self.slots.take();
        task::retire(slots);
    }
}

pub(crate) fn enter<R>(owner: Option<Rc<Owner>>, work: impl FnOnce() -> R) -> R {
    let outer = CURRENT.replace(owner);
    let result = work();
    CURRENT.set(outer);
    result
}

/// Runs the hooks of one row of a loop: they stay with the row when another one comes before it.
pub(crate) fn in_row<R>(
    row: SharedString,
    window: &mut Window,
    cx: &mut App,
    work: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    window.with_id(row, |window| {
        let owner = Owner::at_this_place(window, cx);
        owner.start_render();
        owner.enter(|| work(window, cx))
    })
}

pub(crate) fn effect_of(owner: &Rc<Owner>, place: &'static Location<'static>) -> Rc<Effect> {
    owner.hook(place, || Effect::new(owner))
}

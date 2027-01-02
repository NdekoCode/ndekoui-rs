use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use gpui::AnyWindowHandle;

use super::owner::Owner;
use super::runtime;
use super::slot::Slot;

thread_local! {
    static READER: RefCell<Option<Rc<Reader>>> = const { RefCell::new(None) };
}

struct Source {
    slot: &'static Slot,
    generation: u64,
    version: u64,
}

impl Source {
    fn has_changed(&self) -> bool {
        let is_freed = self.slot.generation() != self.generation;
        if is_freed {
            return true;
        }
        self.slot.refresh();
        self.slot.version() != self.version
    }
}

/// An effect or a memo, and the signals it read on its last run.
pub(crate) struct Reader {
    this: Weak<Reader>,
    sources: RefCell<Vec<Source>>,
    is_marked: Cell<bool>,
    on_mark: Box<dyn Fn()>,
}

impl Reader {
    pub fn new(on_mark: impl Fn() + 'static) -> Rc<Self> {
        Rc::new_cyclic(|this| Self {
            this: this.clone(),
            sources: RefCell::new(Vec::new()),
            is_marked: Cell::new(false),
            on_mark: Box::new(on_mark),
        })
    }

    /// Tells the reader that one of its signals may have changed.
    pub fn mark(&self) {
        let was_marked = self.is_marked.replace(true);
        if was_marked {
            return;
        }
        (self.on_mark)();
    }

    pub fn take_mark(&self) -> bool {
        self.is_marked.replace(false)
    }

    pub fn has_news(&self) -> bool {
        let sources = self.sources.borrow();
        sources.iter().any(Source::has_changed)
    }

    pub fn run<R>(self: &Rc<Self>, work: impl FnOnce() -> R) -> R {
        self.forget_sources();
        let reader = Some(self.clone());
        let outer = READER.replace(reader);
        let result = work();
        READER.set(outer);
        result
    }

    fn forget_sources(&self) {
        let sources = self.sources.take();
        for source in sources {
            source.slot.remove_reader(&self.this);
        }
    }

    fn follow(&self, slot: &'static Slot) {
        let mut sources = self.sources.borrow_mut();
        let is_known = sources.iter().any(|source| std::ptr::eq(source.slot, slot));
        if is_known {
            return;
        }
        sources.push(Source {
            slot,
            generation: slot.generation(),
            version: slot.version(),
        });
        slot.add_reader(self.this.clone());
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.forget_sources();
    }
}

pub(crate) fn track(slot: &'static Slot) {
    if !slot.is_tracked() {
        return;
    }
    let reader = READER.with_borrow(Clone::clone);
    if let Some(reader) = reader {
        reader.follow(slot);
    }
}

type Work = Box<dyn FnMut()>;

pub(crate) struct Effect {
    owner: Weak<Owner>,
    reader: Rc<Reader>,
    work: RefCell<Work>,
    has_run: Cell<bool>,
}

impl Effect {
    pub fn new(owner: &Rc<Owner>) -> Rc<Self> {
        let owner = Rc::downgrade(owner);
        let effect = Rc::new_cyclic(|this: &Weak<Self>| {
            let this = this.clone();
            let reader = Reader::new(move || runtime::queue_effect(this.clone()));
            Self {
                owner,
                reader,
                work: RefCell::new(Box::new(|| {})),
                has_run: Cell::new(false),
            }
        });
        effect.reader.mark();
        effect
    }

    /// Keeps the closure of the last draw, which holds the last props.
    pub fn set_work(&self, work: Work) {
        *self.work.borrow_mut() = work;
    }

    pub fn window(&self) -> Option<AnyWindowHandle> {
        let owner = self.owner.upgrade()?;
        Some(owner.window())
    }

    pub fn run(&self) {
        self.reader.take_mark();
        let has_run = self.has_run.replace(true);
        let is_up_to_date = has_run && !self.reader.has_news();
        if is_up_to_date {
            return;
        }
        let Some(owner) = self.owner.upgrade() else {
            return;
        };
        owner.enter(|| {
            self.reader.run(|| {
                let mut work = self.work.borrow_mut();
                work();
            });
        });
    }
}

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};

thread_local! {
    static CURRENT: RefCell<Contexts> = const { RefCell::new(Contexts(None)) };
}

struct Provided {
    above: Contexts,
    kind: TypeId,
    value: Box<dyn Any>,
}

/// The values provided around one place of the tree. A closure that GPUI calls elsewhere, such as
/// the content of a popup, keeps the ones of the place that wrote it: take `Contexts::here()`
/// first, then build the content in `enter`.
#[derive(Clone, Default)]
pub struct Contexts(Option<Rc<Provided>>);

impl Contexts {
    pub fn here() -> Self {
        CURRENT.with_borrow(Clone::clone)
    }

    pub fn enter<R>(&self, work: impl FnOnce() -> R) -> R {
        let outer = CURRENT.replace(self.clone());
        let result = work();
        CURRENT.set(outer);
        result
    }

    /// The place where the element is drawn when it lies under the place where it was written, and
    /// the place where it was written otherwise.
    pub(crate) fn at_draw(&self) -> Self {
        let here = Self::here();
        if self.is_above(&here) {
            return here;
        }
        self.clone()
    }

    fn is_above(&self, other: &Self) -> bool {
        let Some(own) = &self.0 else {
            return true;
        };
        let mut next = other.0.as_ref();
        while let Some(provided) = next {
            if Rc::ptr_eq(own, provided) {
                return true;
            }
            next = provided.above.0.as_ref();
        }
        false
    }

    fn with<T: 'static>(self, value: T) -> Self {
        let provided = Provided {
            above: self,
            kind: TypeId::of::<T>(),
            value: Box::new(value),
        };
        Self(Some(Rc::new(provided)))
    }

    fn find<T: Clone + 'static>(&self) -> Option<T> {
        let kind = TypeId::of::<T>();
        let mut next = self.0.as_ref();
        while let Some(provided) = next {
            if provided.kind == kind {
                return provided.value.downcast_ref::<T>().cloned();
            }
            next = provided.above.0.as_ref();
        }
        None
    }
}

type Extend = Box<dyn FnOnce(Contexts) -> Contexts>;

pub struct Provide {
    written_at: Contexts,
    extend: Option<Extend>,
    inside: Contexts,
    child: AnyElement,
}

/// Gives a value to every component drawn inside `child`.
pub fn provide<T: Clone + 'static>(value: T, child: impl IntoElement) -> Provide {
    let extend: Extend = Box::new(move |around| around.with(value));
    Provide {
        written_at: Contexts::here(),
        extend: Some(extend),
        inside: Contexts::default(),
        child: child.into_any_element(),
    }
}

pub fn try_use_context<T: Clone + 'static>(_window: &mut Window, _cx: &mut App) -> Option<T> {
    Contexts::here().find()
}

#[track_caller]
pub fn use_context<T: Clone + 'static>(window: &mut Window, cx: &mut App) -> T {
    let found = try_use_context(window, cx);
    let Some(value) = found else {
        let name = std::any::type_name::<T>();
        panic!("no parent provides {name}");
    };
    value
}

impl Element for Provide {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let around = self.written_at.at_draw();
        self.inside = match self.extend.take() {
            Some(extend) => extend(around),
            None => around,
        };
        let layout_id = self.inside.enter(|| self.child.request_layout(window, cx));
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inside.enter(|| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inside.enter(|| self.child.paint(window, cx));
    }
}

use std::panic::Location;
use std::rc::{Rc, Weak};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    KeyDownEvent, KeyUpEvent, LayoutId, Pixels, RenderOnce, SharedString, Window,
};

use crate::state::Contexts;
use crate::state::owner::{self, Owner};
use crate::state::runtime;

/// What tells one use of a component from its neighbours: the line that made it, or a name.
#[derive(Clone, Debug)]
pub struct Key {
    place: &'static Location<'static>,
    name: Option<ElementId>,
}

impl Key {
    /// Called in the `new` of a component, itself marked `#[track_caller]`.
    #[track_caller]
    pub fn here() -> Self {
        Self {
            place: Location::caller(),
            name: None,
        }
    }

    pub fn named(self, name: impl Into<ElementId>) -> Self {
        Self {
            name: Some(name.into()),
            ..self
        }
    }

    /// Runs hooks under this key, for a component whose parent draws it.
    pub fn enter<R>(&self, window: &mut Window, work: impl FnOnce(&mut Window) -> R) -> R {
        let id = self.id_in(window);
        window.with_id(id, work)
    }

    pub(crate) fn id_in(&self, window: &mut Window) -> ElementId {
        match &self.name {
            Some(name) => name.clone(),
            None => runtime::place_of(ElementId::from(self.place), window),
        }
    }
}

/// The element of a component: its hooks, its ids and its tasks are its own.
pub struct Component<C> {
    body: Option<C>,
    key: Key,
    written_at: Contexts,
    contexts: Contexts,
    id: Option<ElementId>,
    owner: Weak<Owner>,
}

impl<C: RenderOnce> Component<C> {
    pub fn new(key: Key, body: C) -> Self {
        Self {
            body: Some(body),
            key,
            written_at: Contexts::here(),
            contexts: Contexts::default(),
            id: None,
            owner: Weak::new(),
        }
    }

    fn render(&mut self, window: &mut Window, cx: &mut App) -> (LayoutId, AnyElement) {
        let owner = Owner::at_this_place(window, cx);
        owner.start_render();
        self.owner = Rc::downgrade(&owner);
        let body = self.body.take();
        let body = body.expect("a component is laid out once");
        let mut child = owner.enter(|| {
            let rendered = body.render(window, cx);
            rendered.into_any_element()
        });
        let layout_id = owner::enter(None, || child.request_layout(window, cx));
        (layout_id, child)
    }

    /// Runs a later phase of the drawing where the component stands: same ids, owner and contexts.
    fn inside<R>(&self, window: &mut Window, work: impl FnOnce(&mut Window) -> R) -> R {
        let id = self.id.clone();
        let id = id.expect("a component is laid out first");
        let owner = self.owner.upgrade();
        in_scope::<C, R>(id, window, |window| {
            self.contexts.enter(|| owner::enter(owner, || work(window)))
        })
    }

    /// The keys pressed inside the component, before its own elements receive them.
    fn listen_to_keys(&self, window: &mut Window) {
        let Some(owner) = self.owner.upgrade() else {
            return;
        };
        for listener in owner.key_listeners() {
            let on_down = listener.clone();
            window.on_key_event(move |_: &KeyDownEvent, phase, _, _| {
                if phase.capture() {
                    on_down();
                }
            });
            window.on_key_event(move |_: &KeyUpEvent, phase, _, _| {
                if phase.capture() {
                    listener();
                }
            });
        }
    }
}

fn in_scope<C, R>(id: ElementId, window: &mut Window, work: impl FnOnce(&mut Window) -> R) -> R {
    let name = std::any::type_name::<C>();
    let name = SharedString::new_static(name);
    window.with_id(name, |window| window.with_id(id, work))
}

impl<C: RenderOnce> Element for Component<C> {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        Some(self.key.place)
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        runtime::begin_draw(window, cx);
        let id = self.key.id_in(window);
        self.id = Some(id.clone());
        self.contexts = self.written_at.at_draw();
        let contexts = self.contexts.clone();
        in_scope::<C, _>(id, window, |window| {
            contexts.enter(|| self.render(window, cx))
        })
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inside(window, |window| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.listen_to_keys(window);
        self.inside(window, |window| child.paint(window, cx));
    }
}

/// Turns a struct that implements `RenderOnce` into an element with a scope of its own.
///
/// The struct has a field `key: Key`, filled with `Key::here()` by a `new` marked
/// `#[track_caller]`. The macro adds the `.key(..)` builder, which rows of a list need. A generic
/// component writes its parameters first: `component!([T: Clone + 'static] Table<T>)`.
#[macro_export]
macro_rules! component {
    ([$($generics:tt)*] $name:ty) => {
        impl<$($generics)*> $name {
            #[allow(dead_code)]
            pub fn key(mut self, key: impl Into<$crate::gpui::ElementId>) -> Self {
                self.key = self.key.named(key);
                self
            }
        }

        impl<$($generics)*> $crate::gpui::IntoElement for $name {
            type Element = $crate::component::Component<Self>;

            fn into_element(self) -> Self::Element {
                let key = self.key.clone();
                $crate::component::Component::new(key, self)
            }
        }
    };
    ($name:ty) => {
        $crate::component!([] $name);
    };
}

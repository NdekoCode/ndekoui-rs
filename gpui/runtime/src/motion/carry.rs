use std::panic::Location;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior,
    InspectorElementId, IntoElement, LayoutId, Pixels, Point, Window,
};

use crate::probe::probe;

/// Moves the element it is given, or watches its box.
pub trait Mover: 'static {
    /// Told where the layout put the element. Answers how far from there to draw it.
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Point<Pixels>;

    /// Whether `listen` is called on each draw.
    fn listens(&self) -> bool {
        false
    }

    fn listen(&self, _hitbox: Hitbox, _window: &mut Window, _cx: &mut App) {}
}

/// `element.carried(mover)`, last in the chain: takes no place in the layout.
pub trait Carry: IntoElement {
    fn carried(self, mover: impl Mover) -> Carried {
        Carried {
            child: self.into_any_element(),
            mover: Rc::new(mover),
        }
    }
}

impl<E: IntoElement> Carry for E {}

pub struct Carried {
    child: AnyElement,
    mover: Rc<dyn Mover>,
}

impl Element for Carried {
    type RequestLayoutState = ();
    type PrepaintState = Option<Hitbox>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout_id = self.child.request_layout(window, cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Hitbox> {
        let shift = self.mover.placed(bounds, window, cx);
        let drawn = Bounds::new(bounds.origin + shift, bounds.size);
        let mut hitbox = None;
        if self.mover.listens() {
            hitbox = Some(window.insert_hitbox(drawn, HitboxBehavior::Normal));
        }
        window.with_element_offset(shift, |window| {
            self.child.prepaint(window, cx);
        });
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Option<Hitbox>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(hitbox) = hitbox.take() {
            self.mover.listen(hitbox, window, cx);
        }
        self.child.paint(window, cx);
    }
}

/// A child that tells the mover the box of its parent, without moving it.
pub fn watch(mover: impl Mover) -> impl IntoElement {
    probe(move |bounds, window, cx| {
        mover.placed(bounds, window, cx);
    })
}

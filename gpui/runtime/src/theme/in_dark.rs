use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};

use super::{CURRENT, Theme, theme};

/// Draws a part of the page with the dark colours of the theme, whatever the theme around it.
pub fn in_dark(child: impl IntoElement) -> InDark {
    InDark {
        child: child.into_any_element(),
    }
}

pub struct InDark {
    child: AnyElement,
}

fn with_dark_theme<R>(work: impl FnOnce() -> R) -> R {
    let around = theme();
    let dark = Theme::preset(around.name, true);
    CURRENT.set(dark);
    let result = work();
    CURRENT.set(around);
    result
}

impl Element for InDark {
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
        let layout_id = with_dark_theme(|| self.child.request_layout(window, cx));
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
        with_dark_theme(|| self.child.prepaint(window, cx));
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
        with_dark_theme(|| self.child.paint(window, cx));
    }
}

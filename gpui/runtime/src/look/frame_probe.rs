//! A probe in a box that scrolls.
//!
//! GPUI counts every child in the length to scroll, and adds the padding to it: a probe laid over
//! the whole box made a list that fits scroll by its padding. Here it takes no room, and is drawn
//! over the box once that one has its size.

use gpui::{
    AnyElement, App, Bounds, Canvas, Edges, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Position, Style, StyleRefinement, Styled,
    Window, point, size,
};

use super::env;

pub(crate) struct FrameProbe {
    probe: AnyElement,
    padding: Edges<Pixels>,
}

fn covers_the_box(style: &StyleRefinement) -> bool {
    let is_absolute = style.position == Some(Position::Absolute);
    let has_size = style.size.width.is_some() || style.size.height.is_some();
    is_absolute && !has_size
}

/// Gives the child back as it came when it is no probe.
pub(crate) fn framed_probe(mut child: AnyElement, padding: Edges<Pixels>) -> AnyElement {
    let Some(canvas) = child.downcast_mut::<Canvas<()>>() else {
        return child;
    };
    if !covers_the_box(canvas.style()) {
        return child;
    }
    let probe = FrameProbe {
        probe: child,
        padding,
    };
    probe.into_any_element()
}

impl Element for FrameProbe {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        style.inset.top = self.padding.top.into();
        style.inset.left = self.padding.left.into();
        let layout_id = window.request_layout(style, [], cx);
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
    ) {
        let padding = self.padding;
        let content = env::parent_box().size;
        let frame = size(
            content.width + padding.left + padding.right,
            content.height + padding.top + padding.bottom,
        );
        let origin = bounds.origin - point(padding.left, padding.top);
        if let Some(canvas) = self.probe.downcast_mut::<Canvas<()>>() {
            let mut style = StyleRefinement::default();
            style.size.width = Some(frame.width.into());
            style.size.height = Some(frame.height.into());
            *canvas.style() = style;
        }
        self.probe
            .prepaint_as_root(origin, frame.into(), window, cx);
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
        self.probe.paint(window, cx);
    }
}

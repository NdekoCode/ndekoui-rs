//! The text one types in. GPUI lays it out at one size: here it follows the scale of a canvas.

use gpui::{
    AnyElement, AnyView, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Styled, Window, div, size,
};

use super::env;

const SAME_SIZE: f32 = 0.001;

pub struct TypedText {
    view: AnyView,
    child: AnyElement,
}

impl TypedText {
    pub fn new(view: impl Into<AnyView>) -> Self {
        let view = view.into();
        let child = view.clone().into_any_element();
        Self { view, child }
    }

    /// The same text laid out again at the size of the scale.
    fn scaled(
        &self,
        placed: Bounds<Pixels>,
        factor: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size()) * factor;
        let line_height = window.line_height() * factor;
        let mut element = div()
            .size_full()
            .text_size(font_size)
            .line_height(line_height)
            .child(self.view.clone())
            .into_any_element();
        let room = size(
            AvailableSpace::Definite(placed.size.width),
            AvailableSpace::Definite(placed.size.height),
        );
        element.layout_as_root(room, window, cx);
        element.prepaint_at(placed.origin, window, cx);
        element
    }
}

impl Element for TypedText {
    type RequestLayoutState = ();
    type PrepaintState = Option<AnyElement>;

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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let map = env::map();
        let scale = map.scale();
        let factor = scale.width.min(scale.height);
        let is_scaled = (factor - 1.0).abs() > SAME_SIZE;
        if is_scaled {
            return Some(self.scaled(map.upright(bounds), factor, window, cx));
        }
        let shift = map.apply(bounds.center()) - bounds.center();
        window.with_element_offset(shift, |window| self.child.prepaint(window, cx));
        None
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        scaled: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let shown = scaled.as_mut().unwrap_or(&mut self.child);
        shown.paint(window, cx);
    }
}

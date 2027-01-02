//! An image drawn in its box. The layout engine never lets a picture be lower than the shape of
//! its file asks: the image is laid out inside a box, and painted with the bounds of that box.

use std::panic::Location;

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, Img, InspectorElementId, LayoutId, Overflow,
    Pixels, Style, Window, point, relative, size,
};

pub(crate) struct Fitted {
    image: Img,
}

impl Fitted {
    pub(crate) fn new(image: Img) -> Self {
        Self { image }
    }

    pub(crate) fn image(&mut self) -> &mut Img {
        &mut self.image
    }
}

impl Element for Fitted {
    type RequestLayoutState = <Img as Element>::RequestLayoutState;
    type PrepaintState = <Img as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.image.id()
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        self.image.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let (image_id, state) = self.image.request_layout(id, inspector_id, window, cx);
        let full = relative(1.0).into();
        let style = Style {
            size: size(full, full),
            overflow: point(Overflow::Hidden, Overflow::Hidden),
            ..Style::default()
        };
        let layout_id = window.request_layout(style, [image_id], cx);
        (layout_id, state)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.image
            .prepaint(id, inspector_id, bounds, state, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.image
            .paint(id, inspector_id, bounds, state, hitbox, window, cx);
    }
}

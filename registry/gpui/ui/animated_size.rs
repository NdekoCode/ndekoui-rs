use ndekoui_gpui::control::Attributes;
use ndekoui_gpui::motion::{
    Carry, Transition, prefers_reduced_motion, use_measured_size, use_size_look,
};
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::motion::SizeAxis;

const SIZE_SPRING: Transition = Transition::spring(0.3, 0.0);

const INSTANT: Transition = Transition::Instant;

#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedSizeAs {
    #[default]
    Div,
    Span,
}

fn transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    SIZE_SPRING
}

fn outer_look_of(r#as: AnimatedSizeAs, is_width_animated: bool) -> Look {
    let mut look = Look::new().m(px(-4.0)).overflow_hidden();
    if is_width_animated {
        look = look.flex().items_start();
    }
    if r#as == AnimatedSizeAs::Span {
        look = look.w_fit().hugs();
    }
    look
}

fn inner_look_of(is_width_animated: bool) -> Look {
    let look = Look::new().p_1();
    if is_width_animated {
        return look.flex_none();
    }
    look
}

pub struct AnimatedSize {
    key: Key,
    axis: SizeAxis,
    r#as: AnimatedSizeAs,
    look: Look,
    content_look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(AnimatedSize);
ndekoui_gpui::default_new!(AnimatedSize);
ndekoui_gpui::attributes!(AnimatedSize);

impl AnimatedSize {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            axis: SizeAxis::default(),
            r#as: AnimatedSizeAs::default(),
            look: Look::new(),
            content_look: Look::new(),
            attributes: Attributes::new("animated-size"),
            children: Vec::new(),
        }
    }

    pub fn axis(mut self, axis: SizeAxis) -> Self {
        self.axis = axis;
        self
    }

    pub fn r#as(mut self, r#as: AnimatedSizeAs) -> Self {
        self.r#as = r#as;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Out of reach of the pointer while it is hidden.
    pub fn inert(mut self, inert: bool) -> Self {
        self.attributes.mark("inert".into(), inert);
        if inert {
            self.look = self.look.pointer_events_none();
        }
        self
    }

    pub fn content_look(mut self, content_look: Look) -> Self {
        self.content_look = content_look;
        self
    }
}

impl ParentElement for AnimatedSize {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AnimatedSize {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let measured = use_measured_size(window, cx);
        let should_reduce_motion = prefers_reduced_motion(cx);
        let transition = transition_of(should_reduce_motion);
        let size = use_size_look(window, cx, self.axis, measured.size(), &transition);
        let is_width_animated = self.axis.moves_width();
        let outer = outer_look_of(self.r#as, is_width_animated);
        let inner = inner_look_of(is_width_animated);
        let content = div()
            .look(cn([inner, self.content_look]))
            .children(self.children)
            .carried(measured);
        self.attributes
            .draw(cn([outer, self.look, size]))
            .child(content)
    }
}

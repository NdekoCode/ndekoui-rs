//! What a component gives beside one element: several of them, or a way to draw one again.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Display, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div,
};

use crate::component::Key;
use crate::look::{self, Look, Looked, env};
use crate::state::{Signal, provide, use_signal};

pub use crate::roots;

/// Elements that stand side by side in the element that receives them:
/// `div().children(StepHeader::new().roots(window, cx))`.
///
/// Where one element is wanted, `.child(roots)` lays them out as the element around lays its own
/// children: `env::flow()` is the display, direction, gap and alignment of that element, which
/// `Placed::request_layout` sets as it does the radius.
#[derive(Default, IntoElement)]
pub struct Roots(Vec<AnyElement>);

impl Roots {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn map<U>(self, work: impl FnOnce(Self) -> U) -> U {
        work(self)
    }

    /// Gives a value to everything drawn inside these elements.
    pub fn provided<T: Clone + 'static>(self, value: T) -> Self {
        let around = |element| provide(value.clone(), element).into_any_element();
        Self(self.0.into_iter().map(around).collect())
    }

    pub fn when(self, holds: bool, then: impl FnOnce(Self) -> Self) -> Self {
        match holds {
            true => then(self),
            false => self,
        }
    }

    pub fn when_some<T>(self, value: Option<T>, then: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(value) => then(self, value),
            None => self,
        }
    }
}

impl From<Vec<AnyElement>> for Roots {
    fn from(elements: Vec<AnyElement>) -> Self {
        Self(elements)
    }
}

impl RenderOnce for Roots {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut children = self.0;
        let is_alone = children.len() == 1;
        if is_alone {
            // Its widths and margins are the ones of the element around, as on the web.
            return children.remove(0);
        }
        let flow = env::flow().unwrap_or_default();
        let is_block = matches!(flow.display, None | Some(Display::Block));
        let is_sentence = is_block && look::has_words(&mut children);
        if is_sentence {
            let sentence = div().look(Look::new()).children(children);
            return sentence.into_any_element();
        }
        let mut around = div();
        *around.style() = flow;
        around.children(children).into_any_element()
    }
}

impl ParentElement for Roots {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(elements);
    }
}

impl IntoIterator for Roots {
    type Item = AnyElement;
    type IntoIter = std::vec::IntoIter<AnyElement>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// A component that draws several elements, for its parent to lay out.
pub trait RenderRoots: Sized {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots;
}

/// The same component where one element is wanted.
pub struct Together<C>(pub C);

impl<C: RenderRoots + 'static> RenderOnce for Together<C> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0.render_roots(window, cx)
    }
}

/// Runs the hooks of the component where it stands, under its own key.
pub fn draw_roots<C: RenderRoots>(
    key: &Key,
    component: C,
    window: &mut Window,
    cx: &mut App,
) -> Roots {
    let id: ElementId = key.id_in(window);
    let name = SharedString::new_static(std::any::type_name::<C>());
    window.with_id(name, |window| {
        window.with_id(id, |window| component.render_roots(window, cx))
    })
}

/// `component!` for a struct that implements `RenderRoots`.
#[macro_export]
macro_rules! roots {
    ([$($generics:tt)*] $name:ty) => {
        impl<$($generics)*> $name {
            #[allow(dead_code)]
            pub fn key(mut self, key: impl Into<$crate::gpui::ElementId>) -> Self {
                self.key = self.key.named(key);
                self
            }

            pub fn roots(
                self,
                window: &mut $crate::gpui::Window,
                cx: &mut $crate::gpui::App,
            ) -> $crate::drawing::Roots {
                let key = self.key.clone();
                $crate::drawing::draw_roots(&key, self, window, cx)
            }
        }

        impl<$($generics)*> $crate::gpui::IntoElement for $name {
            type Element = $crate::component::Component<$crate::drawing::Together<Self>>;

            fn into_element(self) -> Self::Element {
                let key = self.key.clone();
                $crate::component::Component::new(key, $crate::drawing::Together(self))
            }
        }
    };
    ($name:ty) => {
        $crate::roots!([] $name);
    };
}

/// Something that can be drawn again: what leaves the screen is drawn after its parent let it go.
#[derive(Clone, Default)]
pub struct Drawing(Option<Rc<dyn Fn() -> AnyElement>>);

impl Drawing {
    pub fn new<E: IntoElement>(draw: impl Fn() -> E + 'static) -> Self {
        Self(Some(Rc::new(move || draw().into_any_element())))
    }
}

impl<E: IntoElement, F: Fn() -> E + 'static> From<F> for Drawing {
    fn from(draw: F) -> Self {
        Self::new(draw)
    }
}

/// The same way to draw, not the same picture.
impl PartialEq for Drawing {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(one), Some(other)) => Rc::ptr_eq(one, other),
            (None, None) => true,
            _ => false,
        }
    }
}

impl IntoElement for Drawing {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        match self.0 {
            Some(draw) => draw(),
            None => gpui::Empty.into_any_element(),
        }
    }
}

/// A signal that follows a plain value, for the effects that read it.
#[track_caller]
pub fn use_latest<T: Clone + PartialEq + 'static>(
    window: &mut Window,
    cx: &mut App,
    value: T,
) -> Signal<T> {
    let latest = use_signal(window, cx, || value.clone());
    let is_old = *latest.peek() != value;
    if is_old {
        latest.set(value);
    }
    latest
}

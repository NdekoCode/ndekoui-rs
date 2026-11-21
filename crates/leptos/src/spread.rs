//! A view that the attributes spread onto its component do not reach.
//!
//! Leptos gives a component's `attr:` and `on:` to every element at the top
//! of its view. A part that draws a hidden `<input>` beside its own element,
//! as Base UI's checkbox does, wraps the input in [`SpreadProof`], so the
//! caller's attributes reach only the part's element, as in React.

use std::future::Future;

use leptos::tachys::html::attribute::Attribute;
use leptos::tachys::html::attribute::any_attribute::AnyAttribute;
use leptos::tachys::hydration::Cursor;
use leptos::tachys::renderer::types::{Element, Node};
use leptos::tachys::ssr::StreamBuilder;
use leptos::tachys::view::add_attr::AddAnyAttr;
use leptos::tachys::view::{Mountable, Position, PositionState, Render, RenderHtml};

/// Draws its view as it is, and ignores the attributes spread onto it.
pub(crate) struct SpreadProof<V>(pub(crate) V);

/// The state of a [`SpreadProof`] view, which lists no element, so a view
/// that spreads attributes onto the elements it holds skips it.
pub(crate) struct SpreadProofState<S>(S);

impl<S: Mountable> Mountable for SpreadProofState<S> {
    fn unmount(&mut self) {
        self.0.unmount();
    }

    fn mount(&mut self, parent: &Element, marker: Option<&Node>) {
        self.0.mount(parent, marker);
    }

    fn insert_before_this(&self, child: &mut dyn Mountable) -> bool {
        self.0.insert_before_this(child)
    }

    fn elements(&self) -> Vec<Element> {
        Vec::new()
    }
}

impl<V: Render> Render for SpreadProof<V> {
    type State = SpreadProofState<V::State>;

    fn build(self) -> Self::State {
        let state = self.0.build();
        SpreadProofState(state)
    }

    fn rebuild(self, state: &mut Self::State) {
        self.0.rebuild(&mut state.0);
    }
}

impl<V: RenderHtml> AddAnyAttr for SpreadProof<V> {
    type Output<SomeNewAttr: Attribute> = Self;

    fn add_any_attr<NewAttr: Attribute>(self, _attr: NewAttr) -> Self::Output<NewAttr> {
        self
    }
}

impl<V: RenderHtml> RenderHtml for SpreadProof<V> {
    type AsyncOutput = SpreadProof<V::AsyncOutput>;
    type Owned = SpreadProof<V::Owned>;

    const MIN_LENGTH: usize = V::MIN_LENGTH;

    fn dry_resolve(&mut self) {
        self.0.dry_resolve();
    }

    fn resolve(self) -> impl Future<Output = Self::AsyncOutput> + Send {
        let resolving = self.0.resolve();
        async move {
            let resolved = resolving.await;
            SpreadProof(resolved)
        }
    }

    fn html_len(&self) -> usize {
        self.0.html_len()
    }

    fn to_html_with_buf(
        self,
        buf: &mut String,
        position: &mut Position,
        escape: bool,
        mark_branches: bool,
        _extra_attrs: Vec<AnyAttribute>,
    ) {
        self.0
            .to_html_with_buf(buf, position, escape, mark_branches, Vec::new());
    }

    fn to_html_async_with_buf<const OUT_OF_ORDER: bool>(
        self,
        buf: &mut StreamBuilder,
        position: &mut Position,
        escape: bool,
        mark_branches: bool,
        _extra_attrs: Vec<AnyAttribute>,
    ) where
        Self: Sized,
    {
        self.0.to_html_async_with_buf::<OUT_OF_ORDER>(
            buf,
            position,
            escape,
            mark_branches,
            Vec::new(),
        );
    }

    fn hydrate<const FROM_SERVER: bool>(
        self,
        cursor: &Cursor,
        position: &PositionState,
    ) -> Self::State {
        let state = self.0.hydrate::<FROM_SERVER>(cursor, position);
        SpreadProofState(state)
    }

    fn into_owned(self) -> Self::Owned {
        let owned = self.0.into_owned();
        SpreadProof(owned)
    }
}

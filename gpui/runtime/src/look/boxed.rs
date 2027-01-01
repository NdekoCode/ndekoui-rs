//! A `Div` with a look: the element that keeps its states, moves, and paints what GPUI cannot.

use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, FocusHandle, GlobalElementId, Img,
    InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId, ParentElement,
    Pixels, Refineable, SharedString, Stateful, StatefulInteractiveElement, StyleRefinement,
    Styled, StyledImage, Svg, Window, div,
};

use super::Look;
use super::draw::{Facts, settle};
use super::env::{self, Frame, Live, Peer, Peers, Spot};
use super::layout::{self, order_of};
use super::placed::Placed;
use super::slot::{Lettering, Place, Slot, text_of};
use crate::state::runtime;
use crate::theme::theme;

const GROUP: &str = "ndekoui-live";

/// Gives a look to an element. Written before the children: `div().look(..).child(..)`.
pub trait Looked: Sized {
    fn look(self, look: Look) -> Boxed;
}

pub struct Boxed(Box<Build>);

/// What the element is made of until it is laid out.
struct Build {
    base: Option<Stateful<Div>>,
    image: Option<Img>,
    children: Vec<AnyElement>,
    look: Look,
    data: Vec<SharedString>,
    group: Option<SharedString>,
    place: &'static Location<'static>,
    is_touched: bool,
    placed: Option<Placed>,
}

impl Boxed {
    #[track_caller]
    fn new(mut base: Stateful<Div>, look: Look) -> Self {
        let mut own = Look::new();
        *own.style = std::mem::take(base.style());
        own.merge(look);
        Self(Box::new(Build {
            base: Some(base),
            image: None,
            children: Vec::new(),
            look: own,
            data: Vec::new(),
            group: None,
            place: Location::caller(),
            is_touched: false,
            placed: None,
        }))
    }

    fn base(&mut self) -> &mut Stateful<Div> {
        self.0
            .base
            .as_mut()
            .expect("an element is built before it is laid out")
    }

    fn with_base(mut self, change: impl FnOnce(Stateful<Div>) -> Stateful<Div>) -> Self {
        self.0.is_touched = true;
        self.0.base = self.0.base.take().map(change);
        self
    }

    /// Another look on top of the first one.
    pub fn look(mut self, look: Look) -> Self {
        self.0.look.merge(look);
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.base().interactivity().element_id = Some(id.into());
        self
    }

    /// A name read by `when_data`, `group_data`, `has_data`, `in_data` and `descendants`.
    pub fn data(mut self, name: impl Into<SharedString>, is_set: bool) -> Self {
        let name = name.into();
        self.0.data.retain(|known| *known != name);
        if is_set {
            self.0.data.push(name);
        }
        self
    }

    /// The name `descendants` finds the element by, as `td`.
    pub fn tag(self, name: impl Into<SharedString>) -> Self {
        self.data(name, true)
    }

    /// The name the looks below read its states by.
    pub fn group(mut self, name: impl Into<SharedString>) -> Self {
        self.0.group = Some(name.into());
        self
    }

    pub fn track_focus(self, handle: &FocusHandle) -> Self {
        self.with_base(|base| base.track_focus(handle))
    }

    pub fn focusable(self) -> Self {
        self.with_base(StatefulInteractiveElement::focusable)
    }

    pub fn tab_index(self, index: isize) -> Self {
        self.with_base(|base| base.tab_index(index))
    }

    pub fn tab_stop(self, is_stop: bool) -> Self {
        self.with_base(|base| base.tab_stop(is_stop))
    }
}

/// Keeps an id the element had, and invents none.
fn keyed(mut base: Div) -> Stateful<Div> {
    let id = base.interactivity().element_id.take();
    let mut base = base.id(GROUP);
    base.interactivity().element_id = id;
    base
}

impl Looked for Div {
    #[track_caller]
    fn look(self, look: Look) -> Boxed {
        Boxed::new(keyed(self), look)
    }
}

impl Looked for Stateful<Div> {
    #[track_caller]
    fn look(self, look: Look) -> Boxed {
        Boxed::new(self, look)
    }
}

/// The look's box, filled by the image: `object_fit` and the corners apply to it.
impl Looked for Img {
    #[track_caller]
    fn look(self, look: Look) -> Boxed {
        let mut boxed = Boxed::new(keyed(div()), look);
        boxed.0.image = Some(self);
        boxed
    }
}

impl Looked for Svg {
    #[track_caller]
    fn look(self, look: Look) -> Boxed {
        Boxed::new(keyed(div()), look).child(self.size_full())
    }
}

impl Styled for Boxed {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.0.look.style
    }
}

impl ParentElement for Boxed {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.children.extend(elements);
    }
}

impl InteractiveElement for Boxed {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.0.is_touched = true;
        self.base().interactivity()
    }
}

impl StatefulInteractiveElement for Boxed {}

fn framed(image: Img, look: &Look) -> Img {
    let mut image = image;
    if let Some(fit) = &look.extra.object_fit {
        image = image.object_fit(fit());
    }
    image.style().corner_radii.refine(&look.style.corner_radii);
    let size = &look.style.size;
    let has_ratio = look.style.aspect_ratio.is_some();
    let has_width = size.width.is_some() || has_ratio;
    let has_height = size.height.is_some() || has_ratio;
    if has_width {
        image = image.w_full();
    }
    if has_height {
        image = image.h_full();
    }
    image
}

/// Names an element by the line that made it, among the ones of the same line around it.
fn key_of(
    place: &'static Location<'static>,
    id: Option<&ElementId>,
    above: Option<&Frame>,
    window: &mut Window,
    cx: &mut App,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    place.hash(&mut hasher);
    id.hash(&mut hasher);
    let line = hasher.finish();
    let Some(above) = above else {
        runtime::begin_draw(window, cx);
        let order = runtime::place_of((GROUP, line).into(), window);
        order.hash(&mut hasher);
        return hasher.finish();
    };
    let mut places = above.places.borrow_mut();
    let order = places.iter().filter(|known| **known == line).count();
    places.push(line);
    above.key.hash(&mut hasher);
    order.hash(&mut hasher);
    hasher.finish()
}

fn live_of(key: u64, window: &mut Window) -> Rc<Live> {
    window.with_global_id((GROUP, key).into(), |id, window| {
        window.with_element_state::<Rc<Live>, _>(id, |live, _| {
            let live = live.unwrap_or_default();
            (live.clone(), live)
        })
    })
}

fn is_named(data: &[SharedString], name: &str) -> bool {
    data.iter().any(|own| own == name)
}

/// The looks the elements above give to this one: `*:` and `[&_td]:`.
fn add_given_looks(
    look: &mut Look,
    data: &[SharedString],
    spot: Option<&Spot>,
    above: Option<&Frame>,
) {
    if let Some(given) = spot.and_then(|spot| spot.look.as_ref()) {
        look.merge((**given).clone());
    }
    let is_nameless = data.is_empty();
    if is_nameless {
        return;
    }
    let mut frame = above;
    while let Some(current) = frame {
        for (name, given) in &current.descendants {
            if is_named(data, name) {
                look.merge((**given).clone());
            }
        }
        frame = current.parent.as_deref();
    }
}

/// `before` and `after`, as the elements they are on the web.
fn aside(part: Option<Look>) -> Option<AnyElement> {
    let part = part?;
    let content = part.extra.content.clone();
    let mut element = div().look(part);
    element.extend(content.map(IntoElement::into_any_element));
    Some(element.into_any_element())
}

impl Build {
    fn is_live(&self) -> bool {
        self.look.is_live || self.group.is_some()
    }

    fn facts<'a>(
        &'a self,
        live: Option<&'a Live>,
        spot: Option<&'a Spot>,
        frame: Option<&'a Frame>,
        peers: Option<&'a Peers>,
        window: &Window,
        cx: &App,
    ) -> Facts<'a> {
        Facts {
            live,
            spot,
            frame,
            peers,
            data: &self.data,
            is_empty: self.children.is_empty() && self.image.is_none(),
            is_still: cx.reduce_motion(),
            window_width: window.viewport_size().width.into(),
            is_dark: theme().is_dark,
        }
    }

    fn lay_out(&mut self, window: &mut Window, cx: &mut App) -> LayoutId {
        env::observe_window(window);
        let above = env::frame();
        let peers = env::peers();
        // Only the first element of a place stands there: the others are inside it.
        let place_taken = env::spot();
        let spot = place_taken.filter(|spot| spot.reads.replace(spot.reads.get() + 1) == 0);

        let mut base = self.base.take().expect("an element is laid out once");
        let id = base.interactivity().element_id.clone();
        let key = key_of(self.place, id.as_ref(), above.as_deref(), window, cx);
        let mut look = std::mem::take(&mut self.look);
        // GPUI's own methods, `overflow_y_scroll` for one, write in its element.
        let written_since = std::mem::take(base.style());
        look.merge(Look {
            style: Box::new(written_since),
            ..Look::new()
        });
        add_given_looks(&mut look, &self.data, spot.as_deref(), above.as_deref());
        self.look.is_live = look.is_live;
        let mut live = self.is_live().then(|| live_of(key, window));
        let facts = self.facts(
            live.as_deref(),
            spot.as_deref(),
            above.as_deref(),
            peers.as_ref(),
            window,
            cx,
        );
        let is_empty = facts.is_empty;
        let (mut plain, is_running) = settle(look, &facts, window);
        let needs_id = id.is_none() && (self.is_touched || plain.scrolls());
        if needs_id {
            base.interactivity().element_id = Some((GROUP, key).into());
        }

        let group = self.group.take().or_else(|| plain.extra.group.clone());
        let peer = plain.extra.peer.clone();
        let container = plain.extra.container.clone();
        let is_read = group.is_some() || peer.is_some() || container.is_some();
        if is_read && live.is_none() {
            live = Some(live_of(key, window));
        }
        env::tell_data(above.as_deref(), &self.data);
        if let (Some(name), Some(peers)) = (peer, &peers) {
            peers.borrow_mut().push(Peer {
                name,
                data: self.data.clone(),
                live: live.clone(),
            });
        }

        layout::prepare(&mut plain, live.as_deref(), window);
        let parts = plain.parts.take().map(|parts| *parts).unwrap_or_default();
        let known_width = live.as_ref().map(|live| live.size.get().width);
        let container = container.zip(known_width.filter(|width| *width > gpui::px(0.0)));
        let reads_heard = plain.reads_descendants || group.is_some();
        let inherited_tracking = above.as_ref().map_or(0.0, |frame| frame.tracking);
        let tracking = plain.extra.tracking.unwrap_or(inherited_tracking);
        let frame = Rc::new(Frame {
            parent: above,
            key,
            places: Default::default(),
            group,
            data: std::mem::take(&mut self.data),
            live: live.clone(),
            spot: spot.clone(),
            is_empty,
            container,
            vars: plain.vars.clone(),
            tracking,
            svg: parts.svg.map(Rc::new),
            svg_default: parts.svg_default.map(Rc::new),
            descendants: named_looks(parts.descendants),
            heard: reads_heard.then(Default::default),
        });

        if let Some(spot) = &spot {
            let default_z = i32::from(plain.extra.is_sticky.unwrap_or(false));
            spot.z.set(plain.extra.z.unwrap_or(default_z));
        }

        let mut children = std::mem::take(&mut self.children);
        if let Some(image) = self.image.take() {
            children.push(framed(image, &plain).into_any_element());
        }
        let has_content = !children.is_empty();
        let lettering = lettering_of(&plain, tracking, window);
        let around = parts.children.map(Rc::new);
        let window_width = f32::from(window.viewport_size().width);
        let children = in_order(children, window_width);
        let (mut slots, mut places) = in_slots(children, &lettering, around);
        if let Some(before) = aside(parts.before) {
            let (slot, place) = in_slot(before, &lettering, Spot::default());
            slots.insert(0, slot);
            places.insert(0, place);
        }
        if let Some(after) = aside(parts.after) {
            let (slot, place) = in_slot(after, &lettering, Spot::default());
            slots.push(slot);
            places.push(place);
        }
        let slots = layout::arrange(&mut plain, slots, &frame, live.as_deref(), window);
        base.extend(slots);

        let mut placed = Placed::new(plain, frame, live, places, is_running, has_content);
        let layout_id = placed.request_layout(base, window, cx);
        self.placed = Some(placed);
        layout_id
    }
}

/// Sorts by `order`. The ones that ask for none keep their turn.
fn in_order(children: Vec<AnyElement>, window_width: f32) -> Vec<AnyElement> {
    let ordered = children.into_iter().map(|mut child| {
        let order = order_of(&mut child, window_width);
        (order, child)
    });
    let mut ordered: Vec<(i32, AnyElement)> = ordered.collect();
    ordered.sort_by_key(|(order, _)| *order);
    ordered.into_iter().map(|(_, child)| child).collect()
}

fn named_looks(looks: Vec<(SharedString, Look)>) -> Vec<(SharedString, Rc<Look>)> {
    let named = looks.into_iter().map(|(name, look)| (name, Rc::new(look)));
    named.collect()
}

fn lettering_of(look: &Look, tracking: f32, window: &Window) -> Lettering {
    let rem = window.rem_size();
    let around = window.text_style().font_size;
    let font_size = look.style.text.font_size.unwrap_or(around);
    let has_gradient = look.extra.has_gradient_text.unwrap_or(false);
    let layers = look.extra.layers.as_ref().filter(|_| has_gradient);
    Lettering {
        tracking: tracking * f32::from(font_size.to_pixels(rem)),
        gradient: layers.and_then(|layers| layers.first().cloned()),
    }
}

fn in_slot(mut child: AnyElement, lettering: &Lettering, spot: Spot) -> (AnyElement, Rc<Place>) {
    let text = text_of(&mut child);
    let (slot, place) = Slot::new(child, text, lettering, spot);
    (slot.into_any_element(), place)
}

fn in_slots(
    children: Vec<AnyElement>,
    lettering: &Lettering,
    look: Option<Rc<Look>>,
) -> (Vec<AnyElement>, Vec<Rc<Place>>) {
    let count = children.len();
    let mut slots = Vec::with_capacity(count + 2);
    let mut places = Vec::with_capacity(count + 2);
    for (index, child) in children.into_iter().enumerate() {
        let spot = Spot {
            index,
            count,
            reads: Cell::new(0),
            look: look.clone(),
            z: Cell::new(0),
        };
        let (slot, place) = in_slot(child, lettering, spot);
        slots.push(slot);
        places.push(place);
    }
    (slots, places)
}

impl Boxed {
    /// The base look alone, for a parent that sorts its children before they are laid out.
    pub(super) fn written_look(&self) -> &Look {
        &self.0.look
    }

    fn placed(&mut self) -> &mut Placed {
        self.0
            .placed
            .as_mut()
            .expect("an element is laid out first")
    }
}

impl Element for Boxed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        Some(self.0.place)
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.0.lay_out(window, cx), ())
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
        self.placed().prepaint(bounds, window, cx);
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
        self.placed().paint(window, cx);
    }
}

//! A `Div` with a look: the element that keeps its states, moves, and paints what GPUI cannot.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, DefiniteLength, Display, Div, Edges, Element,
    ElementId, FocusHandle, GlobalElementId, HighlightStyle, Img, InspectorElementId,
    InteractiveElement, Interactivity, IntoElement, LayoutId, ParentElement, Pixels, Position,
    Refineable, SharedString, Stateful, StatefulInteractiveElement, Style, StyleRefinement, Styled,
    StyledImage, Svg, Window, div, relative,
};

use super::Look;
use super::draw::{Facts, settle};
use super::env::{self, Frame, Live, Peer, Spot};
use super::family::fit_family;
use super::fitted::Fitted;
use super::flow;
use super::frame_probe::framed_probe;
use super::grid::Area;
use super::layout::{self, order_of};
use super::placed::Placed;
use super::slot::{Lettering, PLACED, Place, Slot, text_of};
use super::weight::fit_weight;
use crate::state::runtime;
use crate::theme::theme;

const GROUP: &str = "ndekoui-live";
/// What `descendants` calls every element that carries a name.
const EVERYTHING: &str = "*";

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
    /// The box itself, when a row stands around it.
    in_row: Option<LayoutId>,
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
            in_row: None,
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

fn framed(image: Img, look: &Look) -> AnyElement {
    let mut image = image;
    if let Some(fit) = &look.extra.object_fit {
        image = image.object_fit(fit());
    }
    image.style().corner_radii.refine(&look.style.corner_radii);
    let size = &look.style.size;
    let has_ratio = look.style.aspect_ratio.is_some();
    let has_width = size.width.is_some() || has_ratio;
    let grows = look.style.flex_grow.is_some_and(|share| share > 0.0);
    let has_height = size.height.is_some() || has_ratio || grows;
    if has_width {
        image = image.w_full();
    }
    if has_height {
        image = image.h_full();
    }
    // The height of a box that only has a ratio is not known to its child: it needs the ratio too.
    if has_ratio {
        image.style().aspect_ratio = look.style.aspect_ratio;
        return image.into_any_element();
    }
    let has_both_sizes = has_width && has_height;
    if has_both_sizes {
        return Fitted::new(image).into_any_element();
    }
    image.into_any_element()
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
            let is_meant = *name == EVERYTHING || is_named(data, name);
            if is_meant {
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

fn aside_spot(part: &mut AnyElement, has_cells: bool) -> Spot {
    let area = has_cells.then(|| Area::first_guess(part));
    Spot {
        area: RefCell::new(area),
        ..Spot::default()
    }
}

impl Build {
    fn is_live(&self) -> bool {
        self.look.is_live || self.group.is_some()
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
        let has_no_child = self.children.iter_mut().all(is_empty_text);
        let is_empty = has_no_child && self.image.is_none();
        let facts = Facts {
            live: live.as_deref(),
            spot: spot.as_deref(),
            frame: above.as_deref(),
            peers: peers.as_ref(),
            data: &self.data,
            is_empty,
            is_still: cx.reduce_motion(),
            window_width: window.viewport_size().width.into(),
            is_dark: theme().is_dark,
        };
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
        fit_family(&mut plain.style.text, window);
        fit_weight(&mut plain.style.text, window);
        let parts = plain.parts.take().map(|parts| *parts).unwrap_or_default();
        let known_width = live.as_ref().map(|live| live.inner_width.get());
        let known_width = known_width.filter(|width| *width > gpui::px(0.0));
        let is_new_container = container.is_some() && known_width.is_none();
        let is_below_new = above.as_ref().is_some_and(|above| above.is_unmeasured);
        let container = container.zip(known_width);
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
            is_unmeasured: is_new_container || is_below_new,
            vars: plain.vars.clone(),
            tracking,
            svg: parts.svg.map(Rc::new),
            svg_default: parts.svg_default.map(Rc::new),
            descendants: named_looks(parts.descendants),
            heard: reads_heard.then(Default::default),
        });

        let is_apart = plain.style.position == Some(Position::Absolute);
        if let Some(spot) = &spot {
            spot.z.set(level_of(&plain));
            spot.keeps_levels.set(keeps_levels(&plain));
            spot.is_apart.set(is_apart);
            spot.order.set(plain.extra.order.unwrap_or_default());
            let is_cell = spot.area.borrow().is_some();
            if is_cell {
                // The grid around puts the cell where the child asks: inside it there is one track.
                let area = Area::of(&plain.style);
                spot.area.replace(Some(area));
                plain.style.grid_location = None;
            }
        }

        let mut children = std::mem::take(&mut self.children);
        if let Some(image) = self.image.take() {
            children.push(framed(image, &plain));
        }
        let has_content = !children.is_empty();
        let lettering = lettering_of(&plain, tracking, window);
        let around = parts.children.map(Rc::new);
        let window_width = f32::from(window.viewport_size().width);
        let told = told_orders(key);
        let (turns, children) = in_order(children, &told, &frame, window_width);
        let children = flow::sentence(&mut plain, children, window);
        let scroll_padding = plain.scrolls().then(|| padding_of(&plain, window));
        let has_cells = layout::has_cells(&plain);
        let (mut slots, mut places) = in_slots(
            children,
            &turns,
            &lettering,
            around,
            has_cells,
            scroll_padding,
        );
        let ordered = spots_of(&places);
        if let Some(mut before) = aside(parts.before) {
            let spot = aside_spot(&mut before, has_cells);
            let (slot, place) = in_slot(before, &lettering, spot);
            slots.insert(0, slot);
            places.insert(0, place);
        }
        if let Some(mut after) = aside(parts.after) {
            let spot = aside_spot(&mut after, has_cells);
            let (slot, place) = in_slot(after, &lettering, spot);
            slots.push(slot);
            places.push(place);
        }
        let spots = if has_cells {
            spots_of(&places)
        } else {
            Vec::new()
        };
        let areas = known_areas(&spots, live.as_deref());
        let slots = layout::arrange(&mut plain, slots, &areas, &frame, live.as_deref(), window);
        base.extend(slots);

        let needs_row = layout::needs_row(&plain, window);
        let is_full_height = plain.style.size.height == Some(relative(1.0).into());
        let grid = live.clone().filter(|_| has_cells);
        let mut placed = Placed::new(plain, frame, live, places, is_running, has_content);
        let layout_id = if is_apart {
            env::without_line(|| placed.request_layout(base, window, cx))
        } else {
            placed.request_layout(base, window, cx)
        };
        keep_orders(key, &turns, &ordered, told, window);
        if let Some(grid) = grid {
            keep_areas(&spots, &grid, window);
        }
        self.placed = Some(placed);
        if !needs_row {
            return layout_id;
        }
        self.in_row = Some(layout_id);
        let side = layout::side_of_text(window.text_style().text_align);
        let mut row = Style {
            display: Display::Flex,
            justify_content: Some(side),
            ..Style::default()
        };
        if is_full_height {
            row.size.height = relative(1.0).into();
        }
        window.request_layout(row, [layout_id], cx)
    }
}

/// On the web, a placed element is painted over the plain ones beside it, even the later ones.
fn level_of(look: &Look) -> i32 {
    let is_sticky = look.extra.is_sticky.unwrap_or(false);
    let is_placed = is_sticky || look.style.position.is_some();
    match look.extra.z {
        Some(0) => PLACED,
        Some(z) => z * 2,
        None if is_placed => PLACED,
        None => 0,
    }
}

fn keeps_levels(look: &Look) -> bool {
    let extra = &look.extra;
    let is_faded = look.style.opacity.is_some_and(|opacity| opacity < 1.0);
    let is_turned = extra.rotate.is_some_and(|degrees| degrees != 0.0);
    let is_scaled = [extra.scale_x, extra.scale_y]
        .iter()
        .flatten()
        .any(|scale| *scale != 1.0);
    let is_mapped = is_turned || is_scaled;
    // A heading kept in sight in a scroll box must not lift the box over the bar that floats on it.
    let is_scroll_box = look.scrolls();
    extra.z.is_some() || is_faded || is_mapped || is_scroll_box
}

/// A text of no letter: on the web it leaves its element empty.
fn is_empty_text(child: &mut AnyElement) -> bool {
    text_of(child).is_some_and(|text| text.is_empty())
}

fn spots_of(places: &[Rc<Place>]) -> Vec<Rc<Spot>> {
    let spots = places.iter().map(|place| place.spot.clone());
    spots.collect()
}

fn areas_of(spots: &[Rc<Spot>]) -> Vec<Area> {
    let areas = spots.iter().map(|spot| spot.area.borrow().clone());
    areas.map(Option::unwrap_or_default).collect()
}

/// The cells the children asked for in the draw before: a component only says it once drawn.
fn known_areas(spots: &[Rc<Spot>], live: Option<&Live>) -> Vec<Area> {
    let known = live.map(|live| live.areas.borrow().clone());
    let known = known.filter(|areas| areas.len() == spots.len());
    known.unwrap_or_else(|| areas_of(spots))
}

fn keep_areas(spots: &[Rc<Spot>], live: &Live, window: &Window) {
    let guessed = known_areas(spots, Some(live));
    let now = areas_of(spots);
    let has_changed = guessed != now;
    live.areas.replace(now);
    if has_changed {
        window.request_animation_frame();
    }
}

thread_local! {
    /// By box, the `order` of each of its children, for the few boxes where one asks for it.
    static ORDERS: RefCell<HashMap<u64, Vec<i32>>> = RefCell::default();
}

fn told_orders(key: u64) -> Vec<i32> {
    let told = ORDERS.with_borrow(|orders| orders.get(&key).cloned());
    told.unwrap_or_default()
}

/// Sorts by `order`, and says which child each one was. The ones that ask for none keep their turn.
/// A component only says its order once drawn: `told` is what they said in the draw before.
fn in_order(
    children: Vec<AnyElement>,
    told: &[i32],
    frame: &Frame,
    window_width: f32,
) -> (Vec<usize>, Vec<AnyElement>) {
    let ordered = children.into_iter().enumerate().map(|(turn, mut child)| {
        let own = order_of(&mut child, frame, window_width);
        let told = told.get(turn).copied().unwrap_or_default();
        let order = if own == 0 { told } else { own };
        (order, turn, child)
    });
    let mut ordered: Vec<(i32, usize, AnyElement)> = ordered.collect();
    ordered.sort_by_key(|(order, ..)| *order);
    let ordered = ordered.into_iter().map(|(_, turn, child)| (turn, child));
    ordered.unzip()
}

fn keep_orders(key: u64, turns: &[usize], spots: &[Rc<Spot>], told: Vec<i32>, window: &Window) {
    let is_one_sentence = turns.len() != spots.len();
    if is_one_sentence {
        return;
    }
    let mut now = vec![0; turns.len()];
    for (turn, spot) in turns.iter().zip(spots) {
        now[*turn] = spot.order.get();
    }
    let has_none = now.iter().all(|order| *order == 0);
    if has_none {
        now.clear();
    }
    if now == told {
        return;
    }
    ORDERS.with_borrow_mut(|orders| orders.insert(key, now));
    window.request_animation_frame();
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
        align: look
            .style
            .text
            .text_align
            .unwrap_or(window.text_style().text_align),
        gradient: layers.and_then(|layers| layers.first().cloned()),
        is_balanced: look.extra.is_balanced.unwrap_or(false),
    }
}

fn in_slot(mut child: AnyElement, lettering: &Lettering, spot: Spot) -> (AnyElement, Rc<Place>) {
    let text = text_of(&mut child);
    let (slot, place) = Slot::new(child, text, lettering, spot);
    (slot.into_any_element(), place)
}

/// A share of the width counts for nothing: no box that scrolls asks for one.
fn padding_of(look: &Look, window: &Window) -> Edges<Pixels> {
    let rem = window.rem_size();
    let padding = &look.style.padding;
    let side = |room: Option<DefiniteLength>| {
        let room = room.unwrap_or_default();
        room.to_pixels(AbsoluteLength::default(), rem)
    };
    Edges {
        top: side(padding.top),
        right: side(padding.right),
        bottom: side(padding.bottom),
        left: side(padding.left),
    }
}

/// `turns` says which child each one was before `order` moved it: `first` and `last` follow that.
fn in_slots(
    children: Vec<AnyElement>,
    turns: &[usize],
    lettering: &Lettering,
    look: Option<Rc<Look>>,
    has_cells: bool,
    scroll_padding: Option<Edges<Pixels>>,
) -> (Vec<AnyElement>, Vec<Rc<Place>>) {
    let count = children.len();
    let is_one_sentence = turns.len() != count;
    let mut slots = Vec::with_capacity(count + 2);
    let mut places = Vec::with_capacity(count + 2);
    for (rank, mut child) in children.into_iter().enumerate() {
        let index = if is_one_sentence { rank } else { turns[rank] };
        let area = has_cells.then(|| Area::first_guess(&mut child));
        let spot = Spot {
            index,
            count,
            reads: Cell::new(0),
            look: look.clone(),
            area: RefCell::new(area),
            ..Spot::default()
        };
        if let Some(padding) = scroll_padding {
            child = framed_probe(child, padding);
        }
        let (slot, place) = in_slot(child, lettering, spot);
        slots.push(slot);
        places.push(place);
    }
    (slots, places)
}

impl Boxed {
    /// The parts of a box that is only words written another way, with that way.
    pub(super) fn wording(&mut self) -> Option<(&mut [AnyElement], HighlightStyle)> {
        let build = &mut *self.0;
        let has_more = build.is_touched || build.image.is_some() || build.group.is_some();
        if has_more {
            return None;
        }
        let highlight = flow::highlight_of(&build.look)?;
        Some((&mut build.children, highlight))
    }

    /// The children as they were given, for a parent that reads their words.
    pub(crate) fn written_children(&mut self) -> &mut [AnyElement] {
        &mut self.0.children
    }

    /// The base look alone, for a parent that sorts its children before they are laid out.
    pub(super) fn written_look(&self) -> &Look {
        &self.0.look
    }

    pub(super) fn written_look_mut(&mut self) -> &mut Look {
        &mut self.0.look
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
        let own = self.0.in_row.map(|own| window.layout_bounds(own));
        let bounds = own.unwrap_or(bounds);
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

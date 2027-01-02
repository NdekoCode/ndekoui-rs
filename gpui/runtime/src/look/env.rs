//! What an element knows of the elements around it while it is drawn.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread::LocalKey;

use gpui::{
    Bounds, Corners, Hsla, LayoutId, Pixels, Point, SharedString, Size, StyleRefinement, Window,
    px, size,
};

use super::Look;
use super::affine::Affine;
use super::draw::Playing;
use super::glide::Glides;
use super::grid::Area;
use super::vars::VarList;
use super::when::State;
use crate::theme::theme;

/// What stays of an element from one draw to the next.
#[derive(Default)]
pub(crate) struct Live {
    pub hovered: Cell<bool>,
    pub active: Cell<bool>,
    pub focused: Cell<bool>,
    pub focus_within: Cell<bool>,
    pub by_keyboard: Cell<bool>,
    pub size: Cell<Size<Pixels>>,
    pub inner_width: Cell<Pixels>,
    pub parent: Cell<Size<Pixels>>,
    pub heard: RefCell<Vec<SharedString>>,
    pub glides: RefCell<Glides>,
    pub playing: Cell<Option<Playing>>,
    /// Where the children asked to stand in the grid.
    pub areas: RefCell<Vec<Area>>,
}

impl Live {
    pub fn is(&self, state: State) -> bool {
        match state {
            State::Hover => self.hovered.get(),
            State::Active => self.active.get(),
            State::Focus => self.focused.get(),
            State::FocusVisible => self.focused.get() && self.by_keyboard.get(),
            State::FocusWithin => self.focus_within.get(),
            _ => false,
        }
    }
}

/// The place of an element among its siblings, and what it tells its parent.
#[derive(Default)]
pub(crate) struct Spot {
    pub index: usize,
    pub count: usize,
    pub reads: Cell<usize>,
    pub look: Option<Rc<Look>>,
    pub z: Cell<i32>,
    /// What is inside never stands over what is outside: a stacking context.
    pub keeps_levels: Cell<bool>,
    /// Set in the cell of a grid: the element there says which one it wants.
    pub area: RefCell<Option<Area>>,
    /// Out of the layout of its siblings.
    pub is_apart: Cell<bool>,
    /// The `order` it asks for.
    pub order: Cell<i32>,
}

/// The first line of text of an element: the box it starts, and how far down it stands.
pub(crate) type Line = (LayoutId, Pixels);

impl Spot {
    pub fn is(&self, state: State) -> bool {
        match state {
            State::First => self.index == 0,
            State::Last => self.index + 1 == self.count,
            State::Odd => self.index.is_multiple_of(2),
            State::Even => !self.index.is_multiple_of(2),
            _ => false,
        }
    }
}

/// What an element gives to everything below it.
#[derive(Default)]
pub(crate) struct Frame {
    /// Names the element in its component, and what it keeps from one draw to the next.
    pub key: u64,
    /// The lines of code that made the elements below, to tell them apart by their order.
    pub places: RefCell<Vec<u64>>,
    pub parent: Option<Rc<Frame>>,
    pub group: Option<SharedString>,
    pub data: Vec<SharedString>,
    pub live: Option<Rc<Live>>,
    pub spot: Option<Rc<Spot>>,
    pub is_empty: bool,
    pub container: Option<(SharedString, Pixels)>,
    /// A container above, or this one, is not measured yet: what reads its width is not final.
    pub is_unmeasured: bool,
    pub vars: VarList,
    pub tracking: f32,
    pub svg: Option<Rc<Look>>,
    pub svg_default: Option<Rc<Look>>,
    pub descendants: Vec<(SharedString, Rc<Look>)>,
    /// Filled by the elements below with their data names.
    pub heard: Option<Rc<RefCell<Vec<SharedString>>>>,
}

pub(crate) struct Peer {
    pub name: SharedString,
    pub data: Vec<SharedString>,
    pub live: Option<Rc<Live>>,
}

pub(crate) type Peers = Rc<RefCell<Vec<Peer>>>;

/// How far in the corner of a round box a square one sticks out, in shares of the radius.
const CORNER_REACH: f32 = 0.29;

thread_local! {
    static FRAME: RefCell<Option<Rc<Frame>>> = const { RefCell::new(None) };
    static SPOT: RefCell<Option<Rc<Spot>>> = const { RefCell::new(None) };
    static PEERS: RefCell<Option<Peers>> = const { RefCell::new(None) };
    static WINDOW: Cell<Size<Pixels>> = const { Cell::new(size(px(1280.0), px(800.0))) };
    static FLOW: RefCell<Option<Rc<StyleRefinement>>> = const { RefCell::new(None) };
    static RADIUS: Cell<Pixels> = const { Cell::new(px(0.0)) };
    static PARENT: Cell<Bounds<Pixels>> = Cell::default();
    static POSITIONED: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
    static IS_SENTENCE: Cell<bool> = const { Cell::new(false) };
    static SCROLLER: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
    static MAP: Cell<Affine> = const { Cell::new(Affine::SAME) };
    static ROUND: Cell<Option<Round>> = const { Cell::new(None) };
    static SPILLS: Cell<Corners<bool>> = const { Cell::new(NO_SPILL) };
    static SURFACE: Cell<Option<Hsla>> = const { Cell::new(None) };
    static HAS_FOCUS: Cell<bool> = const { Cell::new(false) };
    static LINE: Cell<Option<Line>> = const { Cell::new(None) };
    static LEVEL: Cell<i32> = const { Cell::new(0) };
    static TURN: Cell<isize> = const { Cell::new(1) };
}

/// A number that grows as the page is read. GPUI gives the Tab key the order of the painting,
/// where the placed elements come last: each element paints in a tab group with its number.
pub(crate) fn next_turn() -> isize {
    let turn = TURN.get();
    TURN.set(turn + 1);
    turn
}

fn with_cell<T: Copy + 'static, R>(
    key: &'static LocalKey<Cell<T>>,
    value: T,
    f: impl FnOnce() -> R,
) -> R {
    let before = key.replace(value);
    let result = f();
    key.set(before);
    result
}

fn with_shared<T: 'static, R>(
    key: &'static LocalKey<RefCell<Option<Rc<T>>>>,
    value: Option<Rc<T>>,
    f: impl FnOnce() -> R,
) -> R {
    let before = key.replace(value);
    let result = f();
    key.replace(before);
    result
}

pub(crate) fn frame() -> Option<Rc<Frame>> {
    FRAME.with_borrow(Clone::clone)
}

pub(crate) fn with_frame<R>(frame: Option<Rc<Frame>>, f: impl FnOnce() -> R) -> R {
    with_shared(&FRAME, frame, f)
}

pub(crate) fn spot() -> Option<Rc<Spot>> {
    SPOT.with_borrow(Clone::clone)
}

pub(crate) fn with_spot<R>(spot: Option<Rc<Spot>>, f: impl FnOnce() -> R) -> R {
    with_shared(&SPOT, spot, f)
}

pub(crate) fn peers() -> Option<Peers> {
    PEERS.with_borrow(Clone::clone)
}

pub(crate) fn with_peers<R>(peers: Option<Peers>, f: impl FnOnce() -> R) -> R {
    with_shared(&PEERS, peers, f)
}

pub(crate) fn window_size() -> Size<Pixels> {
    WINDOW.get()
}

/// Keeps the window's size for `vw` and `vh`, and draws again when they read an old one.
pub(crate) fn observe_window(window: &Window) {
    let now = window.viewport_size();
    let before = WINDOW.replace(now);
    let has_changed = before != now;
    if has_changed {
        window.request_animation_frame();
    }
}

/// The corner of the element around, for `rounded-[inherit]` in a component's render.
pub fn parent_radius() -> Pixels {
    RADIUS.get()
}

pub(crate) fn with_radius<R>(radius: Pixels, f: impl FnOnce() -> R) -> R {
    with_cell(&RADIUS, radius, f)
}

/// How the element around lays its children, for a component that stands for several of them.
pub(crate) fn flow() -> Option<StyleRefinement> {
    FLOW.with_borrow(|flow| flow.as_deref().cloned())
}

pub(crate) fn with_flow<R>(style: &StyleRefinement, f: impl FnOnce() -> R) -> R {
    let flow = StyleRefinement {
        display: style.display,
        flex_direction: style.flex_direction,
        flex_wrap: style.flex_wrap,
        align_items: style.align_items,
        align_content: style.align_content,
        justify_content: style.justify_content,
        gap: style.gap.clone(),
        grid_cols: style.grid_cols,
        grid_rows: style.grid_rows,
        ..StyleRefinement::default()
    };
    with_shared(&FLOW, Some(Rc::new(flow)), f)
}

/// Whether the element stands in the cell of a table.
pub(crate) fn is_in_cell() -> bool {
    let frame = frame();
    let data = frame.as_ref().map(|frame| frame.data.as_slice());
    let mut names = data.unwrap_or_default().iter();
    names.any(|name| name == "td" || name == "th")
}

/// The inside of the parent, once it is laid out.
pub fn parent_box() -> Bounds<Pixels> {
    PARENT.get()
}

pub(crate) fn with_parent_box<R>(bounds: Bounds<Pixels>, f: impl FnOnce() -> R) -> R {
    with_cell(&PARENT, bounds, f)
}

/// The box an absolute element takes its shares of: the nearest one with a position.
pub(crate) fn positioned_box() -> Bounds<Pixels> {
    POSITIONED.get().unwrap_or_else(parent_box)
}

pub(crate) fn with_positioned_box<R>(bounds: Option<Bounds<Pixels>>, f: impl FnOnce() -> R) -> R {
    let bounds = bounds.or(POSITIONED.get());
    with_cell(&POSITIONED, bounds, f)
}

/// Whether the parent lays its children out as the words of a sentence.
pub(crate) fn is_in_sentence() -> bool {
    IS_SENTENCE.get()
}

pub(crate) fn with_sentence<R>(is_sentence: bool, f: impl FnOnce() -> R) -> R {
    with_cell(&IS_SENTENCE, is_sentence, f)
}

pub(crate) fn scroller() -> Option<Bounds<Pixels>> {
    SCROLLER.get()
}

pub(crate) fn with_scroller<R>(bounds: Option<Bounds<Pixels>>, f: impl FnOnce() -> R) -> R {
    with_cell(&SCROLLER, bounds, f)
}

/// Where the scales and turns of the elements above put a point.
pub(crate) fn map() -> Affine {
    MAP.get()
}

pub(crate) fn with_map<R>(map: Affine, f: impl FnOnce() -> R) -> R {
    with_cell(&MAP, map, f)
}

/// A box with round corners that cuts what is inside, on the screen.
pub(crate) type Round = (Bounds<Pixels>, Corners<Pixels>);

pub(crate) fn round() -> Option<Round> {
    ROUND.get()
}

pub(crate) fn with_round<R>(round: Option<Round>, f: impl FnOnce() -> R) -> R {
    with_cell(&ROUND, round, f)
}

/// The corner of a box seen in a corner of the one that cuts it: GPUI only cuts straight.
fn corner_in(own: Pixels, around: Pixels, away: Point<Pixels>) -> Pixels {
    let distance = away.x.abs().max(away.y.abs());
    let is_in_corner = distance < around * CORNER_REACH;
    if !is_in_corner {
        return own;
    }
    own.max(around - distance)
}

/// The corner of a box after a straight cut: nothing is left of a curve that is all outside.
fn curve_left(corner: Pixels, cut: Point<Pixels>) -> Pixels {
    let depth = cut.x.abs().max(cut.y.abs());
    if depth >= corner {
        return px(0.0);
    }
    corner
}

/// What is seen of a box inside the round ones above it.
pub(crate) fn seen_in_round(bounds: Bounds<Pixels>, corners: Corners<Pixels>) -> Round {
    let Some((cut, around)) = round() else {
        return (bounds, corners);
    };
    let seen = bounds.intersect(&cut);
    if seen.is_empty() {
        return (bounds, corners);
    }
    let corners = Corners {
        top_left: curve_left(corners.top_left, seen.origin - bounds.origin),
        top_right: curve_left(corners.top_right, seen.top_right() - bounds.top_right()),
        bottom_right: curve_left(
            corners.bottom_right,
            seen.bottom_right() - bounds.bottom_right(),
        ),
        bottom_left: curve_left(
            corners.bottom_left,
            seen.bottom_left() - bounds.bottom_left(),
        ),
    };
    let top_left = seen.origin - cut.origin;
    let top_right = seen.top_right() - cut.top_right();
    let bottom_right = seen.bottom_right() - cut.bottom_right();
    let bottom_left = seen.bottom_left() - cut.bottom_left();
    let corners = Corners {
        top_left: corner_in(corners.top_left, around.top_left, top_left),
        top_right: corner_in(corners.top_right, around.top_right, top_right),
        bottom_right: corner_in(corners.bottom_right, around.bottom_right, bottom_right),
        bottom_left: corner_in(corners.bottom_left, around.bottom_left, bottom_left),
    };
    (seen, corners)
}

/// Less than this is the rounding of a layout.
const SPILL: Pixels = px(0.5);

const NO_SPILL: Corners<bool> = Corners {
    top_left: false,
    top_right: false,
    bottom_right: false,
    bottom_left: false,
};

/// A picture wider or taller than the round box that cuts it has no corner of its own there: the box
/// hides what spills once all is painted.
pub(crate) fn tell_spills(bounds: Bounds<Pixels>, (seen, corners): Round) {
    let is_cut = |radius: Pixels, away: Point<Pixels>| {
        let is_away = away.x.abs() > SPILL || away.y.abs() > SPILL;
        radius > px(0.0) && is_away
    };
    let top_left = is_cut(corners.top_left, seen.origin - bounds.origin);
    let top_right = is_cut(corners.top_right, seen.top_right() - bounds.top_right());
    let bottom_right = is_cut(
        corners.bottom_right,
        seen.bottom_right() - bounds.bottom_right(),
    );
    let bottom_left = is_cut(
        corners.bottom_left,
        seen.bottom_left() - bounds.bottom_left(),
    );
    pass_spills(Corners {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    });
}

/// Leaves to the box above the corners this one does not round itself.
pub(crate) fn pass_spills(left: Corners<bool>) {
    let before = SPILLS.get();
    SPILLS.set(Corners {
        top_left: before.top_left || left.top_left,
        top_right: before.top_right || left.top_right,
        bottom_right: before.bottom_right || left.bottom_right,
        bottom_left: before.bottom_left || left.bottom_left,
    });
}

/// Runs `f`, and gives the corners a picture painted in it spills over.
pub(crate) fn watch_spills(f: impl FnOnce()) -> Corners<bool> {
    let before = SPILLS.replace(NO_SPILL);
    f();
    SPILLS.replace(before)
}

/// The colour behind the element.
pub(crate) fn surface() -> Hsla {
    SURFACE.get().unwrap_or_else(|| theme().background)
}

pub(crate) fn with_surface<R>(color: Hsla, f: impl FnOnce() -> R) -> R {
    with_cell(&SURFACE, Some(color), f)
}

/// Runs `f`, and says whether an element drawn in it has the focus.
pub(crate) fn watch_focus<R>(f: impl FnOnce() -> R) -> (R, bool) {
    let before = HAS_FOCUS.replace(false);
    let result = f();
    let has_focus = HAS_FOCUS.get();
    HAS_FOCUS.set(before || has_focus);
    (result, has_focus)
}

pub(crate) fn tell_focus() {
    HAS_FOCUS.set(true);
}

/// Runs `f`, and gives the highest level asked by an element laid out in it.
pub(crate) fn watch_level<R>(f: impl FnOnce() -> R) -> (R, i32) {
    let before = LEVEL.replace(0);
    let result = f();
    let level = LEVEL.replace(before);
    (result, level)
}

pub(crate) fn tell_level(level: i32) {
    LEVEL.set(LEVEL.get().max(level));
}

/// Runs `f`, and gives the first line of text laid out in it.
pub(crate) fn watch_line<R>(f: impl FnOnce() -> R) -> (R, Option<Line>) {
    let before = LINE.take();
    let result = f();
    let line = LINE.get();
    LINE.set(before.or(line));
    (result, line)
}

/// Lays out what stands apart from the text around it.
pub(crate) fn without_line<R>(f: impl FnOnce() -> R) -> R {
    let before = LINE.get();
    let result = f();
    LINE.set(before);
    result
}

pub(crate) fn tell_line(line: Line) {
    let is_first = LINE.get().is_none();
    if is_first {
        LINE.set(Some(line));
    }
}

pub(crate) fn container_width(frame: Option<&Frame>, name: Option<&str>) -> Option<Pixels> {
    let mut frame = frame;
    while let Some(current) = frame {
        if let Some((own_name, width)) = &current.container {
            let is_wanted = name.is_none_or(|name| name == own_name.as_ref());
            if is_wanted {
                return Some(*width);
            }
        }
        frame = current.parent.as_deref();
    }
    None
}

pub(crate) fn group<'a>(frame: Option<&'a Frame>, name: &str) -> Option<&'a Frame> {
    let mut frame = frame;
    while let Some(current) = frame {
        let is_wanted = current.group.as_ref().is_some_and(|group| group == name);
        if is_wanted {
            return Some(current);
        }
        frame = current.parent.as_deref();
    }
    None
}

/// Whether the pointer is over the button around the element drawn now, and the keyboard on it.
pub(crate) fn button_activity() -> Option<(bool, bool)> {
    let mut frame = frame();
    while let Some(current) = frame {
        let is_button = current.data.iter().any(|data| data == "slot=button");
        if is_button {
            let live = current.live.as_ref()?;
            let is_hovered = live.is(State::Hover);
            let is_focused = live.is(State::FocusVisible);
            return Some((is_hovered, is_focused));
        }
        frame = current.parent.clone();
    }
    None
}

/// Whether an element above carries this data name.
pub(crate) fn is_in_data(frame: Option<&Frame>, name: &str) -> bool {
    let mut frame = frame;
    while let Some(current) = frame {
        let has_name = current.data.iter().any(|data| data == name);
        if has_name {
            return true;
        }
        frame = current.parent.as_deref();
    }
    false
}

/// Tells the elements above which data names are set here.
pub(crate) fn tell_data(frame: Option<&Frame>, data: &[SharedString]) {
    if data.is_empty() {
        return;
    }
    let mut frame = frame;
    while let Some(current) = frame {
        if let Some(heard) = &current.heard {
            heard.borrow_mut().extend_from_slice(data);
        }
        frame = current.parent.as_deref();
    }
}

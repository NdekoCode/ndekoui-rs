//! What an element knows of the elements around it while it is drawn.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread::LocalKey;

use gpui::{Bounds, Hsla, Pixels, SharedString, Size, Window, px, size};

use super::Look;
use super::affine::Affine;
use super::draw::Playing;
use super::glide::Glides;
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
}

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

thread_local! {
    static FRAME: RefCell<Option<Rc<Frame>>> = const { RefCell::new(None) };
    static SPOT: RefCell<Option<Rc<Spot>>> = const { RefCell::new(None) };
    static PEERS: RefCell<Option<Peers>> = const { RefCell::new(None) };
    static WINDOW: Cell<Size<Pixels>> = const { Cell::new(size(px(1280.0), px(800.0))) };
    static RADIUS: Cell<Pixels> = const { Cell::new(px(0.0)) };
    static PARENT: Cell<Bounds<Pixels>> = Cell::default();
    static SCROLLER: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
    static MAP: Cell<Affine> = const { Cell::new(Affine::SAME) };
    static SURFACE: Cell<Option<Hsla>> = const { Cell::new(None) };
    static HAS_FOCUS: Cell<bool> = const { Cell::new(false) };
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

/// The inside of the parent, once it is laid out.
pub fn parent_box() -> Bounds<Pixels> {
    PARENT.get()
}

pub(crate) fn with_parent_box<R>(bounds: Bounds<Pixels>, f: impl FnOnce() -> R) -> R {
    with_cell(&PARENT, bounds, f)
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

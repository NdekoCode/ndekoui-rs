//! What the scripts of the web edition did: find an element by its name and act on it.
//! `html` and the controls name what they draw, with their id and their `.data(..)` names.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::{Rc, Weak};

use gpui::prelude::*;
use gpui::{
    AnyWindowHandle, App, Bounds, ClipboardItem, ContentMask, FocusHandle, Hsla, Modifiers,
    MouseUpEvent, Pixels, Point, SharedString, Subscription, WeakFocusHandle, Window, canvas, fill,
    px,
};

use crate::control::focus;
use crate::html::{Extent, Spot, WebKey, key_of_stroke};
use crate::labels::focus_handle_of;
use crate::motion::{Mover, ScrollContainer};
use crate::state::{Signal, runtime, spawn, use_hook, use_signal};
use crate::time::{Frames, now_ms, wait_ms};

/// What a script asks of a text field.
#[derive(Clone)]
pub enum FieldAct {
    SelectAll,
    CaretAtEnd,
    /// From and to, in characters.
    Select(Range<usize>),
    /// Tells from where to where the text is selected, in characters.
    Read(Rc<dyn Fn(usize, usize)>),
}

type Act = Rc<dyn Fn(FieldAct)>;
type Press = Rc<dyn Fn()>;
type TextBoxes = Rc<dyn Fn(Range<usize>, &App) -> Vec<Bounds<Pixels>>>;

#[derive(Clone, Default)]
struct Named {
    focus: Option<WeakFocusHandle>,
    field: Option<Act>,
    text_boxes: Option<TextBoxes>,
    press: Option<Press>,
    place: Option<Bounds<Pixels>>,
    /// The draw that showed it last.
    place_draw: u64,
    scroll: Option<ScrollContainer>,
    watchers: Vec<(Signal<bool>, f64)>,
    outside: Vec<Weak<dyn Fn()>>,
    followers: Vec<Weak<dyn Fn(Bounds<Pixels>)>>,
    shaken_at: Option<f64>,
    holds_focus: bool,
    /// What carries this name in the last draw, with its rank in the page.
    group: Vec<(u64, WeakFocusHandle)>,
    group_draw: u64,
}

thread_local! {
    static NAMED: RefCell<HashMap<SharedString, Named>> = RefCell::default();
    static RANK: Cell<u64> = const { Cell::new(0) };
}

impl Named {
    fn move_to(&mut self, bounds: Bounds<Pixels>) {
        self.place_draw = runtime::draw_number();
        let is_same = self.place == Some(bounds);
        if is_same {
            return;
        }
        self.place = Some(bounds);
        self.followers.retain(|follow| follow.strong_count() > 0);
        for follow in self.followers.iter().filter_map(Weak::upgrade) {
            follow(bounds);
        }
    }
}

fn name(name: impl Into<SharedString>, change: impl FnOnce(&mut Named)) {
    let name = name.into();
    NAMED.with_borrow_mut(|named| change(named.entry(name).or_default()));
}

/// Called on each draw by an element that takes the focus.
pub fn name_focus(of: impl Into<SharedString>, handle: &FocusHandle) {
    let draw = runtime::draw_number();
    let rank = RANK.get();
    RANK.set(rank + 1);
    name(of, |named| {
        if named.group_draw != draw {
            named.group.clear();
            named.group_draw = draw;
        }
        let handle = handle.downgrade();
        let last = named.group.last();
        let is_known = last.is_some_and(|(_, known)| *known == handle);
        if !is_known {
            named.group.push((rank, handle.clone()));
        }
        named.focus = Some(handle);
    });
}

/// Called on each draw by a text field.
pub fn name_field(of: impl Into<SharedString>, act: impl Fn(FieldAct) + 'static) {
    name(of, |named| named.field = Some(Rc::new(act)));
}

/// Called on each draw by a text field: where a part of its text is, in bytes, one box per line.
pub fn name_text(
    of: impl Into<SharedString>,
    boxes: impl Fn(Range<usize>, &App) -> Vec<Bounds<Pixels>> + 'static,
) {
    name(of, |named| named.text_boxes = Some(Rc::new(boxes)));
}

/// Called on each draw by an element that can be pressed.
pub fn name_press(of: impl Into<SharedString>, press: impl Fn() + 'static) {
    name(of, |named| named.press = Some(Rc::new(press)));
}

/// Called on each draw by an element that scrolls what it holds.
pub fn name_scroll(of: impl Into<SharedString>, container: ScrollContainer) {
    name(of, |named| named.scroll = Some(container));
}

/// Tells where something without an element of its own is, for `reveal_on` and the like.
pub fn tell_place(of: impl Into<SharedString>, bounds: Bounds<Pixels>) {
    name(of, |named| named.move_to(bounds));
}

/// A child that notes where its parent is drawn, and hears the presses outside of it.
pub fn name_place(of: impl Into<SharedString>) -> impl IntoElement {
    let of = of.into();
    let place = of.clone();
    let note = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
        let view = window.content_mask().bounds;
        let focus = focus_marked(&place).or_else(|| {
            let field_id = place.strip_suffix("-box")?;
            focus_handle_of(field_id)
        });
        let holds_focus = focus.is_some_and(|focus| focus.contains_focused(window, cx));
        name(place, |named| {
            named.holds_focus = holds_focus;
            named.move_to(bounds);
            named.tell_seen(bounds, view);
        });
    };
    let listen = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let outside = NAMED.with_borrow(|named| {
            let named = named.get(&of);
            named.map(|named| named.outside.clone()).unwrap_or_default()
        });
        if outside.is_empty() {
            return;
        }
        // On release: a press on what the element opened is done by then.
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, _| {
            let is_outside = phase.bubble() && !bounds.contains(&event.position);
            if !is_outside {
                return;
            }
            for press in outside.iter().filter_map(Weak::upgrade) {
                press();
            }
        });
    };
    canvas(note, listen).absolute().inset(px(0.0))
}

/// Tells where the named element is, now and each time it moves, as long as the value it gives is
/// kept.
pub fn follow_place(selector: &str, follow: impl Fn(Bounds<Pixels>) + 'static) -> Rc<dyn Any> {
    let follow: Rc<dyn Fn(Bounds<Pixels>)> = Rc::new(follow);
    for followed in names_of(selector) {
        name(followed, |named| {
            named.followers.push(Rc::downgrade(&follow));
            if let Some(place) = named.place {
                follow(place);
            }
        });
    }
    Rc::new(follow)
}

/// Runs `press` on each press outside of the named element, as long as the value it gives is kept.
pub fn presses_outside(selector: &str, press: impl Fn() + 'static) -> Rc<dyn Fn()> {
    let press: Rc<dyn Fn()> = Rc::new(press);
    for watched in names_of(selector) {
        name(watched, |named| {
            named.outside.retain(|press| press.strong_count() > 0);
            named.outside.push(Rc::downgrade(&press));
        });
    }
    press
}

/// A key pressed anywhere in the window.
pub struct PageKey {
    pub key: WebKey,
    pub modifiers: Modifiers,
    /// A text field has the focus.
    pub is_typing: bool,
    pub is_caps_on: bool,
    /// The focus is in an open menu.
    pub is_in_menu: bool,
}

impl PageKey {
    pub fn is_letter(&self, letter: &str) -> bool {
        self.key.to_string().to_lowercase() == letter
    }

    pub fn has_command(&self) -> bool {
        self.modifiers.platform || self.modifiers.control
    }

    pub fn is_bare(&self) -> bool {
        !self.has_command() && !self.modifiers.alt
    }
}

/// Hears the keys before anything else, as long as the value it gives is kept. `hear` answers
/// whether it took the key, which then goes nowhere else.
pub fn page_keys(hear: impl Fn(&PageKey) -> bool + 'static) -> Subscription {
    let app = runtime::app();
    app.update(|cx| {
        cx.intercept_keystrokes(move |event, window, cx| {
            let contexts = window.context_stack();
            let pressed = PageKey {
                key: key_of_stroke(&event.keystroke),
                modifiers: event.keystroke.modifiers,
                is_caps_on: window.capslock().on,
                is_typing: contexts.iter().any(|context| context.contains("Input")),
                is_in_menu: contexts.iter().any(|context| context.contains("menu")),
            };
            if hear(&pressed) {
                cx.stop_propagation();
            }
        })
    })
}

const SHAKE_MS: f64 = 400.0;

const SHAKE_REACH: f64 = 6.0;

/// Shakes the element that carries `shaken(name)` from side to side, once.
pub fn shake(selector: &str) {
    for shaken in names_of(selector) {
        name(shaken, |named| named.shaken_at = Some(now_ms()));
    }
    spawn(async { runtime::app().update(|cx| cx.refresh_windows()) });
}

/// `element.carried(page::shaken(name))`: the element `shake` moves.
pub fn shaken(name: impl Into<SharedString>) -> Shaken {
    Shaken { name: name.into() }
}

pub struct Shaken {
    name: SharedString,
}

impl Mover for Shaken {
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) -> Point<Pixels> {
        name(self.name.clone(), |named| named.place = Some(bounds));
        let shaken_at = NAMED.with_borrow(|named| named.get(&self.name)?.shaken_at);
        let Some(shaken_at) = shaken_at else {
            return Point::default();
        };
        let share = (now_ms() - shaken_at) / SHAKE_MS;
        if share >= 1.0 {
            name(self.name.clone(), |named| named.shaken_at = None);
            return Point::default();
        }
        window.request_animation_frame();
        let swing = (share * std::f64::consts::TAU * 2.0).sin();
        let reach = SHAKE_REACH * (1.0 - share);
        gpui::point(px((swing * reach) as f32), px(0.0))
    }
}

impl Named {
    fn tell_seen(&mut self, place: Bounds<Pixels>, view: Bounds<Pixels>) {
        let area = |bounds: Bounds<Pixels>| {
            let width = f64::from(bounds.size.width);
            let height = f64::from(bounds.size.height);
            width.max(0.0) * height.max(0.0)
        };
        let seen = area(place.intersect(&view));
        let whole = area(place);
        self.watchers.retain(|(is_seen, share)| {
            let shows = seen > 0.0 && seen >= whole * share;
            let Ok(was_seen) = is_seen.try_peek().map(|was_seen| *was_seen) else {
                return false;
            };
            if shows != was_seen {
                is_seen.set(shows);
            }
            true
        });
    }
}

fn place_drawn_in(draw: u64, selector: &str) -> Option<Bounds<Pixels>> {
    let names = names_of(selector);
    NAMED.with_borrow(|named| {
        let known = names.iter().filter_map(|name| named.get(name.as_str()));
        let mut shown = known.filter(|named| named.place_draw == draw);
        shown.find_map(|named| named.place)
    })
}

/// Where an element is, from the corner of the one around it. `None` when the last draw showed
/// only one of them. The component is drawn again when the answer changes.
#[track_caller]
pub fn use_place_in(
    window: &mut Window,
    cx: &mut App,
    selector: &str,
    around: &str,
) -> Option<Bounds<Pixels>> {
    let known = use_signal(window, cx, || None::<Bounds<Pixels>>);
    let draw = runtime::draw_number();
    let selector = selector.to_string();
    let around = around.to_string();
    cx.defer(move |_| {
        let inner = place_drawn_in(draw, &selector);
        let outer = place_drawn_in(draw, &around);
        let place = inner.zip(outer).map(|(inner, outer)| Bounds {
            origin: inner.origin - outer.origin,
            size: inner.size,
        });
        let Ok(was) = known.try_peek().map(|was| *was) else {
            return;
        };
        if was != place {
            known.set(place);
        }
    });
    known()
}

/// Whether the named element is on screen, `share` of it at least.
#[track_caller]
pub fn use_seen(window: &mut Window, cx: &mut App, selector: &str, share: f64) -> Signal<bool> {
    let is_seen = use_signal(window, cx, || false);
    let names = names_of(selector);
    use_hook(window, cx, || {
        for name_watched in names {
            name(name_watched, |named| named.watchers.push((is_seen, share)));
        }
    });
    is_seen
}

/// Whether the focus is on the named element or inside it.
pub fn holds_focus(selector: &str, window: &Window, cx: &App) -> bool {
    let names = names_of(selector);
    let mut handles = names.iter().filter_map(|name| focus_marked(name));
    handles.any(|handle| handle.contains_focused(window, cx))
}

/// `[data-row="3"]` is `row=3`, `[data-ask-field]` is `ask-field`, `h1` stays `h1`.
fn name_of(selector: &str) -> String {
    let selector = selector.trim();
    let inside = selector
        .strip_prefix('[')
        .and_then(|selector| selector.strip_suffix(']'));
    let Some(inside) = inside else {
        return selector.trim_start_matches('#').to_string();
    };
    let inside = inside.strip_prefix("data-").unwrap_or(inside);
    inside.replace(['"', '\''], "")
}

fn names_of(selector: &str) -> Vec<String> {
    selector.split(',').map(name_of).collect()
}

/// `[data-row]` is answered by `row` and by `row=3`.
fn answers(name: &str, asked: &[String]) -> bool {
    asked.iter().any(|asked| {
        let after = name.strip_prefix(asked.as_str());
        after.is_some_and(|after| after.is_empty() || after.starts_with('='))
    })
}

/// Waits for the next draw, as the element may only appear in it, then takes the first name that
/// answers.
fn find<T: 'static>(
    names: Vec<String>,
    read: impl Fn(&Named) -> Option<T> + 'static,
    act: impl FnOnce(T) + 'static,
) {
    spawn(async move {
        Frames::start().next().await;
        let found = NAMED.with_borrow(|named| {
            let mut known = names.iter().filter_map(|name| named.get(name.as_str()));
            known.find_map(&read)
        });
        if let Some(found) = found {
            act(found);
        }
    });
}

fn focus_marked(name: &str) -> Option<FocusHandle> {
    NAMED.with_borrow(|named| named.get(name)?.focus.as_ref()?.upgrade())
}

fn focus_named(names: Vec<String>) {
    spawn(async move {
        Frames::start().next().await;
        let mut handles = names.iter().filter_map(|name| {
            let by_mark = focus_marked(name);
            by_mark.or_else(|| focus_handle_of(name))
        });
        if let Some(handle) = handles.next() {
            focus(&handle);
        }
    });
}

fn tell_field(names: Vec<String>, act: FieldAct) {
    focus_named(names.clone());
    find(names, |named| named.field.clone(), |field| field(act));
}

/// The smallest scroll box that is drawn around a place.
fn box_around(place: Bounds<Pixels>) -> Option<ScrollContainer> {
    let window = runtime::current_window();
    let drawn = SCROLLERS.with_borrow(|known| {
        let here = known.iter().filter(|scroller| scroller.window == window);
        let boxes = here.map(|scroller| scroller.container);
        boxes.collect::<Vec<_>>()
    });
    let boxes = drawn.into_iter().filter(ScrollContainer::is_kept);
    // A line of code that only scrolls sideways is not the page.
    let boxes = boxes.filter(|scroll| scroll.max_scroll_top() > 0.0);
    let around = boxes.filter(|scroll| {
        let frame = scroll.handle().bounds();
        let starts_inside = frame.left() <= place.left();
        let ends_inside = place.right() <= frame.right();
        starts_inside && ends_inside
    });
    around.min_by_key(|scroll| {
        let height = f64::from(scroll.handle().bounds().size.height) as i64;
        let is_apart = !holds(scroll, place);
        (is_apart, height)
    })
}

/// The place is in what the box scrolls, shown or not.
fn holds(scroll: &ScrollContainer, place: Bounds<Pixels>) -> bool {
    let frame = scroll.handle().bounds();
    let hidden_above = scroll.scroll_top();
    let hidden_below = scroll.max_scroll_top() - hidden_above;
    let top = f64::from(frame.top()) - hidden_above;
    let bottom = f64::from(frame.bottom()) + hidden_below;
    let starts_inside = top <= f64::from(place.top());
    let ends_inside = f64::from(place.bottom()) <= bottom;
    starts_inside && ends_inside
}

/// Scrolls just enough to show the element.
fn reveal_named(names: Vec<String>) {
    find(
        names,
        |named| named.place,
        |place| {
            let Some(container) = box_around(place) else {
                return;
            };
            let frame = container.handle().bounds();
            let above = f64::from(place.top() - frame.top());
            let below = f64::from(place.bottom() - frame.bottom());
            let top = container.scroll_top();
            if above < 0.0 {
                container.scroll_to_top(top + above);
            } else if below > 0.0 {
                container.scroll_to_top(top + below);
            }
        },
    );
}

/// A point whose numbers were written in a script.
pub fn point_of(x: &str, y: &str) -> Point<Pixels> {
    let read = |text: &str| text.parse::<f32>().unwrap_or_default();
    gpui::point(px(read(x)), px(read(y)))
}

/// Scrolls the box around the element until the element is `gap` px under its edge.
pub fn start_on(selector: &str, gap: f64, glides: bool) {
    find(
        names_of(selector),
        |named| named.place,
        move |place| {
            let Some(container) = box_around(place) else {
                return;
            };
            let above = f64::from(place.top() - container.handle().bounds().top());
            let top = container.scroll_top() + above - gap;
            go_to(container, top.max(0.0), behavior_of(glides));
        },
    );
}

/// Scrolls the box around the first element that answers.
pub fn scroll_around_to(selector: &str, top: f64, glides: bool) {
    let Some(mark) = places_of(selector).into_iter().next() else {
        return;
    };
    if let Some(container) = box_around(mark.place) {
        go_to(container, top, behavior_of(glides));
    }
}

fn behavior_of(glides: bool) -> ScrollBehavior {
    match glides {
        true => ScrollBehavior::Smooth,
        false => ScrollBehavior::Instant,
    }
}

/// An element found by its data name.
#[derive(Clone)]
pub struct Placed {
    /// `intro` for `[data-heading="intro"]`.
    pub value: String,
    pub place: Bounds<Pixels>,
}

/// The elements that carry a data name, from top to bottom.
pub fn places_of(selector: &str) -> Vec<Placed> {
    let names = names_of(selector);
    let mut found = Vec::new();
    NAMED.with_borrow(|named| {
        for (name, named) in named.iter().filter(|(name, _)| answers(name, &names)) {
            let Some(place) = named.place else {
                continue;
            };
            let value = name.split_once('=').map_or("", |(_, value)| value);
            found.push(Placed {
                value: value.to_string(),
                place,
            });
        }
    });
    found.sort_by(|one, other| {
        let by_top = one.place.top().partial_cmp(&other.place.top());
        by_top.unwrap_or(std::cmp::Ordering::Equal)
    });
    found
}

/// Where the elements of a scroll box start in what it scrolls, how far it is scrolled, and how
/// far it can be.
pub fn reading_of(selector: &str) -> Option<(Vec<f64>, f64, f64)> {
    let marks = places_of(selector);
    let container = box_around(marks.first()?.place)?;
    let handle = container.handle();
    let frame_top = handle.bounds().top();
    let scroll_top = container.scroll_top();
    let start_of = |mark: &Placed| f64::from(mark.place.top() - frame_top) + scroll_top;
    let starts = marks.iter().map(start_of).collect();
    let longest = f64::from(handle.max_offset().y);
    Some((starts, scroll_top, longest))
}

/// The last element whose top went past `line` px under the edge of its box.
pub fn read_index(selector: &str, line: f64) -> usize {
    let Some((starts, scroll_top, _)) = reading_of(selector) else {
        return 0;
    };
    let is_passed = |start: &&f64| **start - scroll_top <= line;
    let passed = starts.iter().filter(is_passed).count();
    passed.saturating_sub(1)
}

fn press_named(names: Vec<String>) {
    find(names, |named| named.press.clone(), |press| press());
}

fn start_named(names: Vec<String>) {
    find(
        names,
        |named| named.scroll,
        |scroll| scroll.scroll_to_top(0.0),
    );
}

/// The same for a handler, which has no window at hand: how it was at the last draw.
pub fn has_focus_inside(selector: &str) -> bool {
    let names = names_of(selector);
    let focused = FOCUSED.with_borrow(Clone::clone);
    NAMED.with_borrow(|named| {
        let mut known = named.iter().filter(|(name, _)| answers(name, &names));
        known.any(|(_, named)| {
            let is_focused = focused.is_some() && named.focus == focused;
            is_focused || named.holds_focus
        })
    })
}

/// Something in the window has the focus.
pub fn has_focus() -> bool {
    FOCUSED.with_borrow(Option::is_some)
}

/// The first of `h1, [data-title]` that is drawn takes the focus.
pub fn focus_on(selector: &str) {
    focus_named(names_of(selector));
}

pub fn focus_id(id: &str) {
    focus_named(vec![id.to_string()]);
}

pub fn select_on(selector: &str) {
    tell_field(names_of(selector), FieldAct::SelectAll);
}

pub fn select_id(id: &str) {
    tell_field(vec![id.to_string()], FieldAct::SelectAll);
}

pub fn caret_at_end_on(selector: &str) {
    tell_field(names_of(selector), FieldAct::CaretAtEnd);
}

pub fn caret_at_end_id(id: &str) {
    tell_field(vec![id.to_string()], FieldAct::CaretAtEnd);
}

pub fn select_range_on(selector: &str, start: usize, end: usize) {
    tell_field(names_of(selector), FieldAct::Select(start..end));
}

pub fn select_range_id(id: &str, start: usize, end: usize) {
    tell_field(vec![id.to_string()], FieldAct::Select(start..end));
}

/// What scoped a script to its item on the web. Names are looked for in the whole window here.
pub fn mark() -> Option<String> {
    Some(String::new())
}

/// Runs `then` with the selection of a field, once the handler that asks for it is over.
pub fn with_selection_on(selector: &str, then: impl FnOnce(usize, usize) + 'static) {
    read_selection(names_of(selector), then);
}

pub fn with_selection_id(id: &str, then: impl FnOnce(usize, usize) + 'static) {
    read_selection(vec![id.to_string()], then);
}

fn read_selection(names: Vec<String>, then: impl FnOnce(usize, usize) + 'static) {
    let then = Cell::new(Some(then));
    let read = move |start, end| {
        if let Some(then) = then.take() {
            then(start, end);
        }
    };
    let act = FieldAct::Read(Rc::new(read));
    find(names, |named| named.field.clone(), |field| field(act));
}

pub fn reveal_on(selector: &str) {
    reveal_named(names_of(selector));
}

pub fn reveal_id(id: &str) {
    reveal_named(vec![id.to_string()]);
}

pub fn click_on(selector: &str) {
    press_named(names_of(selector));
}

pub fn click_id(id: &str) {
    press_named(vec![id.to_string()]);
}

pub fn scroll_to_top_on(selector: &str) {
    start_named(names_of(selector));
}

pub fn scroll_to_top_id(id: &str) {
    start_named(vec![id.to_string()]);
}

pub fn blur() {
    let Some(window) = runtime::current_window() else {
        return;
    };
    let mut app = runtime::app();
    spawn(async move {
        let _ = window.update(&mut app, |_, window, cx| window.blur(cx));
    });
}

/// A place in the window, in pixels, with the names the web gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub origin: Spot,
    pub size: Extent,
}

/// The element has not been drawn yet, or no longer is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotDrawn;

#[derive(Clone)]
struct Measured {
    focus: WeakFocusHandle,
    bounds: Bounds<Pixels>,
    content: Bounds<Pixels>,
}

thread_local! {
    static MEASURED: RefCell<Vec<Measured>> = const { RefCell::new(Vec::new()) };
    static SCROLLERS: RefCell<Vec<Scroller>> = const { RefCell::new(Vec::new()) };
}

/// A box that scrolls, and the window it was last drawn in.
struct Scroller {
    focus: WeakFocusHandle,
    container: ScrollContainer,
    window: Option<AnyWindowHandle>,
}

/// The box an element that scrolls gives to those who hold its focus.
pub(crate) fn note_scroller(focus: &FocusHandle, container: ScrollContainer) {
    let focus = focus.downgrade();
    SCROLLERS.with_borrow_mut(|known| {
        known.retain(|known| known.focus != focus && known.focus.upgrade().is_some());
        known.push(Scroller {
            focus,
            container,
            window: runtime::current_window(),
        });
    });
}

fn scroller_of(focus: &FocusHandle) -> Option<ScrollContainer> {
    let focus = focus.downgrade();
    SCROLLERS.with_borrow(|known| {
        let own = known.iter().find(|known| known.focus == focus);
        own.map(|own| own.container)
    })
}

/// The box itself when it scrolls, the one around it otherwise.
fn scroller_for(focus: &FocusHandle) -> Result<ScrollContainer, NotDrawn> {
    if let Some(own) = scroller_of(focus) {
        return Ok(own);
    }
    let place = measured(focus)?.bounds;
    box_around(place).ok_or(NotDrawn)
}

/// Called on each draw by an element that hands its focus out through `on_mounted`: where it is,
/// and how far its content goes.
pub fn measure(focus: &FocusHandle, bounds: Bounds<Pixels>, content: Bounds<Pixels>) {
    let measured = Measured {
        focus: focus.downgrade(),
        bounds,
        content,
    };
    MEASURED.with_borrow_mut(|known| {
        known.retain(|known| {
            let is_other = known.focus != measured.focus;
            is_other && known.focus.upgrade().is_some()
        });
        known.push(measured);
    });
}

fn measured(focus: &FocusHandle) -> Result<Measured, NotDrawn> {
    let focus = focus.downgrade();
    MEASURED.with_borrow(|known| {
        let found = known.iter().find(|known| known.focus == focus);
        found.cloned().ok_or(NotDrawn)
    })
}

pub fn rect_of(focus: &FocusHandle) -> Result<Rect, NotDrawn> {
    let bounds = measured(focus)?.bounds;
    Ok(Rect {
        origin: Spot {
            x: bounds.origin.x.into(),
            y: bounds.origin.y.into(),
        },
        size: extent(bounds),
    })
}

pub fn scroll_size_of(focus: &FocusHandle) -> Result<Extent, NotDrawn> {
    let content = measured(focus)?.content;
    Ok(extent(content))
}

/// How far a box is scrolled, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PixelsVector2D {
    pub x: f64,
    pub y: f64,
}

impl PixelsVector2D {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollBehavior {
    Instant,
    Smooth,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollLogicalPosition {
    Start,
    Center,
    End,
    Nearest,
}

/// Where an element is wanted in the box that scrolls around it. Boxes scroll down only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollToOptions {
    pub behavior: ScrollBehavior,
    pub vertical: ScrollLogicalPosition,
    pub horizontal: ScrollLogicalPosition,
}

pub fn scroll_offset_of(focus: &FocusHandle) -> Result<PixelsVector2D, NotDrawn> {
    let container = scroller_for(focus)?;
    Ok(PixelsVector2D {
        x: container.scroll_left(),
        y: container.scroll_top(),
    })
}

fn go_to(container: ScrollContainer, top: f64, behavior: ScrollBehavior) {
    match behavior {
        ScrollBehavior::Instant => container.scroll_to_top(top),
        ScrollBehavior::Smooth => container.glide_to_top(top),
    }
}

/// Scrolls the box itself.
pub fn scroll_node(
    focus: &FocusHandle,
    to: PixelsVector2D,
    behavior: ScrollBehavior,
) -> Result<(), NotDrawn> {
    let container = scroller_for(focus)?;
    go_to(container, to.y, behavior);
    Ok(())
}

/// Scrolls the box around the element until the element is where it is wanted.
pub fn reveal_node(focus: &FocusHandle, options: ScrollToOptions) -> Result<(), NotDrawn> {
    let place = measured(focus)?.bounds;
    let container = box_around(place).ok_or(NotDrawn)?;
    let frame = container.handle().bounds();
    let above = f64::from(place.top() - frame.top());
    let below = f64::from(place.bottom() - frame.bottom());
    let is_above = above < 0.0;
    let is_below = below > 0.0;
    let moved = match options.vertical {
        ScrollLogicalPosition::Start => above,
        ScrollLogicalPosition::End => below,
        ScrollLogicalPosition::Center => (above + below) / 2.0,
        ScrollLogicalPosition::Nearest if is_above => above,
        ScrollLogicalPosition::Nearest if is_below => below,
        ScrollLogicalPosition::Nearest => return Ok(()),
    };
    go_to(container, container.scroll_top() + moved, options.behavior);
    Ok(())
}

fn extent(bounds: Bounds<Pixels>) -> Extent {
    Extent {
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

/// Gives the focus to an element, or takes it away.
pub fn set_focus(handle: &FocusHandle, takes: bool) {
    match takes {
        true => focus(handle),
        false => blur(),
    }
}

thread_local! {
    static IS_BY_KEYBOARD: Cell<bool> = const { Cell::new(false) };
    static FOCUSED: RefCell<Option<WeakFocusHandle>> = const { RefCell::new(None) };
}

/// Called on each draw by the elements of `html`.
pub fn note_input(window: &Window, cx: &App) {
    IS_BY_KEYBOARD.set(window.last_input_was_keyboard());
    let focused = window.focused(cx);
    FOCUSED.set(focused.map(|focused| focused.downgrade()));
}

/// Whether the focus was last moved with the keyboard.
pub fn is_focus_visible() -> bool {
    IS_BY_KEYBOARD.get()
}

/// Asks where to save a text, then writes it.
/// Saves what an address points at: a text held by the address itself, or a file of the machine.
pub fn save(file_name: impl Into<String>, address: &str) {
    let held = address
        .strip_prefix("data:")
        .and_then(|rest| rest.split_once(','));
    if let Some((_, text)) = held {
        download(file_name, decoded(text));
        return;
    }
    if let Ok(text) = std::fs::read(address) {
        download(file_name, text);
    }
}

/// `%20` is a space.
fn decoded(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut made = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let code = text.get(at + 1..at + 3).filter(|_| bytes[at] == b'%');
        let byte = code.and_then(|code| u8::from_str_radix(code, 16).ok());
        made.push(byte.unwrap_or(bytes[at]));
        at += if byte.is_some() { 3 } else { 1 };
    }
    made
}

pub fn download(file_name: impl Into<String>, text: impl Into<Vec<u8>>) {
    let app = runtime::app();
    let file_name = file_name.into();
    let text = text.into();
    let saving = async move {
        let folder = std::env::home_dir().unwrap_or_default();
        let asked = app.update(|cx| cx.prompt_for_new_path(&folder, Some(&file_name)));
        let Ok(Ok(Some(path))) = asked.await else {
            return;
        };
        let _ = std::fs::write(path, text);
    };
    spawn(saving);
}

/// The text field that has the focus is selected.
pub fn select_active() {
    tell_active(FieldAct::SelectAll);
}

pub fn caret_at_end_of_active() {
    tell_active(FieldAct::CaretAtEnd);
}

fn tell_active(act: FieldAct) {
    let Some(window) = runtime::current_window() else {
        return;
    };
    spawn(async move {
        Frames::start().next().await;
        let mut app = runtime::app();
        let fields = NAMED.with_borrow(|named| {
            let known = named.values().filter_map(|named| {
                let focus = named.focus.as_ref()?.upgrade()?;
                Some((focus, named.field.clone()?))
            });
            known.collect::<Vec<_>>()
        });
        let active = window.update(&mut app, |_, window, _| {
            let mut fields = fields.into_iter();
            fields.find(|(focus, _)| focus.is_focused(window))
        });
        if let Ok(Some((_, field))) = active {
            field(act);
        }
    });
}

/// Moves the focus by `step` controls, as Tab does.
pub fn step_focus(step: i64) {
    let Some(window) = runtime::current_window() else {
        return;
    };
    let mut app = runtime::app();
    let moving = async move {
        let _ = window.update(&mut app, |_, window, cx| {
            for _ in 0..step.abs() {
                match step > 0 {
                    true => window.focus_next(cx),
                    false => window.focus_prev(cx),
                }
            }
        });
    };
    spawn(moving);
}

/// Opens an address in the browser of the machine.
pub fn open(address: &str) {
    let address = address.to_string();
    spawn(async move { runtime::app().update(|cx| cx.open_url(&address)) });
}

/// Moves the focus by `step` among the elements that carry this name, and stops at both ends.
pub fn step_among(selector: &str, step: i64) {
    let names = names_of(selector);
    let mut group = NAMED.with_borrow(|named| {
        let known = named.iter().filter(|(name, _)| answers(name, &names));
        let ranked = known.flat_map(|(_, named)| named.group.iter().cloned());
        ranked.collect::<Vec<_>>()
    });
    group.sort_by_key(|(rank, _)| *rank);
    let handles = group.iter().filter_map(|(_, handle)| handle.upgrade());
    let group: Vec<FocusHandle> = handles.collect();
    in_window(move |window, cx| {
        let current = group
            .iter()
            .position(|handle| handle.contains_focused(window, cx));
        let Some(current) = current else {
            return;
        };
        let last = group.len() as i64 - 1;
        let next = (current as i64 + step).clamp(0, last);
        group[next as usize].focus(window, cx);
    });
}

/// Once what leaves is gone, a focus that went with it moves to the first landing that is drawn.
pub fn keep_focus(landings: Vec<String>) {
    const LEAVE_MS: u64 = 250;
    let names: Vec<String> = landings
        .iter()
        .flat_map(|landing| names_of(landing))
        .collect();
    spawn(async move {
        wait_ms(LEAVE_MS).await;
        in_window(move |window, cx| {
            let is_kept = window.focused(cx).is_some();
            if is_kept {
                return;
            }
            let mut known = names.iter().filter_map(|name| focus_marked(name));
            if let Some(landing) = known.next() {
                landing.focus(window, cx);
            }
        });
    });
}

fn in_window(work: impl FnOnce(&mut Window, &mut App) + 'static) {
    let Some(window) = runtime::current_window() else {
        return;
    };
    let mut app = runtime::app();
    spawn(async move {
        let _ = window.update(&mut app, |_, window, cx| work(window, cx));
    });
}

pub fn window_width() -> f64 {
    let app = runtime::app();
    let width = runtime::current_window().and_then(|window| {
        let read = window.update(&mut app.clone(), |_, window, _| {
            window.viewport_size().width
        });
        read.ok()
    });
    width.map(f64::from).unwrap_or_default()
}

/// Where the named element was last drawn.
pub fn place_of(selector: &str) -> Option<Bounds<Pixels>> {
    let names = names_of(selector);
    NAMED.with_borrow(|named| {
        let mut known = names.iter().filter_map(|name| named.get(name.as_str()));
        known.find_map(|named| named.place)
    })
}

/// Shows the end of a scroll box.
pub fn scroll_to_end_on(selector: &str, glides: bool) {
    let behavior = behavior_of(glides);
    find(
        names_of(selector),
        |named| named.scroll,
        move |container| {
            let bottom = container.handle().max_offset().y;
            go_to(container, bottom.into(), behavior);
        },
    );
}

/// Opens a text in the program of the machine that shows and prints texts.
pub fn print(text: &str) {
    let path = std::env::temp_dir().join("ndekoui-print.txt");
    let is_written = std::fs::write(&path, text).is_ok();
    if is_written {
        in_window(move |_, cx| cx.open_with_system(&path));
    }
}

/// What was copied last, as a paste would take it: a text, an image or files.
pub fn clipboard() -> Option<ClipboardItem> {
    runtime::app().update(|cx| cx.read_from_clipboard())
}

/// Takes what is pasted in the field with this id, which then does not receive it.
pub fn pastes_in(id: &str, on_paste: impl Fn(String) + 'static) -> Subscription {
    let id = id.to_string();
    page_keys(move |pressed| {
        let is_paste = pressed.has_command() && pressed.is_letter("v");
        if !is_paste || !has_focus_inside(&id) {
            return false;
        }
        let Some(text) = clipboard().and_then(|item| item.text()) else {
            return false;
        };
        on_paste(text);
        true
    })
}

/// Where a part of the text of a field is drawn, one box per line. The range counts bytes.
pub fn text_boxes_on(selector: &str, range: Range<usize>, cx: &App) -> Vec<Bounds<Pixels>> {
    let name = name_of(selector);
    let boxes = NAMED.with_borrow(|named| named.get(name.as_str())?.text_boxes.clone());
    boxes.map(|boxes| boxes(range, cx)).unwrap_or_default()
}

/// A part of the text of a field, in bytes, coloured under its letters.
#[derive(Clone, Debug, PartialEq)]
pub struct TextTint {
    pub range: Range<usize>,
    pub color: Hsla,
    pub radius: Pixels,
    /// How much of it is coloured, from its start: 1 for all of it.
    pub share: f32,
}

/// The colours under the text of a field. It has the box of the field, and comes before it.
pub fn tint_text(selector: impl Into<String>, tints: Vec<TextTint>) -> impl IntoElement {
    let selector = selector.into();
    let paint = move |frame: Bounds<Pixels>, (), window: &mut Window, cx: &mut App| {
        let mask = ContentMask { bounds: frame };
        window.with_content_mask(Some(mask), |window| {
            for tint in tints {
                let boxes = text_boxes_on(&selector, tint.range, cx);
                paint_tint(&boxes, tint.color, tint.radius, tint.share, window);
            }
        });
    };
    canvas(|_, _, _| (), paint).absolute().inset(px(0.0))
}

fn paint_tint(
    boxes: &[Bounds<Pixels>],
    color: Hsla,
    radius: Pixels,
    share: f32,
    window: &mut Window,
) {
    let widths = boxes.iter().map(|line| line.size.width);
    let whole = widths.fold(px(0.0), |sum, width| sum + width);
    let mut left = whole * share;
    for line in boxes {
        let mut shown = *line;
        shown.size.width = line.size.width.min(left);
        left -= shown.size.width;
        let is_empty = shown.size.width <= px(0.0);
        if is_empty {
            return;
        }
        window.paint_quad(fill(shown, color).corner_radii(radius));
    }
}

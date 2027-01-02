use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, Context, Entity, TestAppContext, VisualTestContext, Window, div, point, px,
};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::state::{
    Signal, provide, use_context, use_drop, use_effect, use_memo, use_signal,
};

type Log = Rc<RefCell<Vec<String>>>;
type Content = Rc<dyn Fn() -> AnyElement>;

struct Page {
    content: Content,
}

impl Render for Page {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let content = (self.content)();
        div().size_full().child(content)
    }
}

fn open(
    cx: &mut TestAppContext,
    content: impl Fn() -> AnyElement + 'static,
) -> (Entity<Page>, &mut VisualTestContext) {
    let content = Rc::new(content);
    let (page, cx) = cx.add_window_view(|_, _| Page { content });
    cx.run_until_parked();
    (page, cx)
}

fn redraw(page: &Entity<Page>, cx: &mut VisualTestContext) {
    page.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn last(log: &Log) -> String {
    log.borrow().last().cloned().unwrap_or_default()
}

struct Counter {
    key: Key,
    name: &'static str,
    log: Log,
    handle: Rc<Cell<Option<Signal<u32>>>>,
}

component!(Counter);

impl Counter {
    #[track_caller]
    fn new(name: &'static str, log: &Log) -> Self {
        Self {
            key: Key::here(),
            name,
            log: log.clone(),
            handle: Rc::default(),
        }
    }

    fn handle(mut self, handle: &Rc<Cell<Option<Signal<u32>>>>) -> Self {
        self.handle = handle.clone();
        self
    }
}

impl RenderOnce for Counter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = use_signal(window, cx, || 0);
        self.handle.set(Some(count));
        let line = format!("{} {}", self.name, count());
        self.log.borrow_mut().push(line);
        div()
            .id("press")
            .size(px(40.0))
            .on_click(move |_, _, _| count.set(count() + 1))
    }
}

#[gpui::test]
fn a_click_redraws_with_the_new_value(cx: &mut TestAppContext) {
    let log = Log::default();
    let shown = log.clone();
    let (_, cx) = open(cx, move || Counter::new("a", &shown).into_any_element());
    assert_eq!(last(&log), "a 0");

    let place = point(px(10.0), px(10.0));
    cx.simulate_click(place, Default::default());
    cx.run_until_parked();
    assert_eq!(last(&log), "a 1");

    cx.simulate_click(place, Default::default());
    cx.run_until_parked();
    assert_eq!(last(&log), "a 2");
}

#[gpui::test]
fn a_write_from_outside_a_handler_is_not_lost(cx: &mut TestAppContext) {
    let log = Log::default();
    let handle = Rc::new(Cell::new(None));
    let shown = log.clone();
    let given = handle.clone();
    let (_, cx) = open(cx, move || {
        Counter::new("a", &shown).handle(&given).into_any_element()
    });
    let count: Signal<u32> = handle.get().expect("a drawn counter");
    count.set(7);
    cx.run_until_parked();
    assert_eq!(last(&log), "a 7");
}

#[gpui::test]
fn keyed_rows_keep_their_state_when_they_move(cx: &mut TestAppContext) {
    let log = Log::default();
    let handle = Rc::new(Cell::new(None));
    let order = Rc::new(RefCell::new(vec!["x", "y"]));
    let shown = log.clone();
    let given = handle.clone();
    let rows = order.clone();
    let (page, cx) = open(cx, move || {
        let mut list = div();
        for name in rows.borrow().iter().copied() {
            let mut row = Counter::new(name, &shown).key(name);
            if name == "x" {
                row = row.handle(&given);
            }
            list = list.child(row);
        }
        list.into_any_element()
    });
    let count: Signal<u32> = handle.get().expect("a drawn row");
    count.set(3);
    cx.run_until_parked();

    log.borrow_mut().clear();
    order.borrow_mut().reverse();
    redraw(&page, cx);
    assert_eq!(*log.borrow(), ["y 0", "x 3"]);
}

struct Watcher {
    key: Key,
    log: Log,
    handle: Rc<Cell<Option<Signal<u32>>>>,
}

component!(Watcher);

impl Watcher {
    #[track_caller]
    fn new(log: &Log, handle: &Rc<Cell<Option<Signal<u32>>>>) -> Self {
        Self {
            key: Key::here(),
            log: log.clone(),
            handle: handle.clone(),
        }
    }
}

impl RenderOnce for Watcher {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = use_signal(window, cx, || 0);
        self.handle.set(Some(count));
        let half = use_memo(window, cx, move || count() / 2);
        let log = self.log.clone();
        use_effect(window, cx, move || {
            log.borrow_mut().push(format!("half {}", half()));
        });
        let log = self.log.clone();
        use_drop(window, cx, move || {
            log.borrow_mut().push("dropped".to_string())
        });
        div()
    }
}

#[gpui::test]
fn an_effect_on_a_memo_runs_only_when_the_memo_changes(cx: &mut TestAppContext) {
    let log = Log::default();
    let handle = Rc::new(Cell::new(None));
    let shown = log.clone();
    let given = handle.clone();
    let (_, cx) = open(cx, move || Watcher::new(&shown, &given).into_any_element());
    assert_eq!(*log.borrow(), ["half 0"]);

    let count: Signal<u32> = handle.get().expect("a drawn watcher");
    count.set(1);
    cx.run_until_parked();
    assert_eq!(*log.borrow(), ["half 0"]);

    count.set(2);
    cx.run_until_parked();
    assert_eq!(*log.borrow(), ["half 0", "half 1"]);
}

#[gpui::test]
fn what_is_no_longer_drawn_is_dropped_once(cx: &mut TestAppContext) {
    let log = Log::default();
    let handle = Rc::new(Cell::new(None));
    let is_shown = Rc::new(Cell::new(true));
    let shown = log.clone();
    let switch = is_shown.clone();
    let (page, cx) = open(cx, move || {
        if !switch.get() {
            return div().into_any_element();
        }
        Watcher::new(&shown, &handle).into_any_element()
    });
    redraw(&page, cx);
    assert_eq!(*log.borrow(), ["half 0"]);

    is_shown.set(false);
    redraw(&page, cx);
    redraw(&page, cx);
    assert_eq!(*log.borrow(), ["half 0", "dropped"]);
}

struct Reader {
    key: Key,
    log: Log,
}

component!(Reader);

impl RenderOnce for Reader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let word: &'static str = use_context(window, cx);
        self.log.borrow_mut().push(word.to_string());
        div()
    }
}

#[gpui::test]
fn a_provided_value_reaches_the_children_and_nobody_else(cx: &mut TestAppContext) {
    let log = Log::default();
    let shown = log.clone();
    open(cx, move || {
        let reader = || Reader {
            key: Key::here(),
            log: shown.clone(),
        };
        let inner = provide("inner", div().child(reader()));
        let page = div().child(inner).child(reader());
        provide("outer", page).into_any_element()
    });
    assert_eq!(*log.borrow(), ["inner", "outer"]);
}

struct Later {
    key: Key,
    log: Log,
}

component!(Later);

impl RenderOnce for Later {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_late = use_signal(window, cx, || false);
        self.log.borrow_mut().push(format!("late {}", is_late()));
        use_effect(window, cx, move || {
            start_timeout(move || is_late.set(true), 500);
        });
        div()
    }
}

#[gpui::test]
fn a_timeout_writes_then_redraws(cx: &mut TestAppContext) {
    let log = Log::default();
    let shown = log.clone();
    let (_, cx) = open(cx, move || {
        let later = Later {
            key: Key::here(),
            log: shown.clone(),
        };
        later.into_any_element()
    });
    assert_eq!(last(&log), "late false");
    cx.executor().advance_clock(Duration::from_millis(499));
    cx.run_until_parked();
    assert_eq!(last(&log), "late false");
    cx.executor().advance_clock(Duration::from_millis(2));
    cx.run_until_parked();
    assert_eq!(last(&log), "late true");
}

#[gpui::test]
fn a_component_removed_while_its_timeout_waits_does_no_harm(cx: &mut TestAppContext) {
    let log = Log::default();
    let is_shown = Rc::new(Cell::new(true));
    let shown = log.clone();
    let switch = is_shown.clone();
    let (page, cx) = open(cx, move || {
        if !switch.get() {
            return div().into_any_element();
        }
        let later = Later {
            key: Key::here(),
            log: shown.clone(),
        };
        later.into_any_element()
    });
    is_shown.set(false);
    redraw(&page, cx);
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
    assert_eq!(last(&log), "late false");
}

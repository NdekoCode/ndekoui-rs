use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Weak;
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, AsyncApp, ElementId, EntityId, ForegroundExecutor, GlobalElementId,
    Window,
};

use super::owner::Owner;
use super::reactive::Effect;
use super::slot::Redraw;
use super::task;
use crate::theme::measure_dot;
use crate::time::now_ms;

/// A value written on every draw asks for another draw each time. After this many in a row the
/// view waits for something else to redraw it.
const MOST_DRAWS_IN_A_ROW: u32 = 120;

const CALM_MS: f64 = 1000.0;

const NO_APP: &str = "ndekoui_gpui needs a component to be drawn before this call";

/// `None` stands for every window.
type Target = Option<EntityId>;

#[derive(Clone, Copy, Default)]
struct DrawWrites {
    draw: u64,
    count: u32,
    at_ms: f64,
}

thread_local! {
    static APP: RefCell<Option<AsyncApp>> = const { RefCell::new(None) };
    static LAST_WINDOW: Cell<Option<AnyWindowHandle>> = const { Cell::new(None) };
    static IS_DRAWING: Cell<bool> = const { Cell::new(false) };
    static DRAW: Cell<u64> = const { Cell::new(0) };
    static IS_FLUSH_PLANNED: Cell<bool> = const { Cell::new(false) };
    static DIRTY: RefCell<HashSet<Target>> = RefCell::new(HashSet::new());
    static DRAW_WRITES: RefCell<HashMap<Target, DrawWrites>> = RefCell::new(HashMap::new());
    static EFFECTS: RefCell<Vec<Weak<Effect>>> = const { RefCell::new(Vec::new()) };
    static PLACES: RefCell<HashMap<GlobalElementId, u64>> = RefCell::new(HashMap::new());
}

pub(crate) fn keep_app(cx: &App) {
    let app = cx.to_async();
    APP.set(Some(app));
}

pub(crate) fn app() -> AsyncApp {
    let app = APP.with_borrow(Clone::clone);
    app.expect(NO_APP)
}

pub(crate) fn executor() -> ForegroundExecutor {
    app().foreground_executor().clone()
}

pub(crate) async fn wait(delay: Duration) {
    let timer = app().background_executor().timer(delay);
    timer.await;
}

/// The window of the running component, or the last one drawn.
pub(crate) fn current_window() -> Option<AnyWindowHandle> {
    let owner = Owner::current();
    let owned = owner.map(|owner| owner.window());
    owned.or_else(|| LAST_WINDOW.get())
}

pub(crate) fn draw_number() -> u64 {
    DRAW.get()
}

/// Every hook and component calls this. The first call of a draw plans the work that follows it.
pub(crate) fn begin_draw(window: &Window, cx: &mut App) {
    measure_dot(window);
    let was_drawing = IS_DRAWING.replace(true);
    if was_drawing {
        return;
    }
    let draw = DRAW.get() + 1;
    DRAW.set(draw);
    let window = window.window_handle();
    LAST_WINDOW.set(Some(window));
    PLACES.with_borrow_mut(HashMap::clear);
    cx.defer(end_draw);
}

fn end_draw(cx: &mut App) {
    IS_DRAWING.set(false);
    task::free_retired();
    IS_FLUSH_PLANNED.set(true);
    run_effects();
    flush(cx);
}

/// Tells apart the components made by the same line under the same parent, by their order.
pub(crate) fn place_of(id: ElementId, window: &mut Window) -> ElementId {
    let index = window.with_global_id(id.clone(), |path, _| {
        PLACES.with_borrow_mut(|places| {
            let count = places.entry(path.clone()).or_insert(0);
            let index = *count;
            *count += 1;
            index
        })
    });
    let is_alone = index == 0;
    if is_alone {
        return id;
    }
    let order = index.to_string();
    ElementId::NamedChild(id.into(), order.into())
}

pub(crate) fn queue_effect(effect: Weak<Effect>) {
    EFFECTS.with_borrow_mut(|effects| effects.push(effect));
}

/// An effect queued by another one waits for the next draw.
fn run_effects() {
    let queued = EFFECTS.take();
    for effect in queued {
        if let Some(effect) = effect.upgrade() {
            effect.run();
        }
    }
}

/// A hidden window is not drawn, so its effects do not wait for a draw.
fn run_hidden_effects(cx: &mut App) {
    let queued = EFFECTS.take();
    for queued_effect in queued {
        let Some(effect) = queued_effect.upgrade() else {
            continue;
        };
        let is_hidden = effect.window().is_some_and(|window| is_hidden(window, cx));
        if is_hidden {
            effect.run();
        } else {
            queue_effect(queued_effect);
        }
    }
}

fn is_hidden(window: AnyWindowHandle, cx: &mut App) -> bool {
    let is_visible = window.update(cx, |_, window, _| window.is_visible());
    is_visible.is_ok_and(|is_visible| !is_visible)
}

pub(crate) fn ask_redraw(redraw: Redraw) {
    let target = match redraw {
        Redraw::Nothing => return,
        Redraw::View(view) => Some(view),
        Redraw::Everything => None,
    };
    let is_drawing = IS_DRAWING.get();
    let is_refused = is_drawing && !may_draw_again(target);
    if is_refused {
        return;
    }
    DIRTY.with_borrow_mut(|dirty| dirty.insert(target));
    if !is_drawing {
        plan_flush();
    }
}

fn may_draw_again(target: Target) -> bool {
    let draw = DRAW.get();
    let now = now_ms();
    DRAW_WRITES.with_borrow_mut(|known| {
        let writes = known.entry(target).or_default();
        let is_counted = writes.draw == draw;
        if !is_counted {
            let is_calm = now - writes.at_ms > CALM_MS;
            if is_calm {
                writes.count = 0;
            }
            writes.count += 1;
            writes.draw = draw;
            writes.at_ms = now;
        }
        writes.count <= MOST_DRAWS_IN_A_ROW
    })
}

/// The application is borrowed while a handler runs, so the views are told a moment later.
fn plan_flush() {
    let was_planned = IS_FLUSH_PLANNED.replace(true);
    if was_planned {
        return;
    }
    let Some(app) = APP.with_borrow(Clone::clone) else {
        IS_FLUSH_PLANNED.set(false);
        return;
    };
    let executor = app.foreground_executor().clone();
    let flushing = async move {
        app.update(flush);
    };
    executor.spawn(flushing).detach();
}

fn flush(cx: &mut App) {
    IS_FLUSH_PLANNED.set(false);
    let dirty = DIRTY.take();
    for target in dirty {
        match target {
            Some(view) => cx.notify(view),
            None => cx.refresh_windows(),
        }
    }
    run_hidden_effects(cx);
}

//! How many cells it takes to cover an element, counted again when its
//! box changes.

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{HtmlElement, ResizeObserver};

/// How many cells it takes to cover a box.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cells {
    pub columns: f64,
    pub rows: f64,
}

fn cells_of(element: &HtmlElement, cell: f64) -> Cells {
    let side = cell.max(1.0);
    let across = f64::from(element.client_width()) / side;
    let down = f64::from(element.client_height()) / side;
    let columns = across.ceil();
    let rows = down.ceil();
    Cells { columns, rows }
}

/// Counts the cells of a box again each time it changes size. Dropping it
/// stops watching.
struct CellWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl CellWatch {
    fn start(element: HtmlElement, cell: f64, cells: RwSignal<Cells>) -> Option<Self> {
        let measured = element.clone();
        let on_resize = Closure::<dyn Fn()>::new(move || {
            let next = cells_of(&measured, cell);
            let current = cells.try_get_untracked();
            let is_same = current == Some(next);
            if is_same {
                return;
            }
            cells.try_set(next);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&element);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for CellWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// How many cells of `cell` pixels it take to cover the element `host`
/// holds, counted again when its box changes. Both counts are 0 until the
/// box has been measured, as on the server, and the signal only changes
/// when a count does.
pub fn use_cells(host: NodeRef<Div>, cell: Signal<f64>) -> Signal<Cells> {
    let cells = RwSignal::new(Cells::default());
    let watch = StoredValue::new_local(None::<CellWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let side = cell.get();
        let Some(element) = host.get() else {
            return;
        };
        let element: HtmlElement = element.into();
        let started = CellWatch::start(element, side, cells);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    cells.into()
}

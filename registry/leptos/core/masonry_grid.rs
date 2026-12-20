use std::collections::HashSet;
use std::sync::Arc;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{
    Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};
use ndekoui_leptos::motion::{BothNodes, CubicBezier, Transition, use_measured_size};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const DEFAULT_COLUMN_WIDTH: f64 = 220.0;

const DEFAULT_MAX_COLUMNS: usize = 4;

const DEFAULT_GAP: f64 = 16.0;

const REVEAL_MARGIN: &str = "0px 0px -8% 0px";

const REVEAL: Transition = Transition::tween(0.32, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// How much later each column reveals its items than the one before, in
/// milliseconds.
const COLUMN_STAGGER_MS: usize = 40;

const CELL_SELECTOR: &str = "[data-masonry-cell]";

const CELL_INDEX: &str = "data-masonry-cell";

/// The places of the items in each column.
type Columns = Vec<Vec<usize>>;

/// How the grid places its items.
#[allow(dead_code, reason = "an app uses only some of the layouts")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MasonryGridLayout {
    /// CSS columns: the items read down each column.
    #[default]
    Columns,
    /// Each item goes to the shortest column, so the order reads across.
    Balanced,
}

/// An item of the grid: its key and its view, as a keyed child in React.
#[derive(Clone)]
pub struct MasonryGridItem {
    key: String,
    view: Arc<dyn Fn() -> AnyView + Send + Sync>,
}

impl MasonryGridItem {
    /// An item known by `key`. Its view runs again when a balanced grid
    /// moves the item to another column.
    pub fn new<V>(key: impl Into<String>, view: impl Fn() -> V + Send + Sync + 'static) -> Self
    where
        V: IntoView + 'static,
    {
        Self {
            key: key.into(),
            view: Arc::new(move || view().into_any()),
        }
    }
}

/// What the cells need of their grid.
#[derive(Clone, Copy)]
struct MasonryState {
    items: Signal<Vec<MasonryGridItem>>,
    columns: RwSignal<Option<Columns>>,
    gap: Signal<f64>,
    reveal_on_view: Signal<bool>,
    /// The items that have come into view: a cell drawn again in another
    /// column does not enter twice.
    seen_keys: StoredValue<HashSet<String>>,
}

fn column_count_of(width: f64, column_width: f64, gap: f64, max_columns: usize) -> usize {
    let room = width + gap;
    let track = column_width + gap;
    let fitting = room / track;
    let whole = fitting.floor();
    let at_least_one = whole.max(1.0);
    max_columns.min(at_least_one as usize)
}

fn index_of_shortest(totals: &[i32]) -> usize {
    let mut shortest = 0;
    for (index, total) in totals.iter().enumerate() {
        if *total < totals[shortest] {
            shortest = index;
        }
    }
    shortest
}

/// Places each item, in reading order, at the bottom of the shortest
/// column.
fn balanced_columns_of(heights: &[i32], column_count: usize) -> Columns {
    let mut columns: Columns = vec![Vec::new(); column_count];
    let mut totals = vec![0; column_count];
    for (index, height) in heights.iter().enumerate() {
        let shortest = index_of_shortest(&totals);
        columns[shortest].push(index);
        totals[shortest] += height;
    }
    columns
}

fn round_robin_columns_of(cell_count: usize, column_count: usize) -> Columns {
    let mut columns: Columns = vec![Vec::new(); column_count];
    for index in 0..cell_count {
        let column_index = index % column_count;
        columns[column_index].push(index);
    }
    columns
}

fn placed_count_of(columns: &Columns) -> usize {
    columns.iter().map(Vec::len).sum()
}

fn fits_layout(columns: Option<&Columns>, column_count: usize, cell_count: usize) -> bool {
    let Some(columns) = columns else {
        return false;
    };
    let has_same_column_count = columns.len() == column_count;
    let places_every_cell = placed_count_of(columns) == cell_count;
    has_same_column_count && places_every_cell
}

fn cell_index_of(cell: &Element) -> Option<usize> {
    let written = cell.get_attribute(CELL_INDEX)?;
    written.parse().ok()
}

fn measured_heights_of(container: &HtmlElement, count: usize) -> Vec<i32> {
    let mut heights = vec![0; count];
    let Ok(cells) = container.query_selector_all(CELL_SELECTOR) else {
        return heights;
    };
    for position in 0..cells.length() {
        let Some(node) = cells.item(position) else {
            continue;
        };
        let cell: HtmlElement = node.unchecked_into();
        let Some(index) = cell_index_of(&cell) else {
            continue;
        };
        if let Some(height) = heights.get_mut(index) {
            *height = cell.offset_height();
        }
    }
    heights
}

/// A length the browser computed, such as `12px`.
fn pixels_of(computed: &str) -> f64 {
    let number = computed.trim_end_matches("px");
    number.parse().unwrap_or(0.0)
}

fn content_width_of(container: &HtmlElement) -> f64 {
    let width = f64::from(container.client_width());
    let Ok(Some(style)) = window().get_computed_style(container) else {
        return width;
    };
    let left = style.get_property_value("padding-left");
    let right = style.get_property_value("padding-right");
    let padding_left = pixels_of(&left.unwrap_or_default());
    let padding_right = pixels_of(&right.unwrap_or_default());
    width - padding_left - padding_right
}

fn cells_in(state: MasonryState, column_index: usize) -> Vec<MasonryGridItem> {
    let places = state.columns.with(|columns| {
        let columns = columns.as_ref()?;
        columns.get(column_index).cloned()
    });
    let places = places.unwrap_or_default();
    state.items.with(|items| {
        let mut cells = Vec::new();
        for place in places {
            if let Some(item) = items.get(place) {
                cells.push(item.clone());
            }
        }
        cells
    })
}

/// Items of any height packed in columns: with CSS columns, or balanced so
/// the order reads across. With `reveal_on_view`, each item fades and rises
/// once, when it first comes into view.
#[component]
pub fn MasonryGrid(
    /// The items, each with a key.
    #[prop(into)]
    items: Signal<Vec<MasonryGridItem>>,
    /// Classes of the grid.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// CSS columns read down each column; balanced keeps the order across
    /// the columns.
    #[prop(into, optional)]
    layout: Signal<MasonryGridLayout>,
    /// The narrowest a column may get, in pixels. It sets how many columns
    /// fit.
    #[prop(into, default = Signal::stored(DEFAULT_COLUMN_WIDTH))]
    column_width: Signal<f64>,
    /// The most columns, however wide the grid.
    #[prop(into, default = Signal::stored(DEFAULT_MAX_COLUMNS))]
    max_columns: Signal<usize>,
    /// The space between columns and between items, in pixels.
    #[prop(into, default = Signal::stored(DEFAULT_GAP))]
    gap: Signal<f64>,
    /// Each item fades and rises 12px in 320ms, once, when it first comes
    /// into view.
    #[prop(into, optional)]
    reveal_on_view: Signal<bool>,
) -> impl IntoView {
    let container = NodeRef::<Div>::new();
    let measured = use_measured_size();
    let columns = RwSignal::new(None::<Columns>);
    let column_count = RwSignal::new(0_usize);
    let state = MasonryState {
        items,
        columns,
        gap,
        reveal_on_view,
        seen_keys: StoredValue::new(HashSet::new()),
    };
    let is_balanced = Memo::new(move |_| layout.get() == MasonryGridLayout::Balanced);
    let fitting_count = move |container: &HtmlElement| {
        let width = content_width_of(container);
        column_count_of(
            width,
            column_width.get_untracked(),
            gap.get_untracked(),
            max_columns.get_untracked(),
        )
    };
    // Follows the width of the grid.
    Effect::new(move |_| {
        let has_size = measured.size().is_some();
        let follows_width = is_balanced.get() && has_size;
        if !follows_width {
            return;
        }
        let Some(container) = container.get() else {
            return;
        };
        let count = fitting_count(&container);
        if count != column_count.get_untracked() {
            column_count.set(count);
        }
    });
    let place_cells = move || {
        let Some(container) = container.try_get_untracked().flatten() else {
            return;
        };
        let count = fitting_count(&container);
        if count != column_count.get_untracked() {
            column_count.set(count);
            return;
        }
        let cell_count = items.with_untracked(Vec::len);
        let current = columns.get_untracked();
        let has_fitting_columns = fits_layout(current.as_ref(), count, cell_count);
        if !has_fitting_columns {
            let spread = round_robin_columns_of(cell_count, count);
            columns.set(Some(spread));
            return;
        }
        let heights = measured_heights_of(&container, cell_count);
        let next = balanced_columns_of(&heights, count);
        let is_same = current.as_ref() == Some(&next);
        if !is_same {
            columns.set(Some(next));
        }
    };
    // Spreads the items, measures them, then places each in the shortest
    // column. A microtask lets the page take the change first, and still
    // comes before it paints.
    Effect::new(move |_| {
        column_count.track();
        columns.track();
        items.track();
        column_width.track();
        gap.track();
        max_columns.track();
        if is_balanced.get() {
            queue_microtask(place_cells);
        }
    });

    let shows_balanced = Memo::new(move |_| {
        let has_columns = columns.with(Option::is_some);
        is_balanced.get() && has_columns
    });
    let grid_class = move || {
        let caller_class = class.get();
        if !shows_balanced.get() {
            return caller_class;
        }
        let caller_class = caller_class.unwrap_or_default();
        Some(cn(&["flex items-start", &caller_class]))
    };
    let grid_style = move || {
        let gap = gap.get();
        if shows_balanced.get() {
            return format!("column-gap:{gap}px");
        }
        let column_width = column_width.get();
        let max_columns = max_columns.get();
        format!("column-width:{column_width}px;column-count:{max_columns};column-gap:{gap}px")
    };
    let layout_name = move || {
        if shows_balanced.get() {
            return "balanced";
        }
        "columns"
    };

    view! {
        <div
            node_ref=BothNodes(container, measured.node())
            style=grid_style
            class=grid_class
            data-layout=layout_name
        >
            {move || {
                if shows_balanced.get() {
                    return view! { <BalancedColumns state=state /> }.into_any();
                }
                view! {
                    <For each=move || items.get() key=|item| item.key.clone() let:item>
                        <MasonryCell item=item column_index=0 state=state />
                    </For>
                }
                    .into_any()
            }}
        </div>
    }
}

#[component]
fn BalancedColumns(state: MasonryState) -> impl IntoView {
    let count = Memo::new(move |_| {
        state.columns.with(|columns| {
            let columns = columns.as_ref();
            columns.map_or(0, Vec::len)
        })
    });

    view! {
        <For each=move || 0..count.get() key=|column_index| *column_index let:column_index>
            <div class="flex min-w-0 flex-1 flex-col">
                <For
                    each=move || cells_in(state, column_index)
                    key=|item| item.key.clone()
                    let:item
                >
                    <MasonryCell item=item column_index=column_index state=state />
                </For>
            </div>
        </For>
    }
}

/// What the observer of a cell calls with the entries it reports.
type EntriesCallback = Closure<dyn FnMut(Array)>;

/// Watches a cell until it comes into view. Dropping it stops watching.
struct RevealWatch {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl RevealWatch {
    fn start(cell: &Element, is_in_view: RwSignal<bool>) -> Option<Self> {
        let on_entries = EntriesCallback::new(move |entries: Array| {
            let has_shown = entries.iter().any(|entry| {
                let entry: IntersectionObserverEntry = entry.unchecked_into();
                entry.is_intersecting()
            });
            if has_shown {
                is_in_view.try_set(true);
            }
        });
        let options = IntersectionObserverInit::new();
        options.set_root_margin(REVEAL_MARGIN);
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
        observer.observe(cell);
        Some(Self {
            observer,
            _on_entries: on_entries,
        })
    }
}

impl Drop for RevealWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The look of a cell that enters: hidden below its place, then in it.
fn reveal_style_of(is_in_view: bool, column_index: usize) -> String {
    if !is_in_view {
        return ";opacity:0;transform:translateY(12px)".to_string();
    }
    let timing = REVEAL.css_timing();
    let opacity = timing.transition("opacity");
    let transform = timing.transition("transform");
    let delay = column_index * COLUMN_STAGGER_MS;
    format!(";opacity:1;transform:none;transition:{opacity} {delay}ms, {transform} {delay}ms")
}

/// One item in its column. Whether it is new is read once, when it mounts,
/// so marking it as seen does not cut its entrance short.
#[component]
fn MasonryCell(item: MasonryGridItem, column_index: usize, state: MasonryState) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let cell = NodeRef::<Div>::new();
    let is_in_view = RwSignal::new(false);
    let MasonryGridItem { key, view } = item;
    let is_first_entry = state.seen_keys.with_value(|seen| !seen.contains(&key));
    let key = StoredValue::new(key);
    let should_reveal = Memo::new(move |_| {
        let is_motion_allowed = !should_reduce_motion.get();
        let wants_reveal = state.reveal_on_view.get() && is_motion_allowed;
        wants_reveal && is_first_entry
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !should_reveal.get() {
            return;
        }
        if is_in_view.get() {
            let seen_key = key.get_value();
            state.seen_keys.update_value(|seen| {
                seen.insert(seen_key);
            });
            return;
        }
        let Some(element) = cell.get() else {
            return;
        };
        let watch = RevealWatch::start(&element, is_in_view);
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, once the cell has shown or goes away.
        StoredValue::new_local(watch);
    });
    let index = move || {
        let place = state.items.with(|items| {
            items
                .iter()
                .position(|item| key.with_value(|key| item.key == *key))
        });
        place.map(|place| place.to_string())
    };
    let cell_style = move || {
        let gap = state.gap.get();
        let mut style = format!("margin-bottom:{gap}px");
        if should_reveal.get() {
            let reveal = reveal_style_of(is_in_view.get(), column_index);
            style.push_str(&reveal);
        }
        style
    };

    view! {
        <div node_ref=cell data-masonry-cell=index style=cell_style class="break-inside-avoid">
            {view()}
        </div>
    }
}

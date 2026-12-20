use std::collections::HashSet;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, Transition, use_page_script};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const DEFAULT_COLUMN_WIDTH: f64 = 220.0;

const DEFAULT_MAX_COLUMNS: usize = 4;

const DEFAULT_GAP: f64 = 16.0;

const REVEAL_MARGIN: &str = "0px 0px -8% 0px";

const REVEAL: Transition = Transition::tween(0.32, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// How much later each column reveals its items than the one before, in
/// milliseconds.
const COLUMN_STAGGER_MS: usize = 40;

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

/// An item of the grid: its key and its content, as a keyed child in React.
#[derive(Clone, PartialEq)]
pub struct MasonryGridItem {
    key: String,
    content: Element,
}

impl MasonryGridItem {
    /// An item known by `key`.
    pub fn new(key: impl Into<String>, content: Element) -> Self {
        Self {
            key: key.into(),
            content,
        }
    }
}

/// The width the grid gives its columns, and the height of its items when
/// they are to be placed: a place and a height each.
type Measure = (f64, Option<Vec<(usize, f64)>>);

/// Measures the grid now, with its items, then its width each time it
/// changes.
const MEASURE: &str = r#"
// Runs again for: __STATE__
function contentWidth() {
  const style = getComputedStyle(element);
  const left = Number.parseFloat(style.paddingLeft);
  const right = Number.parseFloat(style.paddingRight);
  return element.clientWidth - left - right;
}
function heightOf(cell) {
  return [Number(cell.dataset.masonryCell), cell.offsetHeight];
}
const cells = element.querySelectorAll("[data-masonry-cell]");
dioxus.send([contentWidth(), Array.from(cells, heightOf)]);
const observer = new ResizeObserver(() => dioxus.send([contentWidth(), null]));
observer.observe(element);
onClose(() => observer.disconnect());
"#;

/// Tells once a cell first comes into view.
const WATCH_CELL: &str = r#"
function follow(entries) {
  if (entries.some((entry) => entry.isIntersecting)) {
    observer.disconnect();
    dioxus.send(true);
  }
}
const observer = new IntersectionObserver(follow, { rootMargin: "__MARGIN__" });
observer.observe(element);
onClose(() => observer.disconnect());
"#;

fn column_count_of(width: f64, column_width: f64, gap: f64, max_columns: usize) -> usize {
    let room = width + gap;
    let track = column_width + gap;
    let fitting = room / track;
    let whole = fitting.floor();
    let at_least_one = whole.max(1.0);
    max_columns.min(at_least_one as usize)
}

fn index_of_shortest(totals: &[f64]) -> usize {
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
fn balanced_columns_of(heights: &[f64], column_count: usize) -> Columns {
    let mut columns: Columns = vec![Vec::new(); column_count];
    let mut totals = vec![0.0; column_count];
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

fn heights_of(cells: Vec<(usize, f64)>, count: usize) -> Vec<f64> {
    let mut heights = vec![0.0; count];
    for (index, measured) in cells {
        if let Some(height) = heights.get_mut(index) {
            *height = measured;
        }
    }
    heights
}

/// The items at `places`, each with its place.
fn cells_in(items: &[MasonryGridItem], places: Vec<usize>) -> Vec<(usize, MasonryGridItem)> {
    let mut cells = Vec::new();
    for place in places {
        if let Some(item) = items.get(place) {
            cells.push((place, item.clone()));
        }
    }
    cells
}

/// What the page's script places the items for: a change of it measures
/// them again.
fn measure_script_of(items: &[MasonryGridItem], state: &str) -> String {
    let keys: Vec<&str> = items.iter().map(|item| item.key.as_str()).collect();
    let state = format!("{state} {keys:?}");
    MEASURE.replace("__STATE__", &state)
}

/// Items of any height packed in columns: with CSS columns, or balanced so
/// the order reads across. With `reveal_on_view`, each item fades and rises
/// once, when it first comes into view.
#[component]
pub fn MasonryGrid(
    /// The items, each with a key.
    items: Vec<MasonryGridItem>,
    /// Classes of the grid.
    #[props(into)]
    class: Option<String>,
    /// CSS columns read down each column; balanced keeps the order across
    /// the columns.
    #[props(default)]
    layout: MasonryGridLayout,
    /// The narrowest a column may get, in pixels. It sets how many columns
    /// fit.
    #[props(default = DEFAULT_COLUMN_WIDTH)]
    column_width: f64,
    /// The most columns, however wide the grid.
    #[props(default = DEFAULT_MAX_COLUMNS)]
    max_columns: usize,
    /// The space between columns and between items, in pixels.
    #[props(default = DEFAULT_GAP)]
    gap: f64,
    /// Each item fades and rises 12px in 320ms, once, when it first comes
    /// into view.
    #[props(default)]
    reveal_on_view: bool,
) -> Element {
    let mut columns = use_signal(|| None::<Columns>);
    let mut column_count = use_signal(|| 0_usize);
    // The items that have come into view: a cell drawn again in another
    // column does not enter twice.
    let seen_keys = use_hook(|| CopyValue::new(HashSet::<String>::new()));
    let cell_count = items.len();
    let is_balanced = layout == MasonryGridLayout::Balanced;
    let shown_columns = columns();
    let known_count = column_count();
    let mut script = String::new();
    if is_balanced {
        let state = format!("{shown_columns:?} {known_count} {column_width} {gap} {max_columns}");
        script = measure_script_of(&items, &state);
    }
    // Spreads the items, measures them, then places each in the shortest
    // column.
    let page = use_page_script(&script, move |(width, cells): Measure| {
        let count = column_count_of(width, column_width, gap, max_columns);
        if count != *column_count.peek() {
            column_count.set(count);
            return;
        }
        let Some(cells) = cells else {
            return;
        };
        let current = columns.peek().clone();
        let has_fitting_columns = fits_layout(current.as_ref(), count, cell_count);
        if !has_fitting_columns {
            let spread = round_robin_columns_of(cell_count, count);
            columns.set(Some(spread));
            return;
        }
        let heights = heights_of(cells, cell_count);
        let next = balanced_columns_of(&heights, count);
        let is_same = current.as_ref() == Some(&next);
        if !is_same {
            columns.set(Some(next));
        }
    });
    let balanced = shown_columns.filter(|_| is_balanced);
    if let Some(columns) = balanced {
        let caller_class = class.unwrap_or_default();
        return rsx! {
            div {
                "data-ndekoui-script": page.mark(),
                onmounted: move |event| page.on_mounted(event),
                style: "column-gap:{gap}px",
                class: cn(&["flex items-start", &caller_class]),
                "data-layout": "balanced",
                for (column_index , column) in columns.into_iter().enumerate() {
                    div {
                        key: "{column_index}",
                        class: "flex min-w-0 flex-1 flex-col",
                        for (index , item) in cells_in(&items, column) {
                            MasonryCell {
                                key: "{item.key}",
                                cell_key: item.key,
                                index,
                                column_index,
                                gap,
                                reveal_on_view,
                                seen_keys,
                                {item.content}
                            }
                        }
                    }
                }
            }
        };
    }
    rsx! {
        div {
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            style: "column-width:{column_width}px;column-count:{max_columns};column-gap:{gap}px",
            class,
            "data-layout": "columns",
            for (index , item) in items.into_iter().enumerate() {
                MasonryCell {
                    key: "{item.key}",
                    cell_key: item.key,
                    index,
                    column_index: 0,
                    gap,
                    reveal_on_view,
                    seen_keys,
                    {item.content}
                }
            }
        }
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
fn MasonryCell(
    cell_key: String,
    index: usize,
    column_index: usize,
    gap: f64,
    reveal_on_view: bool,
    seen_keys: CopyValue<HashSet<String>>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_first_entry = use_hook(|| !seen_keys.peek().contains(&cell_key));
    let is_motion_allowed = !should_reduce_motion();
    let wants_reveal = reveal_on_view && is_motion_allowed;
    let should_reveal = wants_reveal && is_first_entry;

    if should_reveal {
        return rsx! {
            RevealCell { cell_key, index, column_index, gap, seen_keys, {children} }
        };
    }
    rsx! {
        div {
            "data-masonry-cell": "{index}",
            style: "margin-bottom:{gap}px",
            class: "break-inside-avoid",
            {children}
        }
    }
}

#[component]
fn RevealCell(
    cell_key: String,
    index: usize,
    column_index: usize,
    gap: f64,
    seen_keys: CopyValue<HashSet<String>>,
    children: Element,
) -> Element {
    let mut is_in_view = use_signal(|| false);
    let script = WATCH_CELL.replace("__MARGIN__", REVEAL_MARGIN);
    let page = use_page_script(&script, move |has_shown: bool| {
        is_in_view.set(has_shown);
        let mut seen_keys = seen_keys;
        seen_keys.write().insert(cell_key.clone());
    });
    let reveal = reveal_style_of(is_in_view(), column_index);

    rsx! {
        div {
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            "data-masonry-cell": "{index}",
            style: "margin-bottom:{gap}px{reveal}",
            class: "break-inside-avoid",
            {children}
        }
    }
}

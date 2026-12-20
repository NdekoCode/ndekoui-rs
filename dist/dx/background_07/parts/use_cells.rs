//! How many cells it takes to cover an element, counted again when its
//! box changes, as page JavaScript a scene body declares before it uses
//! it.

use ndekoui_dioxus::motion::MeasuredSize;

/// `watchCells`.
///
/// How many cells of `cell` pixels it takes to cover the element, counted
/// again when its box changes. `onChange` gets `{ columns, rows }` only
/// when a count changes, so a resize that stays inside the same cells
/// does nothing. Both counts are 0 until the box has been measured. The
/// function returned ends the watch.
pub const CELLS_JS: &str = r#"
function watchCells(element, cell, onChange) {
  let columns = 0;
  let rows = 0;
  const observer = new ResizeObserver(() => {
    const side = Math.max(1, cell);
    const nextColumns = Math.ceil(element.clientWidth / side);
    const nextRows = Math.ceil(element.clientHeight / side);
    const hasSameColumns = nextColumns === columns;
    const hasSameRows = nextRows === rows;
    if (hasSameColumns && hasSameRows) {
      return;
    }
    columns = nextColumns;
    rows = nextRows;
    onChange({ columns, rows });
  });
  observer.observe(element);
  return () => observer.disconnect();
}
"#;

/// How many cells it takes to cover a box.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cells {
    pub columns: f64,
    pub rows: f64,
}

/// How many cells of `cell` pixels it takes to cover the box `size`
/// measures, as `useCells`: give the element's `onresize` events to a
/// `use_measured_size`. Both counts are 0 until the box has been
/// measured, as on the server.
pub fn cells_of(size: Option<MeasuredSize>, cell: f64) -> Cells {
    let Some(size) = size else {
        return Cells::default();
    };
    let side = cell.max(1.0);
    let across = size.width / side;
    let down = size.height / side;
    let columns = across.ceil();
    let rows = down.ceil();
    Cells { columns, rows }
}

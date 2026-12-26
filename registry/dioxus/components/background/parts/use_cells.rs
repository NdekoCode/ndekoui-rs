use ndekoui_dioxus::motion::MeasuredSize;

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cells {
    pub columns: f64,
    pub rows: f64,
}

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

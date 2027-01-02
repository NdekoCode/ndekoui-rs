use ndekoui_gpui::motion::MeasuredSize;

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

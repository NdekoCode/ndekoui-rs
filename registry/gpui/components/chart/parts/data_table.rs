use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct DataRow {
    pub id: String,
    pub label: String,
    pub cells: Vec<String>,
}

pub struct DataTable {
    key: Key,
    caption: String,
    columns: Vec<String>,
    rows: Vec<DataRow>,
}

component!(DataTable);

#[allow(dead_code)]
impl DataTable {
    #[track_caller]
    pub fn new(columns: Vec<String>, rows: Vec<DataRow>) -> Self {
        Self {
            key: Key::here(),
            caption: String::new(),
            columns,
            rows,
        }
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }
}

impl RenderOnce for DataTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            caption,
            columns,
            rows,
            ..
        } = self;

        div().look(Look::new().sr_only()).child(
            html::table()
                .child(html::caption().child(caption))
                .child(
                    html::table_part().child(
                        html::table_row().children(
                            columns
                                .into_iter()
                                .map(|column| html::table_cell().key(column.clone()).child(column)),
                        ),
                    ),
                )
                .child(html::table_part().children(rows.into_iter().map(|row| {
                    html::table_row()
                        .key(row.id.clone())
                        .child(html::table_cell().child(row.label.clone()))
                        .children(
                            row.cells.iter().enumerate().map(|(index, cell)| {
                                html::table_cell().key(index).child(cell.clone())
                            }),
                        )
                }))),
        )
    }
}

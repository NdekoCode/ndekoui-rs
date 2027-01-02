use gpui::Role;
use ndekoui_gpui::prelude::*;

use super::task_grid::{
    due_cell_look, id_cell_look, labels_cell_look, priority_cell_look, task_grid_look,
};

fn label_cell_look() -> Look {
    Look::new()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
}

pub struct ColumnLabels {
    key: Key,
}

component!(ColumnLabels);
ndekoui_gpui::default_new!(ColumnLabels);

#[allow(dead_code)]
impl ColumnLabels {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColumnLabels {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let row_look = cn([
            task_grid_look(),
            Look::new()
                .bg(theme().background)
                .hairline_b()
                .border_color(theme().border)
                .sticky()
                .top_0()
                .z(20)
                .h_9(),
        ]);
        let id_look = cn([id_cell_look(), label_cell_look()]);
        let labels_look = cn([labels_cell_look(), label_cell_look()]);
        let people_look = cn([
            label_cell_look(),
            Look::new()
                .text_right()
                .at_container(px(672.0), |look| look.text_left()),
        ]);
        let due_look = cn([due_cell_look(), label_cell_look()]);
        div()
            .look(row_look)
            .role(Role::Row)
            .child(
                div()
                    .look(priority_cell_look())
                    .role(Role::ColumnHeader)
                    .child(div().look(Look::new().sr_only()).child("Priority")),
            )
            .child(div().look(id_look).role(Role::ColumnHeader).child("ID"))
            .child(
                div()
                    .look(Look::new())
                    .role(Role::ColumnHeader)
                    .child(div().look(Look::new().sr_only()).child("Status")),
            )
            .child(
                div()
                    .look(label_cell_look())
                    .role(Role::ColumnHeader)
                    .child("Title"),
            )
            .child(
                div()
                    .look(labels_look)
                    .role(Role::ColumnHeader)
                    .child("Labels"),
            )
            .child(
                div()
                    .look(people_look)
                    .role(Role::ColumnHeader)
                    .child("People"),
            )
            .child(div().look(due_look).role(Role::ColumnHeader).child("Due"))
    }
}

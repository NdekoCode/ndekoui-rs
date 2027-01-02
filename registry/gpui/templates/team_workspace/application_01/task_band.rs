use ndekoui_gpui::prelude::*;

use super::data::{TEAM_NAME, Task};
use super::detail_model::short_date_of;
use super::motion_parts::Swap;
use super::task_glyphs::{IssueTypeGem, StatusGlyph};
use super::task_model::{issue_type_of, key_of, status_of};

pub struct TaskBand {
    key: Key,
    task: Task,
}

component!(TaskBand);

#[allow(dead_code)]
impl TaskBand {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
        }
    }
}

impl RenderOnce for TaskBand {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { task, .. } = self;

        let type_name = issue_type_of(task.kind).name;
        let key = key_of(task.number);
        let created_date = short_date_of(&task.created_at);
        let status = task.status;
        let status_name = status_of(status).name;
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_1p5()
                    .rounded(theme().radius_lg)
                    .px_3()
                    .py_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(IssueTypeGem::new(task.kind))
                    .child(type_name),
            )
            .child(div().child(TEAM_NAME))
            .child(div().look(Look::new().tabular()).child(key))
            .child(div().child(format!("Created {created_date}")))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .ml_auto()
                            .flex()
                            .items_center()
                            .gap_1p5(),
                    )
                    .child(
                        Swap::new()
                            .swap_key(status.value())
                            .content(move || StatusGlyph::new(status)),
                    )
                    .child(status_name),
            )
    }
}

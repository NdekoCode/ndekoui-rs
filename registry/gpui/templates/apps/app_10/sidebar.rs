use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileTextIcon, FolderIcon, FolderOpenIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{APP_NAME, PROJECTS};
use super::model::Studio;

fn project_row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn chat_row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .rounded(theme().radius_md)
        .pl_8()
        .pr_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn group_title_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_2()
        .pb_1()
        .text_xs()
        .line_height(rems(1.0))
}

fn project_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn chat_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn current_of(is_open: bool) -> Option<&'static str> {
    if is_open {
        return Some("page");
    }
    None
}

struct ProjectChats {
    key: Key,
    studio: Signal<Studio>,
}

component!(ProjectChats);

impl ProjectChats {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for ProjectChats {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let rows = studio.read().chat_rows();
        div()
            .look(Look::new().flex().flex_col().gap_px().pb_2())
            .role(Role::List)
            .aria_label("Chats")
            .children(rows.into_iter().map(|row| {
                div().id(row.id.to_string()).child(
                    html::button()
                        .look(cn([chat_row_look(), chat_look_of(row.is_open)]))
                        .when_some(current_of(row.is_open), |parent, text| {
                            parent.aria_current(text)
                        })
                        .on_click({
                            let row = row.clone();
                            let studio = studio.clone();
                            move |_| studio.write().open_chat(row.id)
                        })
                        .child(div().look(Look::new().truncate()).child(row.title.clone())),
                )
            }))
    }
}

struct ProjectFiles {
    key: Key,
    studio: Signal<Studio>,
}

component!(ProjectFiles);

impl ProjectFiles {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for ProjectFiles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let rows = studio.read().file_rows();
        div()
            .look(Look::new())
            .role(Role::Region)
            .aria_label("Project files")
            .child(
                div()
                    .look(group_title_look())
                    .child("Files, tick to attach"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        div()
                            .id(row.file.id.to_string())
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_md)
                                    .px_2()
                                    .py_1p5(),
                            )
                            .child(
                                Checkbox::new()
                                    .checked(row.is_attached)
                                    .on_checked_change({
                                        let row = row.clone();
                                        let studio = studio.clone();
                                        move |_: bool| studio.write().toggle_file(row.file.id)
                                    })
                                    .aria_label(format!("Attach {}", row.file.name)),
                            )
                            .child(
                                FileTextIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .line_height(relative(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().truncate().text_size(px(13.0)))
                                            .child(row.file.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(row.file.note),
                                    ),
                            )
                    })),
            )
    }
}

pub struct Sidebar {
    key: Key,
    studio: Signal<Studio>,
}

component!(Sidebar);

#[allow(dead_code)]
impl Sidebar {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let current = studio.read().project;
        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .min_h_0()
                    .flex_col()
                    .gap_4()
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().h_8().items_center().gap_2().px_1p5())
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size_6().rounded(theme().radius_md))
                            .seed(APP_NAME),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(APP_NAME),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Outline)
                    .on_click({
                        let studio = studio.clone();
                        move |_| studio.write().start_chat()
                    })
                    .child(PlusIcon::new())
                    .child("New chat"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_5()
                            .overflow_y_scroll(),
                    )
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::Navigation)
                            .aria_label("Projects")
                            .child(div().look(group_title_look()).child("Projects"))
                            .children(PROJECTS.iter().enumerate().map(|(index, project)| {
                                div()
                                    .id(index)
                                    .child(
                                        html::button()
                                            .look(cn([
                                                project_row_look(),
                                                project_look_of(index == current),
                                            ]))
                                            .aria_expanded(index == current)
                                            .on_click({
                                                let index = index.clone();
                                                let studio = studio.clone();
                                                move |_| studio.write().open_project(index)
                                            })
                                            .map(|parent| {
                                                if index == current {
                                                    return parent.child(FolderOpenIcon::new());
                                                }
                                                parent.child(FolderIcon::new())
                                            })
                                            .child(
                                                div()
                                                    .look(Look::new().truncate())
                                                    .child(project.name),
                                            ),
                                    )
                                    .when(index == current, |parent| {
                                        parent.child(ProjectChats::new(studio))
                                    })
                            })),
                    )
                    .child(ProjectFiles::new(studio)),
            )
    }
}

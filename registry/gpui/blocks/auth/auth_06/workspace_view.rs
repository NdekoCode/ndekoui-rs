use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{FolderIcon, HomeIcon, InboxIcon, LockIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;

use super::data::{
    ADDRESS_HOST, FALLBACK_PERSON, FALLBACK_WORKSPACE, initial_of, projects_of, shown_or,
};
use super::rules::slug_of;

fn window_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .max_w(rems(42.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(10.0), black().opacity(0.05))
                .blur_radius(px(15.0))
                .spread_radius(px(-3.0)),
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.05))
                .blur_radius(px(6.0))
                .spread_radius(px(-4.0)),
        ])
}

fn project_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.035))
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(0.375)).opacity(0.0))
}

fn nav_row_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_size(px(13.0))
}

fn address_of(workspace: &str) -> String {
    let slug = slug_of(workspace);
    if slug.is_empty() {
        return format!("your-workspace.{ADDRESS_HOST}");
    }
    format!("{slug}.{ADDRESS_HOST}")
}

pub struct WorkspaceView {
    key: Key,
    workspace: Signal<String>,
    person: Signal<String>,
    color: Signal<String>,
    team: Signal<String>,
}

component!(WorkspaceView);

#[allow(dead_code)]
impl WorkspaceView {
    #[track_caller]
    pub fn new(
        workspace: Signal<String>,
        person: Signal<String>,
        color: Signal<String>,
        team: Signal<String>,
    ) -> Self {
        Self {
            key: Key::here(),
            workspace,
            person,
            color,
            team,
        }
    }
}

impl RenderOnce for WorkspaceView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            workspace,
            person,
            color,
            team,
            ..
        } = self;

        let workspace_name = shown_or(&workspace.read(), FALLBACK_WORKSPACE);
        let person_name = shown_or(&person.read(), FALLBACK_PERSON);
        let address = address_of(&workspace.read());
        let team_name = team();
        let projects = projects_of(&team_name);
        let initial = initial_of(&workspace_name);
        let fill = css_color(&color());
        div()
            .look(window_look())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().px_4().py_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.05))
                                    .text_color(theme().muted_foreground)
                                    .mx_auto()
                                    .flex()
                                    .min_w_0()
                                    .max_w_full()
                                    .items_center()
                                    .gap_1p5()
                                    .rounded_full()
                                    .px_3()
                                    .py_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(LockIcon::new().look(Look::new().size_3().flex_shrink_0()))
                            .child(div().look(Look::new().truncate()).child(address)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .min_h_80()
                            .sm(|look| look.grid_columns(&[Track::Rem(12.0), Track::Fr(1.0)])),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().sidebar)
                                    .hidden()
                                    .flex_col()
                                    .gap_1()
                                    .p_3()
                                    .sm(|look| look.flex()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2().px_1().pb_3())
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new()
                                                    .flex()
                                                    .size_6()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(theme().radius_md)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(white())
                                                    .transition(Moves::COLORS, 200, Curve::Default),
                                                Look::new().bg(fill),
                                            ]))
                                            .child(
                                                Swap::new()
                                                    .swap_key(initial.clone())
                                                    .content(move || initial.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(workspace_name.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .look(nav_row_look())
                                    .child(HomeIcon::new().look(Look::new().size_4()))
                                    .child("Home"),
                            )
                            .child(
                                div()
                                    .look(nav_row_look())
                                    .child(InboxIcon::new().look(Look::new().size_4()))
                                    .child("Inbox"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mt_auto()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .px_1()
                                            .pt_6(),
                                    )
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_6())
                                            .seed(person_name.clone()),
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
                                            .child(person_name.clone()),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_4().p_5())
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_base()
                                                    .line_height(rems(1.5))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(workspace_name),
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
                                            .child(format!(
                                                "{team_name} team, owned by {person_name}"
                                            )),
                                    ),
                            )
                            .child(div().look(Look::new().flex().flex_col().gap_2()).children(
                                projects.into_iter().map(|project| {
                                    div()
                                        .id(project)
                                        .look(project_look())
                                        .child(
                                            div()
                                                .look(cn([
                                                    Look::new()
                                                        .flex()
                                                        .size_7()
                                                        .flex_shrink_0()
                                                        .items_center()
                                                        .justify_center()
                                                        .rounded(theme().radius_md)
                                                        .text_color(white())
                                                        .transition(
                                                            Moves::COLORS,
                                                            200,
                                                            Curve::Default,
                                                        ),
                                                    Look::new().bg(fill),
                                                ]))
                                                .child(
                                                    FolderIcon::new().look(Look::new().size_3p5()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(project),
                                        )
                                }),
                            )),
                    ),
            )
    }
}

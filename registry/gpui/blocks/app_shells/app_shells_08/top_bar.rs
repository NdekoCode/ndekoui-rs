use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::sidebar::SidebarTrigger;

use super::data::WORKSPACES;
use super::model::{PAGES, Shell};

fn switcher_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_1p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn tab_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn tab_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

pub fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

struct Switcher {
    key: Key,
    shell: Signal<Shell>,
}

component!(Switcher);

impl Switcher {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for Switcher {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let shell = shell;
        let workspace = shell.read().workspace();
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(switcher_look())
                    .aria_label(format!("Workspace: {}", workspace.name))
                    .child(
                        CompanyMark::new()
                            .seed(workspace.id)
                            .size(CompanyMarkSize::Sm),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(workspace.name),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new().look(Look::new().w_64()).child(
                    DropdownMenuRadioGroup::new()
                        .value(workspace.id)
                        .on_value_change(move |id: String| shell.write().change_workspace(&id))
                        .children(WORKSPACES.iter().map(|choice| {
                            DropdownMenuRadioItem::new()
                                .key(choice.id)
                                .look(Look::new().h_auto().py_2())
                                .value(choice.id)
                                .close_on_click(true)
                                .child(CompanyMark::new().seed(choice.id).size(CompanyMarkSize::Sm))
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_col())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(choice.name),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(choice.plan),
                                        ),
                                )
                        })),
                ),
            )
    }
}

pub struct TopBar {
    key: Key,
    shell: Signal<Shell>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let shell = shell;
        let current = shell.read().page;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .h(rems(3.5))
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3(),
            )
            .child(
                SidebarTrigger::new()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container_named("sidebar", px(768.0), |look| look.flex()),
                    )
                    .label("Toggle the projects"),
            )
            .child(Switcher::new(shell))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .hidden()
                            .items_center()
                            .gap_1()
                            .at_container_named("sidebar", px(768.0), |look| look.flex()),
                    )
                    .role(Role::Navigation)
                    .aria_label("Pages")
                    .children(PAGES.into_iter().map(|page| {
                        html::button()
                            .key(page.label())
                            .look(cn([tab_look(), tab_look_of(page == current)]))
                            .when_some(current_of(page == current), |parent, text| {
                                parent.aria_current(text)
                            })
                            .on_click({
                                let page = page.clone();
                                let shell = shell.clone();
                                move |_| shell.write().open(page)
                            })
                            .child(page.label())
                    })),
            )
            .child(
                Avatar::new()
                    .look(Look::new().ml_auto().size_8().at_container_named(
                        "sidebar",
                        px(768.0),
                        |look| look.ml_0(),
                    ))
                    .seed("June Adeyemi"),
            )
    }
}

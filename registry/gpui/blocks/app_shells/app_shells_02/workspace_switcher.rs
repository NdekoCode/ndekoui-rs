use ndekoui_gpui::icons::{ChevronsUpDownIcon, PlusIcon, SettingsIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Workspace;

fn trigger_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .min_w_0()
        .flex_1()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn member_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

pub struct WorkspaceSwitcher {
    key: Key,
    workspaces: &'static [Workspace],
    current: &'static Workspace,
    is_collapsed: bool,
    on_select: EventHandler<&'static str>,
}

component!(WorkspaceSwitcher);

#[allow(dead_code)]
impl WorkspaceSwitcher {
    #[track_caller]
    pub fn new(workspaces: &'static [Workspace], current: &'static Workspace) -> Self {
        Self {
            key: Key::here(),
            workspaces,
            current,
            is_collapsed: false,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for WorkspaceSwitcher {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            workspaces,
            current,
            is_collapsed,
            on_select,
            ..
        } = self;

        let select_workspace = {
            let workspaces = workspaces;
            move |value: String| {
                let found = workspaces.iter().find(|workspace| workspace.id == value);
                if let Some(workspace) = found {
                    on_select.call(workspace.id);
                }
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look())
                    .aria_label(format!("Workspace: {}", current.name))
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size_6().rounded(theme().radius_md))
                            .seed(current.name),
                    )
                    .when(!is_collapsed, |parent| {
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(current.name),
                            )
                            .child(
                                ChevronsUpDownIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_3p5()
                                        .flex_shrink_0(),
                                ),
                            )
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_64())
                    .child(DropdownMenuLabel::new().child("Workspaces"))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(current.id)
                            .on_value_change(select_workspace)
                            .children(workspaces.iter().map(|workspace| {
                                DropdownMenuRadioItem::new()
                                    .key(workspace.id)
                                    .look(Look::new().h_9())
                                    .value(workspace.id)
                                    .close_on_click(true)
                                    .child(CompanyMark::new().seed(workspace.name))
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(workspace.name),
                                    )
                                    .child(
                                        Kbd::new()
                                            .data("aria-hidden", true)
                                            .child(workspace.member_count.to_string()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().sr_only())
                                            .child(member_count_label_of(workspace.member_count)),
                                    )
                            })),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .child(SettingsIcon::new())
                            .child("Workspace settings"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(PlusIcon::new())
                            .child("Add workspace"),
                    ),
            )
    }
}

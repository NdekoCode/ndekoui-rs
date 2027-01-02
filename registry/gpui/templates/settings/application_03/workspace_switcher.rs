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
        .px_1p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn member_count_label_of(count: u32) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

pub struct WorkspaceSwitcher {
    key: Key,
    current: Workspace,
    on_open_settings: EventHandler<()>,
}

component!(WorkspaceSwitcher);

#[allow(dead_code)]
impl WorkspaceSwitcher {
    #[track_caller]
    pub fn new(current: Workspace) -> Self {
        Self {
            key: Key::here(),
            current,
            on_open_settings: Callback::new(|_| {}),
        }
    }

    pub fn on_open_settings(mut self, on_open_settings: impl Fn(()) + 'static) -> Self {
        self.on_open_settings = Callback::new(on_open_settings);
        self
    }
}

impl RenderOnce for WorkspaceSwitcher {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            current,
            on_open_settings,
            ..
        } = self;

        let member_count_label = member_count_label_of(current.member_count);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look())
                    .aria_label(format!("Workspace: {}", current.name))
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size_6().rounded(theme().radius_md))
                            .seed(current.id),
                    )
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
                            .child(current.name.clone()),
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
                DropdownMenuContent::new()
                    .look(Look::new().w_64())
                    .child(DropdownMenuLabel::new().child("Workspaces"))
                    .child(
                        DropdownMenuRadioGroup::new().value(current.id).child(
                            DropdownMenuRadioItem::new()
                                .look(Look::new().h_9())
                                .value(current.id)
                                .close_on_click(true)
                                .child(CompanyMark::new().seed(current.id))
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .child(current.name.clone()),
                                )
                                .child(
                                    Kbd::new()
                                        .data("aria-hidden", true)
                                        .child(current.member_count.to_string()),
                                )
                                .child(div().look(Look::new().sr_only()).child(member_count_label)),
                        ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| on_open_settings.call(()))
                            .child(SettingsIcon::new())
                            .child("Settings"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(PlusIcon::new())
                            .child("Add workspace"),
                    ),
            )
    }
}

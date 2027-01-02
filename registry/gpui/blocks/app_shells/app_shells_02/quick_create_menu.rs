use ndekoui_gpui::icons::{CircleCheckIcon, FolderPlusIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_gpui::position::{Align, Side};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipMenuTrigger};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateKind {
    Task,
    Project,
    Invite,
}

fn menu_side_of(is_collapsed: bool) -> Side {
    if is_collapsed {
        return Side::Right;
    }
    Side::Bottom
}

fn menu_align_of(is_collapsed: bool) -> Align {
    if is_collapsed {
        return Align::Start;
    }
    Align::End
}

pub struct QuickCreateMenu {
    key: Key,
    is_collapsed: bool,
    on_create: EventHandler<CreateKind>,
}

component!(QuickCreateMenu);
ndekoui_gpui::default_new!(QuickCreateMenu);

#[allow(dead_code)]
impl QuickCreateMenu {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_collapsed: false,
            on_create: Callback::new(|_| {}),
        }
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(CreateKind) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }
}

impl RenderOnce for QuickCreateMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_collapsed,
            on_create,
            ..
        } = self;

        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        let menu_side = menu_side_of(is_collapsed);
        let menu_align = menu_align_of(is_collapsed);
        DropdownMenu::new()
            .child(
                Tooltip::new()
                    .disabled(!is_collapsed)
                    .child(
                        TooltipMenuTrigger::new()
                            .look(trigger_look)
                            .aria_label("Create")
                            .child(PlusIcon::new()),
                    )
                    .child(TooltipContent::new().side(Side::Right).child("Create")),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .side(menu_side)
                    .align(menu_align)
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let on_create = on_create.clone();
                                move |_| on_create.call(CreateKind::Task)
                            })
                            .child(CircleCheckIcon::new())
                            .child("New task")
                            .child(Kbd::new().look(Look::new().ml_auto()).child("C")),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let on_create = on_create.clone();
                                move |_| on_create.call(CreateKind::Project)
                            })
                            .child(FolderPlusIcon::new())
                            .child("New project"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| on_create.call(CreateKind::Invite))
                            .child(UserRoundPlusIcon::new())
                            .child("Invite people"),
                    ),
            )
    }
}

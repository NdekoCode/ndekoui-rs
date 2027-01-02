use ndekoui_gpui::icons::{CircleCheckIcon, FolderPlusIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateKind {
    Task,
    Project,
    Invite,
}

pub struct QuickCreateMenu {
    key: Key,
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
            on_create: Callback::new(|_| {}),
        }
    }

    pub fn on_create(mut self, on_create: impl Fn(CreateKind) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }
}

impl RenderOnce for QuickCreateMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_create, .. } = self;

        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label("Create")
                    .child(PlusIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .align(Align::End)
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

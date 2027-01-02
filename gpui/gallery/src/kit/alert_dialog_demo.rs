use ndekoui_gpui::icons::TrashIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

pub struct AlertDialogDemo {
    key: Key,
}

component!(AlertDialogDemo);
ndekoui_gpui::default_new!(AlertDialogDemo);

#[allow(dead_code)]
impl AlertDialogDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AlertDialogDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        AlertDialog::new()
            .child(
                AlertDialogTrigger::new()
                    .look(trigger_look)
                    .child(TrashIcon::new())
                    .child("Delete project"),
            )
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child("Delete Website redesign?"))
                            .child(
                                AlertDialogDescription::new().child(
                                    "Its tasks and files go with it. This cannot be undone.",
                                ),
                            ),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Keep project"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .child("Delete project"),
                            ),
                    ),
            )
    }
}

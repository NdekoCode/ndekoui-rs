use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

pub struct Dialog01 {
    key: Key,
}

component!(Dialog01);
ndekoui_gpui::default_new!(Dialog01);

#[allow(dead_code)]
impl Dialog01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        AlertDialog::new()
            .child(AlertDialogTrigger::new().look(look).child("Send invoice"))
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(
                                AlertDialogTitle::new().child("Send invoice INV-2041?"),
                            )
                            .child(
                                AlertDialogDescription::new()
                                    .child(
                                        "Fernhill Studio receives it by email and can pay online right away. You can still edit it until it is paid.",
                                    ),
                            ),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Cancel"))
                            .child(AlertDialogAction::new().child("Send invoice")),
                    ),
            )
    }
}

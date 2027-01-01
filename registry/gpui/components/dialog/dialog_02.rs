use ndekoui_gpui::icons::Trash2Icon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

pub struct Dialog02 {
    key: Key,
}

component!(Dialog02);
ndekoui_gpui::default_new!(Dialog02);

#[allow(dead_code)]
impl Dialog02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        AlertDialog::new()
            .child(AlertDialogTrigger::new().look(look).child("Delete account"))
            .child(
                AlertDialogContent::new()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .max_sm(|look| look.items_center().text_center())
                                    .sm(|look| look.flex_row()),
                            )
                            .child(
                                StatusOrb::new()
                                    .tone(StatusOrbTone::Error)
                                    .glyph(
                                        Trash2Icon::new().stroke_width(2.25).into_any_element(),
                                    ),
                            )
                            .child(
                                AlertDialogHeader::new()
                                    .child(
                                        AlertDialogTitle::new().child("Delete your account?"),
                                    )
                                    .child(
                                        AlertDialogDescription::new()
                                            .child(
                                                "Your profile, your 3 workspaces and every file you uploaded are removed for good. This cannot be undone.",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Cancel"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .child("Delete account"),
                            ),
                    ),
            )
    }
}

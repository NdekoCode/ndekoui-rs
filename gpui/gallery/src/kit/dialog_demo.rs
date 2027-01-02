use ndekoui_gpui::icons::UserRoundPlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

pub struct DialogDemo {
    key: Key,
}

component!(DialogDemo);
ndekoui_gpui::default_new!(DialogDemo);

#[allow(dead_code)]
impl DialogDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DialogDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_note = use_signal(window, cx, || false);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let cancel_look = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
        let send_look = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        Dialog::new()
            .child(
                DialogTrigger::new()
                    .look(trigger_look)
                    .child(UserRoundPlusIcon::new())
                    .child("Invite people"),
            )
            .child(
                DialogContent::new()
                    .child(
                        DialogHeader::new()
                            .child(DialogTitle::new().child("Invite people to Atlas"))
                            .child(
                                DialogDescription::new()
                                    .child("They get an email with a link to join the workspace."),
                            ),
                    )
                    .child(
                        Field::new()
                            .child(FieldLabel::new().child("Email addresses"))
                            .child(
                                Input::new()
                                    .placeholder("omar@example.com, priya@example.com")
                                    .size(ControlSize::Lg),
                            ),
                    )
                    .child(
                        Label::new()
                            .child(
                                Switch::new()
                                    .checked(has_note())
                                    .on_checked_change(move |checked: bool| has_note.set(checked)),
                            )
                            .child("Add a personal note"),
                    )
                    .when(has_note(), |parent| {
                        parent.child(Field::new().child(FieldLabel::new().child("Note")).child(
                            Textarea::new().placeholder("The roadmap is in Docs, start there"),
                        ))
                    })
                    .child(
                        DialogFooter::new()
                            .child(DialogClose::new().look(cancel_look).child("Cancel"))
                            .child(DialogClose::new().look(send_look).child("Send invites")),
                    ),
            )
    }
}

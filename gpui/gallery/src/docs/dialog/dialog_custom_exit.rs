use ndekoui_gpui::html;
use ndekoui_gpui::motion::{Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle,
    DialogTrigger, DialogVariants,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;

const AWAY: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    y: Some(40.0),
    ..Target::NONE
};

const VARIANTS: DialogVariants = DialogVariants {
    initial: AWAY,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Some(AWAY),
};

const TRANSITION: Transition = Transition::spring(0.25, 0.0);

pub struct DialogCustomExit {
    key: Key,
}

component!(DialogCustomExit);
ndekoui_gpui::default_new!(DialogCustomExit);

#[allow(dead_code)]
impl DialogCustomExit {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DialogCustomExit {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let trigger_look = button_variants(ButtonVariant::default(), ButtonSize::default());

        Dialog::new()
            .variants(VARIANTS)
            .transition(TRANSITION)
            .child(DialogTrigger::new().look(trigger_look).child("Join the waitlist"))
            .child(
                DialogContent::new()
                    .look(Look::new().bg(theme().card).w_full().max_w(rems(28.0)).p_6())
                    .child(
                        DialogHeader::new()
                            .child(
                                DialogTitle::new()
                                    .look(Look::new().text_color(theme().foreground))
                                    .child("Join the waitlist"),
                            )
                            .child(
                                DialogDescription::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        "Tidewell opens to new teams in March. Leave your work email and we write once, on launch day.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_6().flex().flex_col().gap_y_4())
                            .child(
                                html::label()
                                    .look(Look::new().sr_only())
                                    .r#for("dialog-custom-exit-email")
                                    .child("Work email"),
                            )
                            .child(
                                Input::new()
                                    .id("dialog-custom-exit-email")
                                    .r#type("email")
                                    .placeholder("lea@harbor-studio.com"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().self_end())
                                    .r#type("submit")
                                    .child("Join the waitlist"),
                            ),
                    )
                    .child(DialogClose::new()),
            )
    }
}

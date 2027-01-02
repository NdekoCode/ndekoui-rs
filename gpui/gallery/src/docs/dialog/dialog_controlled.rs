use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

pub struct DialogControlled {
    key: Key,
}

component!(DialogControlled);
ndekoui_gpui::default_new!(DialogControlled);

#[allow(dead_code)]
impl DialogControlled {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DialogControlled {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);

        div()
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| is_open.set(true))
                    .child("Open the waitlist form"),
            )
            .child(
                Dialog::new()
                    .open(is_open())
                    .on_open_change(move |open| is_open.set(open))
                    .child(
                        DialogContent::new()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .w_full()
                                    .max_w(rems(28.0))
                                    .p_6(),
                            )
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
                                            .r#for("dialog-controlled-email")
                                            .child("Work email"),
                                    )
                                    .child(
                                        Input::new()
                                            .id("dialog-controlled-email")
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
                    ),
            )
    }
}

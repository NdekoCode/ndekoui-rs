use ndekoui_gpui::icons::{FaceIdIcon, LoaderCircleIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

use super::data::{PRODUCT_NAME, PROMPT_MS, Step};
use super::parts::use_delay;
use super::session::Session;

fn title_of(is_signing_in: bool) -> String {
    if is_signing_in {
        return format!("Sign in to {PRODUCT_NAME}?");
    }
    format!("Save a passkey for {PRODUCT_NAME}?")
}

fn line_of(is_checking: bool) -> &'static str {
    if is_checking {
        return "Checking that it is you";
    }
    "Your device asks for your face, fingerprint or screen lock."
}

pub struct DevicePrompt {
    key: Key,
    session: Session,
}

component!(DevicePrompt);

#[allow(dead_code)]
impl DevicePrompt {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderOnce for DevicePrompt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { session, .. } = self;

        let is_checking = use_signal(window, cx, || false);
        let is_signing_in = session.step.cloned() == Step::Start;
        let checking = is_checking();

        use_delay(window, cx, is_checking, PROMPT_MS, {
            let is_checking = is_checking.clone();
            let session = session.clone();
            move || {
                is_checking.set(false);
                session.confirm_prompt();
            }
        });

        let cancel = {
            let is_checking = is_checking.clone();
            let session = session.clone();
            move || {
                is_checking.set(false);
                session.cancel_prompt();
            }
        };

        Dialog::new()
            .open(session.is_prompt_open.cloned())
            .on_open_change({
                let cancel = cancel.clone();
                move |next: bool| {
                    if !next {
                        cancel();
                    }
                }
            })
            .child(
                DialogContent::new()
                    .look(Look::new().max_w_80())
                    .show_close_button(false)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().primary_ink)
                                    .mx_auto()
                                    .flex()
                                    .size_16()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_2xl),
                            )
                            .data("aria-hidden", true)
                            .child(Swap::new().swap_key(checking.to_string()).content({
                                let checking = checking.clone();
                                move || {
                                    if checking {
                                        LoaderCircleIcon::new()
                                            .look(Look::new().size_7().animate(Animation::Spin))
                                            .into_any_element()
                                    } else {
                                        FaceIdIcon::new()
                                            .look(Look::new().size_7())
                                            .into_any_element()
                                    }
                                }
                            })),
                    )
                    .child(
                        DialogHeader::new()
                            .look(Look::new().items_center().pr_0().text_center())
                            .child(DialogTitle::new().child(title_of(is_signing_in)))
                            .child(DialogDescription::new().child(line_of(checking))),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(2).gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .on_click(move |_| cancel())
                                    .child("Cancel"),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Lg)
                                    .disabled(checking)
                                    .focusable_when_disabled(true)
                                    .on_click(move |_| is_checking.set(true))
                                    .child("Unlock"),
                            ),
                    ),
            )
    }
}

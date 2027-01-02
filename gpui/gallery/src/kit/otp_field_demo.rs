use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

const CODE_LENGTH: usize = 4;
const HALF_CODE_LENGTH: usize = CODE_LENGTH / 2;

fn code_slot_label_of(index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }
    let position = index + 1;
    Some(format!("Character {position} of {CODE_LENGTH}"))
}

pub struct OtpFieldDemo {
    key: Key,
}

component!(OtpFieldDemo);
ndekoui_gpui::default_new!(OtpFieldDemo);

#[allow(dead_code)]
impl OtpFieldDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OtpFieldDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_fit())
            .child(FieldLabel::new().child("Verification code"))
            .child(
                OtpField::new()
                    .length(CODE_LENGTH)
                    .children((0..CODE_LENGTH).flat_map(|index| {
                        Roots::new()
                            .when(index == HALF_CODE_LENGTH, |parent| {
                                parent.child(OtpFieldSeparator::new())
                            })
                            .child(
                                OtpFieldInput::new()
                                    .when_some(code_slot_label_of(index), |parent, aria_label| {
                                        parent.aria_label(aria_label)
                                    }),
                            )
                    })),
            )
            .child(FieldDescription::new().child("We sent it to lena@example.com"))
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};

const CODE_LENGTH: i32 = 4;

const SLOTS: [usize; 4] = [0, 1, 2, 3];

fn joined_slot_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

fn slot_label_of(index: i32) -> Option<String> {
    if index == 0 {
        return None;
    }
    let position = index + 1;
    Some(format!("Character {position} of {CODE_LENGTH}"))
}

pub struct Input44 {
    key: Key,
}

component!(Input44);
ndekoui_gpui::default_new!(Input44);

#[allow(dead_code)]
impl Input44 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input44 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let number_value = usize::try_from(CODE_LENGTH).unwrap_or_default();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Verification code"))
            .child(
                OtpField::new()
                    .look(Look::new().gap_0())
                    .length(number_value)
                    .children(SLOTS.into_iter().map(|index| {
                        OtpFieldInput::new()
                            .key(index)
                            .look(joined_slot_look())
                            .when_some(slot_label_of(index as i32), |parent, aria_label| {
                                parent.aria_label(aria_label)
                            })
                    })),
            )
    }
}

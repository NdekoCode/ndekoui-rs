use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

const CODE_LENGTH: i32 = 6;

const FIRST_GROUP: [usize; 3] = [0, 1, 2];

const SECOND_GROUP: [usize; 3] = [3, 4, 5];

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

struct SlotGroup {
    key: Key,
    slots: &'static [usize],
}

component!(SlotGroup);

impl SlotGroup {
    #[track_caller]
    pub fn new(slots: &'static [usize]) -> Self {
        Self {
            key: Key::here(),
            slots,
        }
    }
}

impl RenderOnce for SlotGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { slots, .. } = self;

        div()
            .look(Look::new().flex())
            .children(slots.iter().copied().map(|index| {
                OtpFieldInput::new()
                    .key(index)
                    .look(joined_slot_look())
                    .when_some(slot_label_of(index as i32), |parent, aria_label| {
                        parent.aria_label(aria_label)
                    })
            }))
    }
}

pub struct Input45 {
    key: Key,
}

component!(Input45);
ndekoui_gpui::default_new!(Input45);

#[allow(dead_code)]
impl Input45 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input45 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let number_value = usize::try_from(CODE_LENGTH).unwrap_or_default();
        let slots = &FIRST_GROUP;
        let slots_2 = &SECOND_GROUP;
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Verification code"))
            .child(
                OtpField::new()
                    .look(Look::new().gap_3())
                    .length(number_value)
                    .child(SlotGroup::new(slots))
                    .child(OtpFieldSeparator::new())
                    .child(SlotGroup::new(slots_2)),
            )
    }
}

use gpui::Role;
use ndekoui_gpui::character_limit::js_length;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::hooks::use_character_limit::{CharacterLimitOptions, use_character_limit};
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

use super::parts::sliding_count::{SlidingCount, direction_of};

const MAX_LENGTH: usize = 8;

fn character_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "character";
    }
    "characters"
}

pub struct Input35 {
    key: Key,
}

component!(Input35);
ndekoui_gpui::default_new!(Input35);

#[allow(dead_code)]
impl Input35 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input35 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let direction = use_signal(window, cx, || -1.0);
        let limit = use_character_limit(
            window,
            cx,
            CharacterLimitOptions {
                max_length: MAX_LENGTH,
                ..Default::default()
            },
        );
        let character_count = (limit.character_count)();
        let characters_left = MAX_LENGTH.saturating_sub(character_count);
        let character_word = character_word_of(characters_left);
        let change_code = {
            let direction = direction.clone();
            let limit = limit.clone();
            move |event: FormEvent| {
                let next_length = js_length(&event.value());
                let next_left = MAX_LENGTH.saturating_sub(next_length);
                let previous_count = *limit.character_count.peek();
                let previous = MAX_LENGTH.saturating_sub(previous_count);
                direction.set(direction_of(previous, next_left));
                limit.handle_change(&event);
            }
        };
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Promo code"))
            .child(
                Input::new()
                    .placeholder("SPRING24")
                    .value(limit.value.to_string())
                    .maxlength(MAX_LENGTH)
                    .on_input(change_code),
            )
            .child(
                FieldDescription::new()
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .data("aria-hidden", true)
                            .child(
                                div().look(Look::new().relative().flex().tabular()).child(
                                    SlidingCount::new()
                                        .look(Look::new().flex())
                                        .count(characters_left)
                                        .direction(direction()),
                                ),
                            )
                            .child(format!("{character_word} left")),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .role(Role::Status)
                            .child(format!("{characters_left} {character_word} left")),
                    ),
            )
    }
}

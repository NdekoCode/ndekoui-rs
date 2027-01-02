use gpui::Role;
use ndekoui_gpui::character_limit::js_length;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::hooks::use_character_limit::{CharacterLimitOptions, use_character_limit};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::parts::sliding_count::{SlidingCount, direction_of};

const MAX_LENGTH: usize = 50;

fn counter_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .flex()
        .items_center()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

pub struct Input34 {
    key: Key,
}

component!(Input34);
ndekoui_gpui::default_new!(Input34);

#[allow(dead_code)]
impl Input34 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input34 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let direction = use_signal(window, cx, || 1.0);
        let limit = use_character_limit(
            window,
            cx,
            CharacterLimitOptions {
                max_length: MAX_LENGTH,
                ..Default::default()
            },
        );
        let character_count = (limit.character_count)();
        let change_headline = {
            let direction = direction.clone();
            let limit = limit.clone();
            move |event: FormEvent| {
                let next_length = js_length(&event.value());
                let previous = *limit.character_count.peek();
                direction.set(direction_of(previous, next_length));
                limit.handle_change(&event);
            }
        };
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Headline"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pr(rems(3.5)))
                            .placeholder("Say what your team ships")
                            .value(limit.value.to_string())
                            .maxlength(MAX_LENGTH)
                            .on_input(change_headline),
                    )
                    .child(
                        div()
                            .look(counter_look())
                            .data("aria-hidden", true)
                            .child(
                                div().look(Look::new().relative().flex()).child(
                                    SlidingCount::new()
                                        .look(Look::new().flex())
                                        .count(character_count)
                                        .direction(direction()),
                                ),
                            )
                            .child(format!("/{MAX_LENGTH}")),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .role(Role::Status)
                            .child(format!("{character_count} of {MAX_LENGTH} characters used")),
                    ),
            )
    }
}

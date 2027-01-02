use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{DiceIcon, SlidersIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::model::Studio;

pub struct PromptBar {
    key: Key,
    studio: Signal<Studio>,
}

component!(PromptBar);

#[allow(dead_code)]
impl PromptBar {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for PromptBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let prompt = studio.read().prompt.clone();
        let error = studio.read().prompt_error.clone();
        let has_error = error.is_some();
        let is_running = studio.read().is_running();
        let cost = studio.read().cost_label();
        let send_on_enter = {
            let studio = studio.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                let is_new_line = event.keystroke.modifiers.shift;
                if !is_enter || is_new_line {
                    return;
                }
                prevent_default();
                studio.write().generate();
            }
        };
        let submit = {
            let studio = studio.clone();
            move |_: FormEvent| {
                prevent_default();
                studio.write().generate();
            }
        };
        control::form(
            submit,
            div()
                .look(
                    Look::new()
                        .surface_raised()
                        .mx_auto()
                        .flex()
                        .w_full()
                        .max_w(rems(42.0))
                        .flex_col()
                        .gap_1()
                        .rounded(theme().radius_2xl)
                        .p_2(),
                )
                .child(
                    html::tag().on_key_down(send_on_enter).child(
                        Textarea::new()
                            .look(
                                Look::new()
                                    .min_h(rems(3.5))
                                    .border_0()
                                    .bg(transparent_black())
                                    .px_2()
                                    .py_1p5()
                                    .shadow_none()
                                    .ring_width(px(0.0))
                                    .focus_visible(|look| look.ring_width(px(0.0)))
                                    .dark(|look| look.bg(transparent_black())),
                            )
                            .value(prompt)
                            .rows(2)
                            .aria_label("Describe the picture")
                            .aria_invalid(has_error)
                            .placeholder("Describe the picture")
                            .on_value_change({
                                let studio = studio.clone();
                                move |text: String| studio.write().change_prompt(text)
                            }),
                    ),
                )
                .child(
                    div()
                        .look(Look::new().px_2())
                        .child(ErrorPresence::new().error(error)),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_1())
                        .child(
                            Button::new()
                                .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Icon)
                                .aria_label("Settings")
                                .on_click({
                                    let studio = studio.clone();
                                    move |_| studio.write().is_settings_open = true
                                })
                                .child(SlidersIcon::new()),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Icon)
                                .aria_label("Fill in an idea")
                                .on_click({
                                    let studio = studio.clone();
                                    move |_| studio.write().take_idea()
                                })
                                .child(DiceIcon::new()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .px_1()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(cost),
                        )
                        .map(|parent| {
                            if is_running {
                                return parent.child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| studio.write().cancel())
                                        .child("Cancel"),
                                );
                            }
                            parent.child(
                                Button::new()
                                    .r#type("submit")
                                    .on_click(|_| {})
                                    .child("Draw"),
                            )
                        }),
                ),
        )
    }
}

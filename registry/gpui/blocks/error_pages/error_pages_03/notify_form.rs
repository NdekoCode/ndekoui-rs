use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::{ControlSize, focus_ring};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::session::{NotifyState, NotifyStatus};

fn edit_link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .mt_1()
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn still_style_look() -> Look {
    Look::new()
}

const fn submit_state_of(status: NotifyStatus) -> MorphState {
    match status {
        NotifyStatus::Idle => MorphState::Idle,
        NotifyStatus::Saving => MorphState::Busy,
        NotifyStatus::Confirmed => MorphState::Done,
    }
}

fn submit_labels() -> MorphLabels {
    MorphLabels::new("Notify me", "Saving", "Saved")
}

fn readonly_if(is_saving: bool) -> Option<bool> {
    if is_saving {
        return Some(true);
    }
    None
}

#[track_caller]
fn use_nudge_on_refusal(window: &mut Window, cx: &mut App, refusals: i32, hint_id: String) {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let seen_refusals = use_hook(window, cx, || CopyValue::new(refusals));
    use_reactive_effect(window, cx, (refusals,), move |(count,)| {
        let is_still = *should_reduce_motion.peek();
        let seen = seen_refusals.cloned();
        seen_refusals.set(count);
        let is_new_refusal = count > seen;
        if !is_new_refusal || is_still {
            return;
        }
        nudge_script(&hint_id);
    });
}

pub struct NotifyForm {
    key: Key,
    state: NotifyState,
    is_pressed: bool,
    on_type: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_edit: EventHandler<()>,
}

component!(NotifyForm);

#[allow(dead_code)]
impl NotifyForm {
    #[track_caller]
    pub fn new(state: NotifyState) -> Self {
        Self {
            key: Key::here(),
            state,
            is_pressed: false,
            on_type: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for NotifyForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            is_pressed,
            on_type,
            on_submit,
            on_edit,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let hint_id = use_id(window, cx);
        use_nudge_on_refusal(window, cx, state.refusals, hint_id.clone());
        let is_confirmed = state.status == NotifyStatus::Confirmed;
        let is_saving = state.status == NotifyStatus::Saving;
        let has_error = state.error.is_some();
        let error_text = state.error.unwrap_or_default();
        let address = state.email.trim().to_string();
        let label_for = field_id.clone();
        let submit = move |_: FormEvent| {
            prevent_default();
            on_submit.call(());
        };
        let done_look = cn([
            Look::new()
                .rounded(theme().radius_sm)
                .text_sm()
                .line_height(rems(1.25))
                .font_weight(FontWeight::MEDIUM),
            focus_ring(),
        ]);
        let edit_look = cn([edit_link_look(), focus_ring()]);
        AnimatedSize::new()
            .when(!is_confirmed, |parent| {
                parent.child(control::form(
                    submit,
                    div()
                        .look(Look::new().flex().flex_col().gap_2p5())
                        .child(
                            html::label()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .r#for(label_for)
                                .child("Email me when booking opens again"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .at_container(px(384.0), |look| look.flex_row()),
                                )
                                .child(
                                    Input::new()
                                        .look(
                                            Look::new()
                                                .at_container(px(384.0), |look| look.flex_1()),
                                        )
                                        .id(field_id)
                                        .data("notify-field", true)
                                        .r#type("email")
                                        .placeholder("you@clinic.com")
                                        .value(state.email.clone())
                                        .readonly(readonly_if(is_saving).is_some())
                                        .aria_invalid(has_error)
                                        .on_value_change(move |event| on_type.call(event))
                                        .size(ControlSize::Lg),
                                )
                                .child(
                                    MorphButton::new()
                                        .look(pressed_solid_of(is_pressed))
                                        .r#type("submit")
                                        .size(ButtonSize::Lg)
                                        .state(submit_state_of(state.status))
                                        .labels(submit_labels()),
                                ),
                        )
                        .map(|parent| {
                            if has_error {
                                return parent.child(
                                    html::tag()
                                        .look(cn([
                                            still_style_look(),
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        ]))
                                        .child(error_text)
                                        .carried(page::shaken(&hint_id)),
                                );
                            }
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("One email, then the address is deleted."),
                            )
                        }),
                ))
            })
            .when(is_confirmed, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_start()
                                .gap_2p5()
                                .transition(Moves::OPACITY, 200, Curve::Default)
                                .starting(|look| look.opacity(0.0)),
                        )
                        .child(
                            DrawnCheck::new()
                                .look(Look::new().mt_px())
                                .tone(DrawnCheckTone::Success)
                                .entrance(DrawnCheckEntrance::Draw)
                                .pace(DrawnCheckPace::Calm),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_w_0()
                                        .flex_col()
                                        .items_start()
                                        .gap_1(),
                                )
                                .child(
                                    html::tag()
                                        .look(done_look)
                                        .data("notify-done", true)
                                        .tabindex(-1)
                                        .child("You are on the list"),
                                )
                                .child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("We will email ")
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().foreground)
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(address),
                                        )
                                        .child(" once, when booking opens again."),
                                )
                                .child(
                                    html::button()
                                        .look(edit_look)
                                        .on_click(move |_| on_edit.call(()))
                                        .child("Use another address"),
                                ),
                        ),
                )
            })
    }
}

pub(super) fn nudge_script(hint_id: &str) {
    page::shake(hint_id);
}

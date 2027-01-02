use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BellIcon, PhoneIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber, country_of};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .gap_5()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(14.0)]))
}

fn screen_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .flex_col()
        .justify_end()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_3()
}

fn bubble_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_lg)
        .rounded_bl(theme().radius_sm)
        .p_2p5()
        .text_xs()
        .line_height(relative(1.625))
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

const FIRST_DIGITS: &str = "555013960";

fn languages() -> Vec<Segment> {
    vec![
        Segment::new("en", "English"),
        Segment::new("fr", "French"),
        Segment::new("es", "Spanish"),
    ]
}

fn reminder_of(language: &str) -> &'static str {
    match language {
        "fr" => "Rappel : votre rendez-vous est demain à 10 h 30. Répondez 1 pour confirmer.",
        "es" => "Recordatorio: su cita es mañana a las 10:30. Responda 1 para confirmar.",
        _ => "Reminder: your appointment is tomorrow at 10:30. Reply 1 to confirm.",
    }
}

fn late_note_of(language: &str) -> &'static str {
    match language {
        "fr" => "Le cabinet a 15 minutes de retard ce matin.",
        "es" => "La consulta lleva 15 minutos de retraso esta mañana.",
        _ => "The practice is running 15 minutes late this morning.",
    }
}

fn language_of(iso: &str) -> &'static str {
    match iso {
        "FR" | "BE" | "CI" | "CM" | "CD" | "SN" => "fr",
        "ES" | "AR" | "CL" | "CO" | "MX" => "es",
        _ => "en",
    }
}

fn receiver_text_of(phone: &PhoneNumber) -> String {
    if !phone.is_complete() {
        return "Type the whole number to see where it goes.".to_string();
    }
    let country = country_of(phone.iso).name;
    format!("{}, {country}", phone.international())
}

fn status_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved";
    }
    "Not saved yet"
}

pub struct PhoneInput03 {
    key: Key,
}

component!(PhoneInput03);
ndekoui_gpui::default_new!(PhoneInput03);

#[allow(dead_code)]
impl PhoneInput03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PhoneInput03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phone = use_signal(window, cx, || PhoneNumber::new("ES", FIRST_DIGITS));
        let language = use_signal(window, cx, || "es".to_string());
        let has_late_note = use_signal(window, cx, || true);
        let is_saved = use_signal(window, cx, || true);
        let receiver = receiver_text_of(&phone.read());
        let is_blocked = is_saved() || !phone.read().is_complete();
        let change_phone = {
            let is_saved = is_saved.clone();
            let language = language.clone();
            let phone = phone.clone();
            move |next: PhoneNumber| {
                let is_other_country = next.iso != phone.read().iso;
                if is_other_country {
                    language.set(language_of(next.iso).to_string());
                }
                phone.set(next);
                is_saved.set(false);
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Text reminders")
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Text reminders"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        "The country picks the language, you can still change it.",
                                    ),
                            ),
                    )
                    .child(
                        PhoneInput::new()
                            .label("Patient's phone")
                            .value(phone())
                            .on_value_change(move |next: PhoneNumber| change_phone(next)),
                    )
                    .child(
                        Segments::new()
                            .label("Language of the texts")
                            .value(language())
                            .segments(languages())
                            .on_value_change({
                                let is_saved = is_saved.clone();
                                let language = language.clone();
                                move |next: String| {
                                    language.set(next);
                                    is_saved.set(false);
                                }
                            }),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .text_size(px(13.0)),
                            )
                            .child("Tell the patient about delays")
                            .child(Switch::new().checked(has_late_note()).on_checked_change({
                                let has_late_note = has_late_note.clone();
                                let is_saved = is_saved.clone();
                                move |next: bool| {
                                    has_late_note.set(next);
                                    is_saved.set(false);
                                }
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(status_of(is_saved())),
                            )
                            .child(
                                Button::new()
                                    .disabled(is_blocked)
                                    .on_click(move |_| is_saved.set(true))
                                    .child("Save the reminders"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(screen_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mb_auto()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(PhoneIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                            .child(receiver),
                    )
                    .child(
                        div()
                            .id(format!("{language}-reminder"))
                            .look(bubble_look())
                            .child(
                                BellIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mr_1()
                                        .block()
                                        .size_3(),
                                ),
                            )
                            .child(reminder_of(&language.read())),
                    )
                    .when(has_late_note(), |parent| {
                        parent.child(
                            div()
                                .id(format!("{language}-late"))
                                .look(bubble_look())
                                .child(late_note_of(&language.read())),
                        )
                    }),
            )
    }
}

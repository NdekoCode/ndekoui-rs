use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BellIcon, PhoneIcon};

use crate::components::ui::button::Button;
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber, country_of};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

const CARD: &str = "bg-card hairline-ring ring-border grid w-full min-w-0 max-w-2xl gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:grid-cols-[1fr_14rem]";

const SCREEN: &str = "bg-foreground/[0.04] flex flex-col justify-end gap-2 rounded-xl p-3";

const BUBBLE: &str = "bg-card hairline-ring ring-border rounded-lg rounded-es-sm p-2.5 text-xs leading-relaxed text-pretty transition-[translate,opacity] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none";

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

#[component]
pub fn PhoneInput03() -> impl IntoView {
    let phone = RwSignal::new(PhoneNumber::new("ES", FIRST_DIGITS));
    let language = RwSignal::new("es".to_string());
    let has_late_note = RwSignal::new(true);
    let is_saved = RwSignal::new(true);
    let receiver = move || phone.with(receiver_text_of);
    let is_blocked =
        Signal::derive(move || is_saved.get() || !phone.with(PhoneNumber::is_complete));
    let change_phone = move |next: PhoneNumber| {
        let is_other_country = next.iso != phone.with_untracked(|phone| phone.iso);
        if is_other_country {
            language.set(language_of(next.iso).to_string());
        }
        phone.set(next);
        is_saved.set(false);
    };
    let reminder = move || {
        let language = language.get();
        let text = reminder_of(&language);
        view! {
            <p class=BUBBLE lang=language>
                <BellIcon class="text-muted-foreground me-1 inline size-3" />
                {text}
            </p>
        }
    };
    let late_note = move || {
        if !has_late_note.get() {
            return None;
        }
        let language = language.get();
        let text = late_note_of(&language);
        let bubble = view! {
            <p class=BUBBLE lang=language>
                {text}
            </p>
        };
        Some(bubble)
    };
    view! {
        <section aria-label="Text reminders" class=CARD>
            <div class="flex min-w-0 flex-col gap-4">
                <div>
                    <h3 class="text-sm font-medium">"Text reminders"</h3>
                    <p class="text-muted-foreground text-xs">
                        "The country picks the language, you can still change it."
                    </p>
                </div>
                <PhoneInput label="Patient's phone" value=phone on_value_change=change_phone />
                <Segments
                    label="Language of the texts"
                    value=language
                    segments=languages()
                    on_value_change=move |next: String| {
                        language.set(next);
                        is_saved.set(false);
                    }
                />
                <label class="flex items-center justify-between gap-3 text-[13px]">
                    "Tell the patient about delays"
                    <Switch
                        checked=has_late_note
                        on_checked_change=move |next: bool| {
                            has_late_note.set(next);
                            is_saved.set(false);
                        }
                    />
                </label>
                <div class="flex items-center justify-between gap-3">
                    <p aria-live="polite" class="text-muted-foreground text-xs">
                        {move || status_of(is_saved.get())}
                    </p>
                    <Button
                        disabled=is_blocked
                        on_click=move |_: ev::MouseEvent| is_saved.set(true)
                    >
                        "Save the reminders"
                    </Button>
                </div>
            </div>
            <div class=SCREEN>
                <p class="text-muted-foreground mb-auto flex items-center gap-1.5 text-xs text-pretty tabular-nums">
                    <PhoneIcon class="size-3.5 shrink-0" />
                    {receiver}
                </p>
                {reminder}
                {late_note}
            </div>
        </section>
    }
}

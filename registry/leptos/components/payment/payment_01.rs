use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::{CalendarDate, use_today};
use ndekoui_leptos::payment_card::{card_number_error, expiry_date_error, without_whitespace};

use crate::components::payment::parts::card::{
    CardGlyph, CardMark, EXAMPLE_CARD, card_of, code_after, code_error_of, expiry_after,
    number_after,
};
use crate::components::payment::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::status_orb::StatusOrbTone;

const SAVE_MS: u64 = 1200;

const FACE: &str = "bg-primary text-primary-foreground absolute inset-0 flex flex-col rounded-xl p-5 backface-hidden inset-ring inset-ring-white/10";

const CARD: &str = "relative aspect-[1.586] w-full transition-[rotate] duration-500 ease-(--ease-out-strong) transform-3d motion-reduce:duration-0";

#[derive(Clone, Debug, PartialEq)]
struct Errors {
    number: Option<String>,
    name: Option<String>,
    expiry: Option<String>,
    code: Option<String>,
}

impl Errors {
    fn is_clear(&self) -> bool {
        let is_card_clear = self.number.is_none() && self.name.is_none();
        let is_rest_clear = self.expiry.is_none() && self.code.is_none();
        is_card_clear && is_rest_clear
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Draft {
    number: String,
    name: String,
    expiry: String,
    code: String,
}

fn errors_of(draft: &Draft, today: Option<CalendarDate>) -> Errors {
    let is_nameless = draft.name.trim().is_empty();
    let expiry_error = today.and_then(|today| expiry_date_error(&draft.expiry, today));
    Errors {
        number: card_number_error(&draft.number).map(str::to_string),
        name: is_nameless.then(|| "Enter the name on the card".to_string()),
        expiry: expiry_error.map(str::to_string),
        code: code_error_of(&draft.code, &draft.number),
    }
}

fn shown_error(error: Option<String>, has_tried: bool) -> Option<String> {
    error.filter(|_| has_tried)
}

fn padded_number_of(number: &str) -> String {
    let mut shown: Vec<char> = "•••• •••• •••• ••••".chars().collect();
    for (index, character) in number.chars().enumerate() {
        if index < shown.len() {
            shown[index] = character;
            continue;
        }
        shown.push(character);
    }
    shown.into_iter().collect()
}

fn text_or(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    trimmed.to_string()
}

fn turn_of(is_turned: bool) -> &'static str {
    if is_turned {
        return "rotate-y-180";
    }
    "rotate-y-0"
}

fn ending_of(number: &str) -> String {
    let digits = without_whitespace(number);
    let skipped = digits.chars().count().saturating_sub(4);
    digits.chars().skip(skipped).collect()
}

fn card_preview(draft: RwSignal<Draft>, is_turned: RwSignal<bool>) -> impl IntoView {
    let card_class = move || cn(&[CARD, turn_of(is_turned.get())]);
    let number = move || padded_number_of(&draft.get().number);
    let name = move || text_or(&draft.get().name, "Name on card");
    let expiry = move || text_or(&draft.get().expiry, "MM / YY");
    let code = move || text_or(&draft.get().code, "•••");
    let card = Memo::new(move |_| card_of(&draft.get().number));
    let mark = move || {
        let card = card.get()?;
        Some(view! { <CardMark card=card class="h-6 w-9" /> })
    };
    view! {
        <div aria-hidden="true" class="mx-auto w-full max-w-80 perspective-distant">
            <div class=card_class>
                <div class=FACE>
                    <div class="flex items-start justify-between">
                        <span class="h-7 w-9 rounded-md bg-white/25 inset-ring inset-ring-white/20"></span>
                        {mark}
                    </div>
                    <p class="mt-auto font-mono text-base whitespace-nowrap tabular-nums sm:text-lg">
                        {number}
                    </p>
                    <div class="mt-3 flex items-end justify-between gap-4 text-xs">
                        <span class="min-w-0 truncate">{name}</span>
                        <span class="shrink-0 tabular-nums">{expiry}</span>
                    </div>
                </div>
                <div class=cn(&[FACE, "rotate-y-180 px-0"])>
                    <span class="h-9 w-full bg-black/40"></span>
                    <div class="mt-4 flex items-center justify-end gap-3 px-5 text-xs">
                        <span class="opacity-80">"Security code"</span>
                        <span class="rounded-md bg-white px-2.5 py-1 font-mono text-black tabular-nums">
                            {code}
                        </span>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn Payment01() -> impl IntoView {
    let draft = RwSignal::new(Draft::default());
    let is_turned = RwSignal::new(false);
    let has_tried = RwSignal::new(false);
    let is_saving = RwSignal::new(false);
    let is_saved = RwSignal::new(false);
    let today = use_today();
    let errors = Memo::new(move |_| errors_of(&draft.get(), today.get()));
    let number_error = Signal::derive(move || shown_error(errors.get().number, has_tried.get()));
    let name_error = Signal::derive(move || shown_error(errors.get().name, has_tried.get()));
    let expiry_error = Signal::derive(move || shown_error(errors.get().expiry, has_tried.get()));
    let code_error = Signal::derive(move || shown_error(errors.get().code, has_tried.get()));
    let has_number_error = Signal::derive(move || number_error.get().is_some());
    let has_name_error = Signal::derive(move || name_error.get().is_some());
    let has_expiry_error = Signal::derive(move || expiry_error.get().is_some());
    let has_code_error = Signal::derive(move || code_error.get().is_some());
    let number = Signal::derive(move || draft.get().number);
    let name = Signal::derive(move || draft.get().name);
    let expiry = Signal::derive(move || draft.get().expiry);
    let code = Signal::derive(move || draft.get().code);
    let card = Signal::derive(move || card_of(&draft.get().number));
    let state = Signal::derive(move || morph_state_of(is_saving.get()));

    use_work(is_saving, SAVE_MS, move || is_saved.set(true));

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        has_tried.set(true);
        if errors.get_untracked().is_clear() {
            is_saving.set(true);
        }
    };
    let restart = Callback::new(move |_: ev::MouseEvent| {
        draft.set(Draft::default());
        has_tried.set(false);
        is_saved.set(false);
    });
    let change_number =
        move |typed: String| draft.update(|draft| draft.number = number_after(&typed));
    let change_name = move |typed: String| draft.update(|draft| draft.name = typed);
    let change_expiry = move |typed: String| {
        draft.update(|draft| draft.expiry = expiry_after(&typed, &draft.expiry));
    };
    let change_code = move |typed: String| {
        draft.update(|draft| draft.code = code_after(&typed, &draft.number));
    };

    let form = move || {
        view! {
            {card_preview(draft, is_turned)}
            <form class="flex flex-col gap-3.5" novalidate=true on:submit=submit>
                <Field invalid=has_number_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Card number"</FieldLabel>
                    <div class="relative">
                        <Input
                            attr:inputmode="numeric"
                            attr:autocomplete="cc-number"
                            attr:placeholder="1234 1234 1234 1234"
                            class="pe-10 tabular-nums"
                            value=number
                            on_value_change=change_number
                        />
                        <span class="pointer-events-none absolute inset-y-0 end-3 flex items-center">
                            <CardGlyph card=card />
                        </span>
                    </div>
                    <ErrorPresence error=number_error />
                </Field>
                <Field invalid=has_name_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Name on card"</FieldLabel>
                    <Input
                        attr:autocomplete="cc-name"
                        attr:placeholder="Ines Varga"
                        value=name
                        on_value_change=change_name
                    />
                    <ErrorPresence error=name_error />
                </Field>
                <div class="grid grid-cols-2 items-start gap-3">
                    <Field invalid=has_expiry_error class="gap-0">
                        <FieldLabel class="mb-1.5">"Expiry date"</FieldLabel>
                        <Input
                            attr:inputmode="numeric"
                            attr:autocomplete="cc-exp"
                            attr:placeholder="MM / YY"
                            class="tabular-nums"
                            value=expiry
                            on_value_change=change_expiry
                        />
                        <ErrorPresence error=expiry_error />
                    </Field>
                    <Field invalid=has_code_error class="gap-0">
                        <FieldLabel class="mb-1.5">"Security code"</FieldLabel>
                        <Input
                            attr:inputmode="numeric"
                            attr:autocomplete="cc-csc"
                            attr:placeholder="123"
                            class="tabular-nums"
                            value=code
                            on:focus=move |_| is_turned.set(true)
                            on:blur=move |_| is_turned.set(false)
                            on_value_change=change_code
                        />
                        <ErrorPresence error=code_error />
                    </Field>
                </div>
                <MorphButton
                    r#type="submit"
                    state=state
                    labels=MorphLabels::new("Add card", "Checking the card", "Card added")
                    size=ButtonSize::Lg
                    class="w-full"
                />
            </form>
        }
    };
    let body = move || {
        if !is_saved.get() {
            return form().into_any();
        }
        let ending = ending_of(&draft.get_untracked().number);
        let words = format!("The card ending in {ending} is ready to use.");
        view! {
            <Outcome tone=StatusOrbTone::Success title="Card added" text=words>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Add another card"
                </Button>
            </Outcome>
        }
        .into_any()
    };
    let hint = Signal::derive(move || {
        let is_open = !is_saved.get();
        is_open.then(|| format!("Try {EXAMPLE_CARD}, any future date and any code."))
    });

    view! {
        <Panel title="Add a card" hint=hint>
            {body}
        </Panel>
    }
}

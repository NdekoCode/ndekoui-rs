use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::payment::parts::confirm::Confirm;
use crate::components::payment::parts::money::{cents_of, money_of, money_text_of, number_from};
use crate::components::payment::parts::panel::{Panel, morph_state_of, use_work};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::switch::Switch;

const CREATE_MS: u64 = 800;

const LONGEST_NOTE: usize = 48;

fn slug_of(note: &str) -> String {
    let mut slug = String::new();
    for character in note.trim().to_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            continue;
        }
        let needs_dash = !slug.is_empty() && !slug.ends_with('-');
        if needs_dash {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

fn link_of(note: &str, amount: &str, is_reusable: bool) -> String {
    let slug = slug_of(note);
    let cents = cents_of(number_from(amount));
    let kind = kind_of(is_reusable);
    format!("https://pay.marram.example/{kind}/{slug}-{cents}")
}

fn kind_of(is_reusable: bool) -> &'static str {
    if is_reusable {
        return "open";
    }
    "once"
}

fn uses_words_of(is_reusable: bool) -> &'static str {
    if is_reusable {
        return "Anyone with the link can pay, as often as they like.";
    }
    "Closes by itself after the first payment."
}

fn problem_of(note: &str, amount: &str) -> Option<&'static str> {
    if slug_of(note).is_empty() {
        return Some("Say what the payment is for");
    }
    let has_amount = number_from(amount) >= 1.0;
    (!has_amount).then_some("Ask for at least $1.00")
}

fn qr_label_of(note: &str) -> String {
    format!("QR code of the payment link for {}", note.trim())
}

#[component]
pub fn Payment10() -> impl IntoView {
    let note = RwSignal::new("Portrait session".to_string());
    let amount = RwSignal::new("120".to_string());
    let is_reusable = RwSignal::new(false);
    let is_creating = RwSignal::new(false);
    let link = RwSignal::new(None::<String>);
    let is_asking = RwSignal::new(false);
    let switch_id = StoredValue::new(use_id());
    let problem = move || problem_of(&note.get(), &amount.get());
    let has_problem = Signal::derive(move || problem().is_some());
    let state = Signal::derive(move || morph_state_of(is_creating.get()));
    let labels = Signal::derive(move || {
        let idle_label = problem().unwrap_or("Create the link");
        MorphLabels::new(idle_label, "Creating the link", "Created")
    });
    let uses_words = move || uses_words_of(is_reusable.get());

    use_work(is_creating, CREATE_MS, move || {
        let next = link_of(
            &note.get_untracked(),
            &amount.get_untracked(),
            is_reusable.get_untracked(),
        );
        link.set(Some(next));
    });

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if !has_problem.get_untracked() {
            is_creating.set(true);
        }
    };
    let ask = Callback::new(move |_: ev::MouseEvent| is_asking.set(true));
    let form = move || {
        view! {
            <form class="flex flex-col gap-4" on:submit=submit>
                <Field class="gap-1.5">
                    <FieldLabel>"What is it for"</FieldLabel>
                    <Input
                        attr:maxlength=LONGEST_NOTE.to_string()
                        attr:autocomplete="off"
                        value=note
                        on_value_change=move |next: String| note.set(next)
                    />
                </Field>
                <Field class="gap-1.5">
                    <FieldLabel>"Amount in dollars"</FieldLabel>
                    <Input
                        attr:inputmode="decimal"
                        attr:autocomplete="off"
                        attr:placeholder="0.00"
                        class="tabular-nums"
                        value=amount
                        on_value_change=move |typed: String| amount.set(money_text_of(&typed))
                    />
                </Field>
                <div class="flex items-center justify-between gap-3">
                    <div class="flex min-w-0 flex-col gap-1">
                        <Label attr:r#for=switch_id.get_value()>"Can be paid many times"</Label>
                        <span class="text-muted-foreground text-xs text-pretty">{uses_words}</span>
                    </div>
                    <Switch
                        id=switch_id.get_value()
                        checked=is_reusable
                        on_checked_change=move |next: bool| is_reusable.set(next)
                    />
                </div>
                <MorphButton
                    r#type="submit"
                    state=state
                    labels=labels
                    size=ButtonSize::Lg
                    class="w-full"
                    disabled=has_problem
                />
            </form>
        }
    };
    let link_view = move |link: String| {
        let price = money_of(number_from(&amount.get_untracked()));
        let note = note.get_untracked();
        let shown_link = link.clone();
        let copied_link = link.clone();
        view! {
            <div class="flex flex-col items-center gap-3 transition-opacity duration-200 starting:opacity-0">
                <QrCode value=link label=qr_label_of(&note) class="size-44" />
                <div class="flex flex-col items-center gap-0.5 text-center">
                    <span class="text-2xl font-semibold tabular-nums">{price}</span>
                    <span class="text-muted-foreground text-[13px] text-pretty">{note}</span>
                </div>
            </div>
            <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 ps-3 pe-1.5">
                <span class="min-w-0 flex-1 truncate font-mono text-xs">{shown_link}</span>
                <CopyButton text=copied_link label="Copy the payment link" />
            </div>
            <p class="text-muted-foreground text-xs">{uses_words}</p>
            <Button variant=ButtonVariant::Outline class="w-full" on_click=ask>
                "Close this link"
            </Button>
        }
    };
    let body = move || match link.get() {
        Some(link) => link_view(link).into_any(),
        None => form().into_any(),
    };

    view! {
        <Panel
            title="Payment link"
            hint="Send it in a message or show the code at the counter."
            class="max-w-sm"
        >
            {body}
            <Confirm
                is_open=is_asking
                title="Close this link?"
                text="People who open it will see that it is closed. You cannot open the same link again."
                action="Close the link"
                on_close=move |_: ()| is_asking.set(false)
                on_confirm=move |_: ()| link.set(None)
            />
        </Panel>
    }
}

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_id;

use crate::components::lib::brand_logos::BrandLogo;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::Card;
use super::session::{BillingAction, BillingState, CardErrors, CardField};
use super::settings_frame::{ErrorLine, SURFACE, described_by_of};

const CARD_FACE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.06] relative flex aspect-[86/54] w-40 shrink-0 flex-col justify-between rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.06),0_4px_12px_-4px_rgb(0_0_0/0.08)]";

fn save_labels() -> MorphLabels {
    MorphLabels::new("Save card", "Checking", "Saved")
}

fn save_state_of(is_saving: bool) -> MorphState {
    if is_saving {
        return MorphState::Busy;
    }
    MorphState::Idle
}

/// A card face drawn with the page's own materials: the network's mark, a chip, the last digits.
#[component]
fn CardFace(card: Memo<Card>) -> impl IntoView {
    let brand_key = Signal::derive(move || card.get().brand.name().to_string());
    let brand = Signal::derive(move || card.get().brand.slug());
    let last4 = Signal::derive(move || card.get().last4);
    let expiry = Signal::derive(move || card.get().expiry);
    view! {
        <div aria-hidden="true" class=CARD_FACE>
            <div class="flex items-start justify-between">
                <span class="keycap-3d h-5 w-7 rounded-[5px]"></span>
                <Swap swap_key=brand_key>
                    <BrandLogo brand=brand class="size-7" />
                </Swap>
            </div>
            <div class="flex items-end justify-between gap-2 font-mono text-[11px] tabular-nums">
                <span class="flex items-center gap-1">
                    <span class="text-muted-foreground">"••••"</span>
                    <Swap swap_key=last4>{move || last4.get()}</Swap>
                </span>
                <Swap swap_key=expiry class="text-muted-foreground">
                    {move || expiry.get()}
                </Swap>
            </div>
        </div>
    }
}

#[component]
fn CardInput(
    field: CardField,
    label: &'static str,
    value: Signal<String>,
    errors: Signal<CardErrors>,
    attempts: Signal<u32>,
    placeholder: &'static str,
    autocomplete: &'static str,
    max_length: u32,
    is_locked: Signal<bool>,
    on_action: Callback<BillingAction>,
) -> impl IntoView {
    let input_id = use_id();
    let label_for = input_id.clone();
    let error_id = use_id();
    let described_id = error_id.clone();
    let error = Signal::derive(move || errors.with(|errors| errors.of(field)));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let described_by = Signal::derive(move || described_by_of(has_error.get(), &described_id));
    let type_value = Callback::new(move |value: String| {
        on_action.run(BillingAction::CardTyped { field, value });
    });
    view! {
        <div class="flex min-w-0 flex-col gap-1.5">
            <Label attr:r#for=label_for>{label}</Label>
            <Input
                id=input_id
                attr:data-card-field=field.value()
                value=value
                attr:inputmode="numeric"
                attr:autocomplete=autocomplete
                attr:placeholder=placeholder
                attr:maxlength=max_length.to_string()
                attr:spellcheck="false"
                attr:readonly=is_locked
                attr:aria-invalid=move || has_error.get().to_string()
                aria_describedby=described_by
                on_value_change=type_value
                class="font-mono"
            />
            <ErrorLine id=error_id error=error attempts=attempts />
        </div>
    }
}

#[component]
fn CardForm(
    state: Signal<BillingState>,
    on_action: Callback<BillingAction>,
    on_save: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let is_saving = Signal::derive(move || state.with(|state| state.is_saving_card));
    let errors = Signal::derive(move || state.with(|state| state.card_errors.clone()));
    let attempts = Signal::derive(move || state.with(|state| state.card_attempts));
    let number = Signal::derive(move || state.with(|state| state.card_draft.number.clone()));
    let expiry = Signal::derive(move || state.with(|state| state.card_draft.expiry.clone()));
    let cvc = Signal::derive(move || state.with(|state| state.card_draft.cvc.clone()));
    let save_state = Signal::derive(move || save_state_of(is_saving.get()));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_save.run(());
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.run(());
    };
    view! {
        <form
            novalidate=true
            on:submit=submit
            on:keydown=close_on_escape
            class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3"
        >
            <div class="grid gap-3 @lg:grid-cols-[minmax(0,1fr)_6.5rem_6rem]">
                <CardInput
                    field=CardField::Number
                    label="Card number"
                    value=number
                    placeholder="1234 1234 1234 1234"
                    autocomplete="cc-number"
                    max_length=23
                    errors=errors
                    attempts=attempts
                    is_locked=is_saving
                    on_action=on_action
                />
                <CardInput
                    field=CardField::Expiry
                    label="Expiry"
                    value=expiry
                    placeholder="MM/YY"
                    autocomplete="cc-exp"
                    max_length=7
                    errors=errors
                    attempts=attempts
                    is_locked=is_saving
                    on_action=on_action
                />
                <CardInput
                    field=CardField::Cvc
                    label="Security code"
                    value=cvc
                    placeholder="123"
                    autocomplete="cc-csc"
                    max_length=4
                    errors=errors
                    attempts=attempts
                    is_locked=is_saving
                    on_action=on_action
                />
            </div>
            <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                <p class="text-muted-foreground min-w-0 flex-1 basis-48 text-xs text-pretty">
                    "A sample form: what you type never leaves this page"
                </p>
                <div class="flex gap-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_saving
                        on_click=move |_| on_close.run(())
                    >
                        "Close"
                    </Button>
                    <MorphButton
                        r#type="submit"
                        size=ButtonSize::Sm
                        state=save_state
                        labels=save_labels()
                    />
                </div>
            </div>
        </form>
    }
}

#[component]
pub fn PaymentMethod(
    state: Signal<BillingState>,
    on_action: Callback<BillingAction>,
    on_toggle: Callback<()>,
    on_save: Callback<()>,
) -> impl IntoView {
    let card = Memo::new(move |_| state.with(|state| state.card.clone()));
    let is_editing = Memo::new(move |_| state.with(|state| state.is_editing_card));
    let is_saving = Signal::derive(move || state.with(|state| state.is_saving_card));
    let summary = Signal::derive(move || {
        card.with(|card| format!("{} ending in {}", card.brand.name(), card.last4))
    });
    let expiry_line = move || {
        card.with(|card| {
            format!(
                "Expires {}. Pays every invoice of the workspace",
                card.expiry
            )
        })
    };
    let editing_expanded = move || is_editing.get().to_string();
    let surface_class = cn(&[SURFACE, "flex flex-col gap-4 p-4 @xl:p-5"]);
    view! {
        <div class=surface_class>
            <div class="flex flex-wrap items-center gap-4">
                <CardFace card=card />
                <div class="flex min-w-0 flex-1 basis-40 flex-col gap-0.5">
                    <p class="flex text-[13px] font-medium">
                        <Swap swap_key=summary>{move || summary.get()}</Swap>
                    </p>
                    <p class="text-muted-foreground text-xs text-pretty">{expiry_line}</p>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:data-update-card="true"
                    attr:aria-expanded=editing_expanded
                    disabled=is_saving
                    on_click=move |_| on_toggle.run(())
                >
                    "Update card"
                </Button>
            </div>
            <Fold open=is_editing>
                <CardForm state=state on_action=on_action on_save=on_save on_close=on_toggle />
            </Fold>
        </div>
    }
}

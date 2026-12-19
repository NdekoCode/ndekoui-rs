use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_id;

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
fn CardFace(card: Card) -> Element {
    let brand = card.brand;
    rsx! {
        div { "aria-hidden": "true", class: CARD_FACE,
            div { class: "flex items-start justify-between",
                span { class: "keycap-3d h-5 w-7 rounded-[5px]" }
                Swap { swap_key: brand.name(),
                    BrandLogo { brand: brand.slug(), class: "size-7" }
                }
            }
            div { class: "flex items-end justify-between gap-2 font-mono text-[11px] tabular-nums",
                span { class: "flex items-center gap-1",
                    span { class: "text-muted-foreground", "••••" }
                    Swap { swap_key: card.last4.clone(), "{card.last4}" }
                }
                Swap {
                    swap_key: card.expiry.clone(),
                    class: "text-muted-foreground",
                    "{card.expiry}"
                }
            }
        }
    }
}

#[component]
fn CardInput(
    field: CardField,
    label: &'static str,
    value: String,
    errors: CardErrors,
    attempts: u32,
    placeholder: &'static str,
    autocomplete: &'static str,
    max_length: u32,
    is_locked: bool,
    on_action: EventHandler<BillingAction>,
) -> Element {
    let input_id = use_id();
    let label_for = input_id.clone();
    let error_id = use_id();
    let error = errors.of(field);
    let has_error = error.is_some();
    let described_by = described_by_of(has_error, &error_id);
    let max_length_text = max_length.to_string();
    rsx! {
        div { class: "flex min-w-0 flex-col gap-1.5",
            Label { r#for: label_for, "{label}" }
            Input {
                id: input_id,
                "data-card-field": field.value(),
                value,
                inputmode: "numeric",
                autocomplete,
                placeholder,
                maxlength: max_length_text,
                "spellcheck": "false",
                readonly: is_locked,
                aria_invalid: "{has_error}",
                "aria-describedby": described_by,
                on_value_change: move |value: String| {
                    on_action
                        .call(BillingAction::CardTyped {
                            field,
                            value,
                        })
                },
                class: "font-mono",
            }
            ErrorLine { id: error_id, error, attempts }
        }
    }
}

#[component]
fn CardForm(
    state: BillingState,
    on_action: EventHandler<BillingAction>,
    on_save: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let draft = state.card_draft.clone();
    let is_saving = state.is_saving_card;
    let errors = state.card_errors.clone();
    let attempts = state.card_attempts;
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_save.call(());
    };
    let close_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.call(());
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            onkeydown: close_on_escape,
            class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3",
            div { class: "grid gap-3 @lg:grid-cols-[minmax(0,1fr)_6.5rem_6rem]",
                CardInput {
                    field: CardField::Number,
                    label: "Card number",
                    value: draft.number,
                    placeholder: "1234 1234 1234 1234",
                    autocomplete: "cc-number",
                    max_length: 23,
                    errors: errors.clone(),
                    attempts,
                    is_locked: is_saving,
                    on_action,
                }
                CardInput {
                    field: CardField::Expiry,
                    label: "Expiry",
                    value: draft.expiry,
                    placeholder: "MM/YY",
                    autocomplete: "cc-exp",
                    max_length: 7,
                    errors: errors.clone(),
                    attempts,
                    is_locked: is_saving,
                    on_action,
                }
                CardInput {
                    field: CardField::Cvc,
                    label: "Security code",
                    value: draft.cvc,
                    placeholder: "123",
                    autocomplete: "cc-csc",
                    max_length: 4,
                    errors,
                    attempts,
                    is_locked: is_saving,
                    on_action,
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                p { class: "text-muted-foreground min-w-0 flex-1 basis-48 text-xs text-pretty",
                    "A sample form: what you type never leaves this page"
                }
                div { class: "flex gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: is_saving,
                        onclick: move |_| on_close.call(()),
                        "Close"
                    }
                    MorphButton {
                        r#type: "submit",
                        size: ButtonSize::Sm,
                        state: save_state_of(is_saving),
                        labels: save_labels(),
                    }
                }
            }
        }
    }
}

#[component]
pub fn PaymentMethod(
    state: BillingState,
    on_action: EventHandler<BillingAction>,
    on_toggle: EventHandler<()>,
    on_save: EventHandler<()>,
) -> Element {
    let card = state.card.clone();
    let summary = format!("{} ending in {}", card.brand.name(), card.last4);
    let expiry_line = format!(
        "Expires {}. Pays every invoice of the workspace",
        card.expiry
    );
    let surface_class = cn(&[SURFACE, "flex flex-col gap-4 p-4 @xl:p-5"]);
    rsx! {
        div { class: surface_class,
            div { class: "flex flex-wrap items-center gap-4",
                CardFace { card }
                div { class: "flex min-w-0 flex-1 basis-40 flex-col gap-0.5",
                    p { class: "flex text-[13px] font-medium",
                        Swap { swap_key: summary.clone(), "{summary}" }
                    }
                    p { class: "text-muted-foreground text-xs text-pretty", "{expiry_line}" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "data-update-card": "true",
                    aria_expanded: "{state.is_editing_card}",
                    disabled: state.is_saving_card,
                    onclick: move |_| on_toggle.call(()),
                    "Update card"
                }
            }
            Fold { open: state.is_editing_card,
                CardForm {
                    state: state.clone(),
                    on_action,
                    on_save,
                    on_close: on_toggle,
                }
            }
        }
    }
}

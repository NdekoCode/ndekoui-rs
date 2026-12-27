use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowUpDownIcon;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::choice_menu::ChoiceMenu;
use super::data::TOKENS;
use super::model::Wallet;
use super::parts::{DetailRow, PageCard, token_choices};

#[component]
pub fn SwapPage(wallet: RwSignal<Wallet>) -> impl IntoView {
    let from = Memo::new(move |_| wallet.with(|wallet| wallet.swap_from));
    let to = Memo::new(move |_| wallet.with(|wallet| wallet.swap_to));
    let from_symbol = Signal::derive(move || TOKENS[from.get()].symbol.to_string());
    let to_symbol = Signal::derive(move || TOKENS[to.get()].symbol.to_string());
    let amount = Signal::derive(move || wallet.with(|wallet| wallet.swap_amount.clone()));
    let error = Signal::derive(move || wallet.with(|wallet| wallet.swap_error.clone()));
    let is_invalid = Signal::derive(move || error.get().is_some());
    let quote = Memo::new(move |_| wallet.with(Wallet::swap_quote));
    let rate = Signal::derive(move || quote.get().rate);
    let fee = Signal::derive(move || quote.get().fee);
    let from_holding = move || wallet.with(|wallet| wallet.holding_label(from.get()));
    let to_holding = move || wallet.with(|wallet| wallet.holding_label(to.get()));
    let choices = Signal::derive(token_choices);
    let pick_from = Callback::new(move |symbol: String| {
        wallet.update(|wallet| wallet.pick_from(&symbol));
    });
    let pick_to = Callback::new(move |symbol: String| {
        wallet.update(|wallet| wallet.pick_to(&symbol));
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        wallet.update(Wallet::swap);
    };
    view! {
        <PageCard title="Swap" line="Trade one token for another at the shown rate.">
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <div class="flex flex-col items-center gap-1">
                    <div class="bg-foreground/[0.03] w-full rounded-lg p-3">
                        <Field invalid=is_invalid class="gap-0">
                            <FieldLabel class="mb-1.5">"You pay"</FieldLabel>
                            <div class="flex gap-2">
                                <Input
                                    value=amount
                                    attr:placeholder="0"
                                    attr:inputmode="decimal"
                                    attr:autocomplete="off"
                                    class="tabular-nums"
                                    on_value_change=move |text: String| {
                                        wallet.update(|wallet| wallet.change_swap_amount(text));
                                    }
                                />
                                <ChoiceMenu
                                    label="Token you pay with"
                                    value=from_symbol
                                    choices=choices
                                    on_change=pick_from
                                    class="w-28 shrink-0"
                                />
                            </div>
                            <ErrorPresence error=error />
                        </Field>
                        <p class="text-muted-foreground mt-1.5 text-xs tabular-nums">
                            "You hold " {from_holding}
                        </p>
                    </div>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        attr:aria-label="Swap the two tokens"
                        on_click=move |_| wallet.update(Wallet::flip)
                        class="z-10 -my-3"
                    >
                        <ArrowUpDownIcon />
                    </Button>
                    <div class="bg-foreground/[0.03] w-full rounded-lg p-3">
                        <p class="mb-1.5 text-[13px] font-medium">"You get"</p>
                        <div class="flex items-center gap-2">
                            <output class="min-w-0 flex-1 truncate text-lg font-semibold tabular-nums">
                                {move || quote.get().gets_text}
                            </output>
                            <ChoiceMenu
                                label="Token you get"
                                value=to_symbol
                                choices=choices
                                on_change=pick_to
                                class="w-28 shrink-0"
                            />
                        </div>
                        <p class="text-muted-foreground mt-1.5 text-xs tabular-nums">
                            "You hold " {to_holding}
                        </p>
                    </div>
                </div>
                <dl class="flex flex-col gap-1.5">
                    <DetailRow label="Rate" value=rate />
                    <DetailRow label="Fees, included" value=fee />
                </dl>
                <Button r#type="submit" class="w-full">
                    "Swap"
                </Button>
            </form>
        </PageCard>
    }
}

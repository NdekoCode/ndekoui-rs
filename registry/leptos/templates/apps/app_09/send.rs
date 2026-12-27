use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CircleCheckIcon;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::choice_menu::ChoiceMenu;
use super::data::{NETWORK_NAME, PEOPLE, TOKENS};
use super::format::{money_of, short_address_of};
use super::model::{Page, SPEEDS, SendStep, Wallet};
use super::parts::{DetailRow, PageCard, token_choices};

pub fn speed_segments() -> Vec<Segment> {
    let speeds = SPEEDS.into_iter();
    let segments = speeds.map(|speed| Segment::new(speed.id(), speed.label()));
    segments.collect()
}

#[component]
fn SendForm(wallet: RwSignal<Wallet>) -> impl IntoView {
    let address = Signal::derive(move || wallet.with(|wallet| wallet.address.clone()));
    let address_error = Signal::derive(move || wallet.with(|wallet| wallet.address_error.clone()));
    let has_address_error = Signal::derive(move || address_error.get().is_some());
    let amount = Signal::derive(move || wallet.with(|wallet| wallet.amount.clone()));
    let amount_error = Signal::derive(move || wallet.with(|wallet| wallet.amount_error.clone()));
    let has_amount_error = Signal::derive(move || amount_error.get().is_some());
    let symbol = Signal::derive(move || {
        let token = wallet.with(|wallet| wallet.token);
        TOKENS[token].symbol.to_string()
    });
    let holding = move || wallet.with(|wallet| wallet.holding_label(wallet.token));
    let worth = move || wallet.with(Wallet::amount_worth);
    let speed = Memo::new(move |_| wallet.with(|wallet| wallet.speed));
    let speed_id = Signal::derive(move || speed.get().id().to_string());
    let choices = Signal::derive(token_choices);
    let segments = Signal::derive(speed_segments);
    let pick_token = Callback::new(move |symbol: String| {
        wallet.update(|wallet| wallet.pick_token(&symbol));
    });
    let change_speed = Callback::new(move |id: String| {
        wallet.update(|wallet| wallet.change_speed(&id));
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        wallet.update(Wallet::review);
    };
    let people = PEOPLE
        .iter()
        .map(|person| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Secondary
                    size=ButtonSize::Sm
                    on_click=move |_| {
                        wallet.update(|wallet| wallet.change_address(person.address.to_string()));
                    }
                >
                    <Avatar seed=person.name class="size-4" />
                    {person.name}
                </Button>
            }
        })
        .collect_view();
    view! {
        <form novalidate=true on:submit=submit class="flex flex-col gap-5">
            <Field invalid=has_address_error class="gap-0">
                <FieldLabel class="mb-1.5">"To"</FieldLabel>
                <Input
                    value=address
                    attr:placeholder="vy1"
                    attr:autocomplete="off"
                    attr:spellcheck="false"
                    on_value_change=move |text: String| {
                        wallet.update(|wallet| wallet.change_address(text));
                    }
                />
                <ErrorPresence error=address_error />
            </Field>
            <div
                role="group"
                aria-label="People you know"
                class="-mt-2 flex flex-wrap gap-1.5"
            >
                {people}
            </div>
            <Field invalid=has_amount_error class="gap-0">
                <FieldLabel class="mb-1.5">"Amount"</FieldLabel>
                <div class="flex gap-2">
                    <Input
                        value=amount
                        attr:placeholder="0"
                        attr:inputmode="decimal"
                        attr:autocomplete="off"
                        class="tabular-nums"
                        on_value_change=move |text: String| {
                            wallet.update(|wallet| wallet.change_amount(text));
                        }
                    />
                    <ChoiceMenu
                        label="Token"
                        value=symbol
                        choices=choices
                        on_change=pick_token
                        class="w-28 shrink-0"
                    />
                </div>
                <ErrorPresence error=amount_error />
                <div class="text-muted-foreground mt-1.5 flex items-center justify-between gap-2 text-xs tabular-nums">
                    <span>{worth}</span>
                    <button
                        type="button"
                        on:click=move |_| wallet.update(Wallet::use_all)
                        class="hover:text-foreground focus-visible:ring-ring/25 cursor-pointer rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                    >
                        "Use all, "
                        {holding}
                    </button>
                </div>
            </Field>
            <div class="flex flex-col gap-1.5">
                <Segments
                    label="Speed"
                    value=speed_id
                    segments=segments
                    on_value_change=change_speed
                    class="w-full"
                    item_class="flex-1"
                />
                <p class="text-muted-foreground text-xs tabular-nums">
                    "Fee "
                    {move || money_of(speed.get().fee())}
                    ", arrives in "
                    {move || speed.get().wait()}
                </p>
            </div>
            <Button r#type="submit" class="w-full">
                "Continue"
            </Button>
        </form>
    }
}

#[component]
fn SendReview(wallet: RwSignal<Wallet>) -> impl IntoView {
    let shown = wallet.get_untracked();
    let token = &TOKENS[shown.token];
    let amount = shown.amount.trim().to_string();
    let worth = shown.amount_worth();
    let recipient = shown.recipient();
    let address = short_address_of(shown.address.trim());
    let speed = shown.speed;
    view! {
        <div class="flex flex-col gap-5">
            <p class="text-center">
                <span class="block text-2xl font-semibold tabular-nums">
                    {amount} " " {token.symbol}
                </span>
                <span class="text-muted-foreground text-[13px] tabular-nums">{worth}</span>
            </p>
            <dl class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
                <DetailRow label="To" value=recipient />
                <DetailRow label="Address" value=address />
                <DetailRow label="Network" value=NETWORK_NAME />
                <DetailRow label="Fee" value=money_of(speed.fee()) />
                <DetailRow label="Arrives in" value=speed.wait() />
            </dl>
            <p class="text-muted-foreground text-xs text-pretty">
                "A transfer cannot be undone. Check the last characters of the address."
            </p>
            <div class="grid grid-cols-2 gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_| wallet.update(Wallet::back_to_form)
                >
                    "Back"
                </Button>
                <Button on_click=move |_| wallet.update(Wallet::send)>"Send now"</Button>
            </div>
        </div>
    }
}

#[component]
fn SendDone(wallet: RwSignal<Wallet>) -> impl IntoView {
    let recipient = wallet.with_untracked(Wallet::recipient);
    let wait = wallet.with_untracked(|wallet| wallet.speed.wait());
    view! {
        <div class="flex flex-col items-center gap-4 py-4 text-center">
            <CircleCheckIcon class="text-success-foreground size-10" />
            <div class="flex flex-col gap-1">
                <p class="text-sm font-medium">"On its way to " {recipient}</p>
                <p class="text-muted-foreground text-[13px]">
                    "The network confirms it in " {wait} "."
                </p>
            </div>
            <div class="grid w-full grid-cols-2 gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_| wallet.update(Wallet::start_sending)
                >
                    "Send again"
                </Button>
                <Button on_click=move |_| wallet.update(|wallet| wallet.go_to(Page::Activity))>
                    "See activity"
                </Button>
            </div>
        </div>
    }
}

#[component]
pub fn SendPage(wallet: RwSignal<Wallet>) -> impl IntoView {
    let step = Memo::new(move |_| wallet.with(|wallet| wallet.send_step));
    let content = move || match step.get() {
        SendStep::Form => view! { <SendForm wallet=wallet /> }.into_any(),
        SendStep::Review => view! { <SendReview wallet=wallet /> }.into_any(),
        SendStep::Sent => view! { <SendDone wallet=wallet /> }.into_any(),
    };
    view! {
        <PageCard title="Send" line="To anyone with an address on the Veyra network.">
            {content}
        </PageCard>
    }
}

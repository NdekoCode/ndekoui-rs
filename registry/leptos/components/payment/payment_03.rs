use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BankIcon, CreditCardIcon, LoaderCircleIcon, Trash2Icon};
use ndekoui_leptos::payment_card::CardType;
use ndekoui_leptos::toast::ToastOptions;
use ndekoui_leptos::{toast, use_id};

use crate::components::payment::parts::card::CardMark;
use crate::components::payment::parts::confirm::Confirm;
use crate::components::payment::parts::panel::{EmptyNote, Panel, use_work};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const REMOVE_MS: u64 = 700;

const EXPIRES_SOON: &str = "Expires next month";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Method {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    card: Option<CardType>,
    warning: Option<&'static str>,
}

const METHODS: [Method; 4] = [
    Method {
        id: "visa",
        name: "Visa ending in 4242",
        detail: "Expires 11 / 31",
        card: Some(CardType::Visa),
        warning: None,
    },
    Method {
        id: "mastercard",
        name: "Mastercard ending in 4444",
        detail: "Expires 01 / 27",
        card: Some(CardType::Mastercard),
        warning: Some(EXPIRES_SOON),
    },
    Method {
        id: "bank",
        name: "Alderbank account",
        detail: "Ends in 0871, takes 2 days",
        card: None,
        warning: None,
    },
    Method {
        id: "amex",
        name: "American Express ending in 0005",
        detail: "Expired 08 / 26",
        card: Some(CardType::AmericanExpress),
        warning: Some("Expired"),
    },
];

const EXPIRED: &str = "amex";

const ROW: &str = "bg-foreground/[0.03] has-data-checked:bg-foreground/[0.07] flex items-center gap-3 rounded-lg p-3 transition-colors duration-150";

fn kept_methods(removed: &[&'static str]) -> Vec<Method> {
    METHODS
        .into_iter()
        .filter(|method| !removed.contains(&method.id))
        .collect()
}

fn name_of(id: &str) -> &'static str {
    let method = METHODS.iter().find(|method| method.id == id);
    method.map_or("This method", |method| method.name)
}

fn next_default(kept: &[Method], current: &str) -> &'static str {
    let still_there = kept.iter().find(|method| method.id == current);
    if let Some(method) = still_there {
        return method.id;
    }
    let usable = kept.iter().find(|method| method.id != EXPIRED);
    usable.map_or("", |method| method.id)
}

fn remove_words_of(id: &str, is_default: bool) -> String {
    let name = name_of(id);
    if is_default {
        return format!("{name} pays your next bill. The next method in the list takes over.");
    }
    format!("{name} will no longer be offered at checkout.")
}

fn with(removed: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let mut next = removed.to_vec();
    next.push(id);
    next
}

fn method_glyph(card: Option<CardType>) -> AnyView {
    let Some(card) = card else {
        return view! { <BankIcon class="text-muted-foreground size-4 w-6 shrink-0" /> }.into_any();
    };
    view! { <CardMark card=card /> }.into_any()
}

fn method_row(
    method: Method,
    picked: RwSignal<String>,
    removing: Signal<Option<&'static str>>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let item_id = use_id();
    let label_for = item_id.clone();
    let is_expired = method.id == EXPIRED;
    let is_default = move || picked.get() == method.id;
    let is_removing = Signal::derive(move || removing.get() == Some(method.id));
    let is_busy = Signal::derive(move || removing.get().is_some());
    let warning = method.warning.map(|warning| {
        view! {
            <Badge variant=BadgeVariant::Warning class="max-sm:hidden">
                {warning}
            </Badge>
        }
    });
    let icon = move || {
        if is_removing.get() {
            return view! { <LoaderCircleIcon class="size-3.5 animate-spin" /> }.into_any();
        }
        view! { <Trash2Icon class="size-3.5" /> }.into_any()
    };
    view! {
        <li class=ROW>
            <RadioGroupItem id=item_id value=method.id disabled=is_expired />
            {method_glyph(method.card)}
            <label for=label_for class="flex min-w-0 flex-1 cursor-pointer flex-col">
                <span class="text-[13px] font-medium">{method.name}</span>
                <span class="text-muted-foreground truncate text-xs tabular-nums">
                    {method.detail}
                </span>
            </label>
            <Show when=is_default>
                <Badge variant=BadgeVariant::Secondary class="max-sm:hidden">
                    "Default"
                </Badge>
            </Show>
            {warning}
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=format!("Remove {}", method.name)
                class="text-muted-foreground"
                disabled=is_busy
                on_click=move |_: ev::MouseEvent| on_remove.run(method.id)
            >
                {icon}
            </Button>
        </li>
    }
}

#[component]
pub fn Payment03() -> impl IntoView {
    let removed = RwSignal::new(Vec::<&'static str>::new());
    let picked = RwSignal::new("visa".to_string());
    let target = RwSignal::new("visa");
    let is_asking = RwSignal::new(false);
    let is_removing = RwSignal::new(false);
    let kept = Memo::new(move |_| kept_methods(&removed.get()));
    let is_empty = Memo::new(move |_| kept.get().is_empty());
    let removing = Signal::derive(move || {
        let is_busy = is_removing.get();
        is_busy.then(|| target.get())
    });
    let remove_words = Signal::derive(move || {
        let id = target.get();
        let is_default = picked.get() == id;
        remove_words_of(id, is_default)
    });

    use_work(is_removing, REMOVE_MS, move || {
        let next = with(&removed.get_untracked(), target.get_untracked());
        let kept = kept_methods(&next);
        let default = next_default(&kept, &picked.get_untracked());
        picked.set(default.to_string());
        removed.set(next);
        toast::success("Payment method removed", ToastOptions::new());
    });

    let ask = Callback::new(move |id: &'static str| {
        target.set(id);
        is_asking.set(true);
    });
    let restore = Callback::new(move |_: ev::MouseEvent| {
        removed.set(Vec::new());
        picked.set("visa".to_string());
    });
    let body = move || {
        if is_empty.get() {
            return view! {
                <EmptyNote
                    icon=|| view! { <CreditCardIcon /> }
                    title="No payment method"
                    hint="Add one so that your next bill can be paid."
                >
                    <Button variant=ButtonVariant::Outline on_click=restore>
                        "Restore the example"
                    </Button>
                </EmptyNote>
            }
            .into_any();
        }
        view! {
            <RadioGroup
                attr:aria-label="Default payment method"
                class="grid-cols-1"
                value=picked
                on_value_change=move |next: String| picked.set(next)
            >
                <ul class="flex flex-col gap-1.5">
                    <For each=move || kept.get() key=|method| method.id let:method>
                        {method_row(method, picked, removing, ask)}
                    </For>
                </ul>
            </RadioGroup>
        }
        .into_any()
    };

    view! {
        <Panel
            title="Payment methods"
            hint="The selected one pays your next bill."
            class="max-w-lg"
        >
            {body}
            <Confirm
                is_open=is_asking
                title="Remove this method?"
                text=remove_words
                action="Remove"
                on_close=move |_: ()| is_asking.set(false)
                on_confirm=move |_: ()| is_removing.set(true)
            />
        </Panel>
    }
}

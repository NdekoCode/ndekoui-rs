use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{DownloadIcon, LockIcon};
use ndekoui_leptos::toast;
use ndekoui_leptos::toast::ToastOptions;

use crate::components::payment::parts::money::money_of_cents;
use crate::components::payment::parts::panel::{
    Callout, CalloutTone, DetailRow, Panel, morph_state_of, use_work,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::segments::{Segment, Segments};

const PAY_MS: u64 = 1400;

const TAX_PERCENT: i64 = 8;

struct Line {
    name: &'static str,
    detail: &'static str,
    cents: i64,
}

static LINES: [Line; 3] = [
    Line {
        name: "Brand workshop",
        detail: "2 days at $640",
        cents: 128_000,
    },
    Line {
        name: "Icon set",
        detail: "48 icons",
        cents: 72_000,
    },
    Line {
        name: "Print proofs",
        detail: "3 rounds",
        cents: 13_500,
    },
];

fn subtotal() -> i64 {
    LINES.iter().map(|line| line.cents).sum()
}

fn tax() -> i64 {
    let share = subtotal() * TAX_PERCENT;
    (share + 50) / 100
}

fn total() -> i64 {
    subtotal() + tax()
}

fn due_now(is_half: bool, paid: i64) -> i64 {
    let left = total() - paid;
    let pays_half = is_half && paid == 0;
    if pays_half {
        return (left + 1) / 2;
    }
    left
}

fn state_label_of(paid: i64) -> &'static str {
    if paid == 0 {
        return "Due in 5 days";
    }
    if paid < total() {
        return "Half paid";
    }
    "Paid"
}

fn state_variant_of(paid: i64) -> BadgeVariant {
    if paid == 0 {
        return BadgeVariant::Warning;
    }
    if paid < total() {
        return BadgeVariant::Info;
    }
    BadgeVariant::Success
}

fn choices() -> Vec<Segment> {
    vec![
        Segment::new("full", "Pay in full"),
        Segment::new("half", "Pay half now"),
    ]
}

fn line_row(line: &'static Line) -> impl IntoView {
    view! {
        <li class="flex items-baseline justify-between gap-4">
            <div class="flex min-w-0 flex-col">
                <span class="truncate text-[13px] font-medium">{line.name}</span>
                <span class="text-muted-foreground text-xs">{line.detail}</span>
            </div>
            <span class="text-[13px] tabular-nums">{money_of_cents(line.cents)}</span>
        </li>
    }
}

#[component]
pub fn Payment06() -> impl IntoView {
    let choice = RwSignal::new("full".to_string());
    let paid = RwSignal::new(0_i64);
    let is_paying = RwSignal::new(false);
    let is_settled = Memo::new(move |_| paid.get() >= total());
    let is_untouched = Memo::new(move |_| paid.get() == 0);
    let due = move || due_now(choice.get() == "half", paid.get());
    let variant = Signal::derive(move || state_variant_of(paid.get()));
    let state = Signal::derive(move || morph_state_of(is_paying.get()));
    let labels = Signal::derive(move || {
        MorphLabels::new(format!("Pay {}", money_of_cents(due())), "Paying", "Paid")
    });

    use_work(is_paying, PAY_MS, move || {
        let due = untrack(due);
        paid.update(|paid| *paid += due);
        toast::success("Payment received", ToastOptions::new());
    });

    let change_choice = move |next: String| {
        if !is_paying.get_untracked() {
            choice.set(next);
        }
    };
    let pay = Callback::new(move |_: ev::MouseEvent| is_paying.set(true));
    let restart = Callback::new(move |_: ev::MouseEvent| paid.set(0));
    let download = Callback::new(move |_: ev::MouseEvent| {
        toast::message("The receipt would download here", ToastOptions::new());
    });
    let action = move || {
        view! { <Badge variant=variant>{move || state_label_of(paid.get())}</Badge> }
    };
    let footer = move || {
        if is_settled.get() {
            return view! {
                <Callout tone=CalloutTone::Success>
                    "This invoice is settled. Thank you for paying on time."
                </Callout>
                <div class="flex gap-2">
                    <Button variant=ButtonVariant::Outline class="flex-1" on_click=download>
                        <DownloadIcon />
                        "Download the receipt"
                    </Button>
                    <Button variant=ButtonVariant::Ghost on_click=restart>
                        "Start over"
                    </Button>
                </div>
            }
            .into_any();
        }
        view! {
            <Show when=move || is_untouched.get()>
                <Segments
                    value=choice
                    segments=choices()
                    label="How much to pay now"
                    class="w-full"
                    item_class="flex-1"
                    on_value_change=change_choice
                />
            </Show>
            <MorphButton
                state=state
                labels=labels
                idle_icon=|| view! { <LockIcon /> }
                size=ButtonSize::Lg
                class="w-full"
                on_click=pay
            />
        }
        .into_any()
    };

    view! {
        <Panel title="Invoice 0147" hint="From Studio Marram to Fieldnote" action=action>
            <ul class="flex flex-col gap-3">{LINES.iter().map(line_row).collect_view()}</ul>
            <div class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
                <DetailRow label="Subtotal">{money_of_cents(subtotal())}</DetailRow>
                <DetailRow label=format!("Tax, {TAX_PERCENT}%")>{money_of_cents(tax())}</DetailRow>
                <DetailRow label="Total">
                    <span class="font-medium">{money_of_cents(total())}</span>
                </DetailRow>
                <Show when=move || !is_untouched.get()>
                    <DetailRow label="Already paid">
                        {move || money_of_cents(paid.get())}
                    </DetailRow>
                </Show>
            </div>
            {footer}
        </Panel>
    }
}

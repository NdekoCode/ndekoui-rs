use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowUpRightIcon, RotateCcwIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::parts::collapse::row_collapse_of;

const NOTICE: &str = concat!(
    "bg-card hairline-ring relative isolate flex items-start gap-3 overflow-hidden rounded-2xl p-4 ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.04)] ring-[color-mix(in_oklab,var(--tone)_28%,var(--border))]",
);

const GLOW: &str = concat!(
    "pointer-events-none absolute inset-0 -z-10 ",
    "bg-[radial-gradient(120%_140%_at_0%_0%,color-mix(in_oklab,var(--tone)_11%,transparent),transparent_55%)]",
);

#[derive(Clone, Copy, PartialEq)]
struct ToneCard {
    id: &'static str,
    tone: StatusOrbTone,
    color: &'static str,
    title: &'static str,
    description: &'static str,
    action: &'static str,
}

const CARDS: [ToneCard; 3] = [
    ToneCard {
        id: "paid",
        tone: StatusOrbTone::Success,
        color: "var(--success)",
        title: "Invoice 2041 is paid",
        description: "Fernhall Studio settled the March invoice. The receipt is in Billing.",
        action: "View receipt",
    },
    ToneCard {
        id: "sync",
        tone: StatusOrbTone::Error,
        color: "var(--destructive)",
        title: "Calendar sync stopped",
        description: "The connection to your work calendar expired. Plans after Friday are not imported.",
        action: "Reconnect calendar",
    },
    ToneCard {
        id: "sign-in",
        tone: StatusOrbTone::Info,
        color: "var(--info)",
        title: "New sign-in on a laptop",
        description: "Someone signed in from Lisbon at 08:12. If it was not you, end that session.",
        action: "Review sessions",
    },
];

fn key_of(card: &ToneCard) -> &'static str {
    card.id
}

/// One notice, tinted by its tone, with a link and a dismiss button.
#[component]
fn ToneNotice(card: ToneCard, on_dismiss: Callback<&'static str>) -> impl IntoView {
    let tone_style = format!("--tone:{}", card.color);
    let dismiss_label = format!("Dismiss: {}", card.title);
    let card_id = card.id;
    let dismiss = move |_| on_dismiss.run(card_id);
    view! {
        <div role="status" style=tone_style class=NOTICE>
            <span aria-hidden="true" class=GLOW></span>
            <StatusOrb tone=card.tone />
            <div class="flex min-w-0 flex-1 flex-col gap-2 pt-1">
                <div class="flex flex-col gap-0.5 text-[13px] leading-5">
                    <p class="font-medium">{card.title}</p>
                    <p class="text-muted-foreground">{card.description}</p>
                </div>
                <div>
                    <Button
                        variant=ButtonVariant::Link
                        size=ButtonSize::Sm
                        class="h-auto px-0 text-[13px]"
                    >
                        {card.action}
                        <ArrowUpRightIcon />
                    </Button>
                </div>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=dismiss_label
                on_click=dismiss
                class="text-muted-foreground -me-1.5 -mt-1.5"
            >
                <XIcon />
            </Button>
        </div>
    }
}

/// One card of the stack, folding open as it arrives and closed as it leaves.
#[component]
fn CardRow(
    card: ToneCard,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_dismiss: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="px-1 pt-1 pb-2">
                <ToneNotice card=card on_dismiss=on_dismiss />
            </div>
        </div>
    }
}

/// Three notices tinted by their tone; each one folds away when dismissed.
#[component]
pub fn Notification29() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let cards = RwSignal::new(CARDS.to_vec());
    let is_empty = Signal::derive(move || cards.with(Vec::is_empty));
    let collapse = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let dismiss = Callback::new(move |card_id: &'static str| {
        cards.update(|current| current.retain(|card| card.id != card_id));
    });
    let restore = move |_| cards.set(CARDS.to_vec());
    let list = use_presence_list(cards, key_of, PresenceMode::Sync);
    let empty = use_presence(is_empty, collapse);
    view! {
        <div class="-mx-1 -mt-1 -mb-2 flex w-full max-w-[26rem] flex-col">
            <For each=move || list.rows() key=|row| row.key let:row>
                <CardRow
                    card=row.item
                    presence=row.presence
                    motion=collapse
                    on_dismiss=dismiss
                />
            </For>
            <Show when=move || empty.is_mounted()>
                <div class="overflow-hidden" style=move || empty.style() node_ref=empty.node()>
                    <div class="flex flex-col items-center gap-3 px-1 pt-6 pb-8 text-center">
                        <p class="text-muted-foreground text-[13px]">"Every notice is cleared"</p>
                        <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=restore>
                            <RotateCcwIcon />
                            "Show them again"
                        </Button>
                    </div>
                </div>
            </Show>
        </div>
    }
}

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, LoaderCircleIcon};

use crate::components::crypto::parts::panel::{picked_row_of, use_work};
use crate::components::crypto::parts::wallet::{NETWORKS, Network, minutes_of, network_of, usd_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const SWITCH_MS: u64 = 800;

const UNREACHABLE: &str = "quorin";

fn speed_words_of(network: &Network) -> String {
    let fee = usd_of(network.fee_usd);
    let wait = minutes_of(network.minutes);
    format!("{wait}, fee near {fee}")
}

fn error_words_of(id: &str) -> String {
    let network = network_of(id);
    format!(
        "{} does not answer. You are still on the previous network.",
        network.name
    )
}

fn can_reach(id: &str, attempts: u32) -> bool {
    id != UNREACHABLE || attempts > 1
}

fn network_row(
    network: &'static Network,
    current: RwSignal<&'static str>,
    joining: Signal<Option<&'static str>>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let is_current = move || network.id == current.get();
    let row_class = move || picked_row_of(is_current());
    let mark = move || {
        let is_joining = joining.get() == Some(network.id);
        if is_joining {
            return view! {
                <LoaderCircleIcon class="text-muted-foreground size-4 animate-spin" />
            }
            .into_any();
        }
        let check = is_current().then(|| view! { <CheckIcon class="text-primary-ink size-4" /> });
        check.into_any()
    };
    view! {
        <button
            type="button"
            aria-pressed=move || is_current().to_string()
            class=row_class
            on:click=move |_| on_pick.run(network.id)
        >
            <TokenMark seed=network.id />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{network.name}</span>
                <span class="text-muted-foreground truncate text-xs">
                    {speed_words_of(network)}
                </span>
            </span>
            {mark}
        </button>
    }
}

#[component]
pub fn Crypto10() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let current = RwSignal::new("tarnway");
    let wanted = RwSignal::new("tarnway");
    let attempts = RwSignal::new(0_u32);
    let is_joining = RwSignal::new(false);
    let has_failed = RwSignal::new(false);
    let name = move || network_of(current.get()).name;
    let seed = Signal::derive(move || current.get().to_string());
    let trigger_label = move || format!("Network: {}", name());
    let joining = Signal::derive(move || {
        let is_busy = is_joining.get();
        is_busy.then(|| wanted.get())
    });

    use_work(is_joining, SWITCH_MS, move || {
        if !can_reach(wanted.get_untracked(), attempts.get_untracked()) {
            has_failed.set(true);
            return;
        }
        attempts.set(0);
        current.set(wanted.get_untracked());
        is_open.set(false);
    });

    let join = Callback::new(move |id: &'static str| {
        let is_new = id != wanted.get_untracked();
        if is_new {
            attempts.set(0);
        }
        attempts.update(|count| *count += 1);
        wanted.set(id);
        has_failed.set(false);
        is_joining.set(true);
    });
    let retry = Callback::new(move |_: ev::MouseEvent| join.run(wanted.get_untracked()));
    let rows = move || {
        let rows = NETWORKS
            .iter()
            .map(move |network| network_row(network, current, joining, join));
        rows.collect_view()
    };

    view! {
        <Popover
            open=is_open
            on_open_change=move |(next, _): (bool, OpenChangeReason)| is_open.set(next)
        >
            <PopoverTrigger
                class=button_variants(ButtonVariant::Outline, ButtonSize::Lg)
                attr:aria-label=trigger_label
            >
                <TokenMark seed=seed size=TokenMarkSize::Sm />
                <span class="max-w-40 truncate">{name}</span>
                <ChevronDownIcon class="text-muted-foreground size-4" />
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-72 max-w-[calc(100vw-2rem)] p-1.5">
                <div class="flex flex-col gap-0.5">{rows}</div>
                <Fold open=has_failed>
                    <div
                        role="alert"
                        class="bg-destructive/10 text-destructive-ink mt-1.5 flex flex-col items-start gap-2 rounded-lg p-3 text-xs"
                    >
                        <p>{move || error_words_of(wanted.get())}</p>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            class="rounded-md"
                            on_click=retry
                        >
                            "Try again"
                        </Button>
                    </div>
                </Fold>
            </PopoverContent>
        </Popover>
    }
}

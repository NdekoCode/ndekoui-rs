use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CandlestickChartIcon, Icon, IconProps, ListIcon, ListOrderedIcon, PauseIcon, PlayIcon,
    ReceiptIcon, WalletIcon,
};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::format::{money_of, signed_money_of};
use super::looks::move_look_of;
use super::model::{Desk, PANES, Pane};

const TAB: &str = "flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-md py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:size-5";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn icon_of(pane: Pane) -> Icon {
    match pane {
        Pane::Markets => ListIcon,
        Pane::Chart => CandlestickChartIcon,
        Pane::Book => ListOrderedIcon,
        Pane::Trade => ReceiptIcon,
        Pane::Account => WalletIcon,
    }
}

fn running_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause prices";
    }
    "Resume prices"
}

#[component]
fn Figure(
    label: &'static str,
    value: Signal<String>,
    #[prop(into)] look: Signal<&'static str>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    view! {
        <div class=cn(&["flex flex-col leading-tight", class])>
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class=move || {
                cn(&["text-[13px] font-medium tabular-nums", look.get()])
            }>{move || value.get()}</dd>
        </div>
    }
}

#[component]
pub fn DeskHeader(desk: RwSignal<Desk>) -> impl IntoView {
    let equity = Signal::derive(move || money_of(desk.with(Desk::equity)));
    let power = Signal::derive(move || money_of(desk.with(Desk::buying_power)));
    let gain = Memo::new(move |_| desk.with(Desk::open_gain));
    let gain_text = Signal::derive(move || signed_money_of(gain.get()));
    let gain_look = Signal::derive(move || move_look_of(gain.get() >= 0));
    let realized = Memo::new(move |_| desk.with(|desk| desk.realized));
    let realized_text = Signal::derive(move || signed_money_of(realized.get()));
    let realized_look = Signal::derive(move || move_look_of(realized.get() >= 0));
    let is_running = Memo::new(move |_| desk.with(|desk| desk.is_running));
    let glyph = move || {
        if is_running.get() {
            return view! { <PauseIcon /> }.into_any();
        }
        view! { <PlayIcon /> }.into_any()
    };
    view! {
        <header class="bg-card flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1.5 rounded-lg px-3 py-2 @lg:flex-nowrap">
            <h1 class="sr-only">"Trading desk"</h1>
            <dl class="flex min-w-0 flex-1 basis-[calc(100%-4rem)] items-center gap-5 overflow-hidden @lg:basis-0">
                <Figure label="Equity" value=equity look="" />
                <Figure label="Open gain" value=gain_text look=gain_look />
                <Figure
                    label="Closed gain"
                    value=realized_text
                    look=realized_look
                    class="hidden @2xl:flex"
                />
                <Figure label="Buying power" value=power look="" class="hidden @2xl:flex" />
            </dl>
            <Badge variant=BadgeVariant::Secondary class="order-last @lg:order-none">
                "Simulated prices"
            </Badge>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label=move || running_label_of(is_running.get())
                on_click=move |_| desk.update(Desk::toggle_running)
            >
                {glyph}
            </Button>
        </header>
    }
}

#[component]
pub fn PaneTabs(desk: RwSignal<Desk>) -> impl IntoView {
    let shown = Memo::new(move |_| desk.with(|desk| desk.pane));
    let tabs = PANES
        .into_iter()
        .map(|pane| {
            view! {
                <button
                    type="button"
                    aria-pressed=move || (pane == shown.get()).to_string()
                    on:click=move |_| desk.update(|desk| desk.show_pane(pane))
                    class=move || cn(&[TAB, tab_look_of(pane == shown.get())])
                >
                    {icon_of(pane)(IconProps::builder().build())}
                    {pane.label()}
                </button>
            }
        })
        .collect_view();
    view! {
        <nav
            aria-label="Panels"
            class="bg-card flex shrink-0 gap-1 rounded-lg px-1 py-1 @5xl:hidden"
        >
            {tabs}
        </nav>
    }
}

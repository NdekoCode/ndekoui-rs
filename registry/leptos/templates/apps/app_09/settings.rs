use leptos::prelude::*;

use crate::components::ui::segments::Segments;
use crate::components::ui::switch::Switch;

use super::format::money_of;
use super::model::Wallet;
use super::parts::PageCard;
use super::send::speed_segments;

#[component]
fn SettingRow(
    title: &'static str,
    line: &'static str,
    is_on: Signal<bool>,
    on_change: Callback<bool>,
) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between gap-4">
            <div class="flex min-w-0 flex-col">
                <span class="text-[13px] font-medium">{title}</span>
                <span class="text-muted-foreground text-xs text-pretty">{line}</span>
            </div>
            <Switch checked=is_on on_checked_change=on_change attr:aria-label=title />
        </div>
    }
}

#[component]
pub fn SettingsPage(wallet: RwSignal<Wallet>) -> impl IntoView {
    let is_hidden = Signal::derive(move || wallet.with(|wallet| wallet.is_hidden));
    let asks_first = Signal::derive(move || wallet.with(|wallet| wallet.asks_first));
    let speed = Memo::new(move |_| wallet.with(|wallet| wallet.speed));
    let speed_id = Signal::derive(move || speed.get().id().to_string());
    let segments = Signal::derive(speed_segments);
    let change_hidden = Callback::new(move |next: bool| {
        wallet.update(|wallet| wallet.is_hidden = next);
    });
    let change_asks = Callback::new(move |next: bool| {
        wallet.update(|wallet| wallet.asks_first = next);
    });
    let change_speed = Callback::new(move |id: String| {
        wallet.update(|wallet| wallet.change_speed(&id));
    });
    view! {
        <PageCard title="Settings" line="These apply to every token of this wallet.">
            <SettingRow
                title="Hide amounts"
                line="Covers balances on every page until you show them again."
                is_on=is_hidden
                on_change=change_hidden
            />
            <SettingRow
                title="Review before sending"
                line="Shows the address and the fee once more."
                is_on=asks_first
                on_change=change_asks
            />
            <div class="flex flex-col gap-2">
                <div class="flex flex-col">
                    <span class="text-[13px] font-medium">"Usual speed"</span>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        "Fee "
                        {move || money_of(speed.get().fee())}
                        ", arrives in "
                        {move || speed.get().wait()}
                    </span>
                </div>
                <Segments
                    label="Usual speed"
                    value=speed_id
                    segments=segments
                    on_value_change=change_speed
                    class="w-full"
                    item_class="flex-1"
                />
            </div>
        </PageCard>
    }
}

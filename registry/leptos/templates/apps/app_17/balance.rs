use leptos::prelude::*;
use ndekoui_leptos::icons::BankIcon;

use crate::components::ui::button::Button;
use crate::components::ui::sparkline::{Sparkline, SparklineTone};

use super::data::TAKINGS;
use super::model::Console;
use super::money::money_of;

#[component]
fn Side(
    label: &'static str,
    #[prop(into)] value: Signal<String>,
    hint: &'static str,
) -> impl IntoView {
    view! {
        <div class="min-w-0">
            <p class="text-muted-foreground text-xs">{label}</p>
            <p class="mt-0.5 text-[13px] font-medium tabular-nums">{move || value.get()}</p>
            <p class="text-muted-foreground hidden text-xs @4xl:block">{hint}</p>
        </div>
    }
}

#[component]
pub fn Balance(desk: RwSignal<Console>) -> impl IntoView {
    let available = move || desk.with(|desk| money_of(desk.available));
    let is_empty = Signal::derive(move || desk.with(|desk| desk.available == 0));
    let on_the_way = Signal::derive(move || desk.with(|desk| money_of(desk.on_the_way())));
    let held = Signal::derive(move || desk.with(|desk| money_of(desk.held())));
    view! {
        <section
            aria-label="Balance"
            class="bg-card hairline-ring ring-border grid shrink-0 grid-cols-[1fr_auto] items-center gap-x-8 gap-y-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:grid-cols-[auto_1fr_auto]"
        >
            <div>
                <p class="text-muted-foreground text-xs">"Available, illustrative"</p>
                <p class="mt-0.5 text-2xl font-semibold tabular-nums">{available}</p>
            </div>
            <div class="order-last col-span-2 grid grid-cols-2 gap-6 @3xl:order-none @3xl:col-span-1 @3xl:grid-cols-[auto_auto_1fr] @3xl:items-center">
                <Side label="On the way" value=on_the_way hint="To your bank" />
                <Side label="Held" value=held hint="Until disputes close" />
                <div class="hidden min-w-0 max-w-64 @4xl:block">
                    <Sparkline
                        values=TAKINGS.to_vec()
                        label="Takings of the last 14 days"
                        tone=SparklineTone::Brand
                        is_area=true
                        height=40.0
                    />
                </div>
            </div>
            <Button
                disabled=is_empty
                on_click=move |_| desk.update(|desk| desk.is_paying_out = true)
            >
                <BankIcon />
                "Pay out"
            </Button>
        </section>
    }
}

pub mod balance;
pub mod choice_menu;
pub mod data;
pub mod detail;
pub mod dialogs;
pub mod dispute_card;
pub mod dom;
pub mod lists;
pub mod model;
pub mod money;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::balance::Balance;
use self::detail::{Detail, close_payment};
use self::dialogs::{AcceptDialog, PayoutDialog, RefundDialog};
use self::lists::{PaymentList, PayoutList};
use self::model::{Console, TABS, Tab};

const PANEL: &str = "bg-card absolute inset-0 z-10 transition-[translate,opacity] duration-200 ease-(--ease-out-strong) starting:translate-x-4 starting:opacity-0 motion-reduce:transition-none @5xl:hairline-ring @5xl:ring-border @5xl:static @5xl:z-0 @5xl:w-88 @5xl:shrink-0 @5xl:rounded-xl @5xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn panel_look_of(has_picked: bool) -> &'static str {
    if has_picked {
        return "";
    }
    "hidden @5xl:block"
}

fn tab_segment_of(tab: Tab, open_disputes: usize) -> Segment {
    let label = tab.label();
    let has_count = tab == Tab::Disputes && open_disputes > 0;
    if has_count {
        return Segment::new(label, format!("{label} {open_disputes}"));
    }
    Segment::new(label, label)
}

fn act_on_key(event: &ev::KeyboardEvent, desk: RwSignal<Console>) {
    let is_command = event.ctrl_key() || event.meta_key();
    if is_command {
        return;
    }
    let is_escape = event.key() == "Escape";
    if is_escape {
        close_payment(desk);
        return;
    }
    desk.update(|desk| desk.press_key(&event.key()));
}

#[component]
pub fn App17() -> impl IntoView {
    let desk = RwSignal::new(Console::new());
    let tab = Memo::new(move |_| desk.with(|desk| desk.tab));
    let tab_label = Signal::derive(move || tab.get().label().to_string());
    let payment = Memo::new(move |_| desk.with(Console::current));
    let has_payment = Memo::new(move |_| payment.with(Option::is_some));
    let message = Memo::new(move |_| desk.with(|desk| desk.spoken.clone()));
    let segments = Signal::derive(move || {
        let open_disputes = desk.with(Console::open_disputes);
        let tabs = TABS.into_iter();
        let segments = tabs.map(|tab| tab_segment_of(tab, open_disputes));
        segments.collect::<Vec<_>>()
    });
    let has_picked = Memo::new(move |_| desk.with(|desk| desk.has_picked));
    let panel_class = move || cn(&[PANEL, panel_look_of(has_picked.get())]);
    let detail = move || {
        let payment = payment.get();
        payment.map(|payment| view! { <Detail payment=payment desk=desk /> })
    };
    view! {
        <div
            tabindex="-1"
            on:keydown=move |event: ev::KeyboardEvent| act_on_key(&event, desk)
            class="bg-sidebar text-foreground @container relative flex h-dvh min-h-[40rem] w-full flex-col gap-3 overflow-hidden p-3 outline-none @3xl:p-4"
        >
            <header class="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-2">
                <CompanyMark seed="Alder Supply" class="size-7 rounded-md" />
                <h1 class="text-sm font-semibold">"Alder Supply"</h1>
                <Segments
                    label="Section"
                    value=tab_label
                    segments=segments
                    on_value_change=move |label: String| desk.update(|desk| desk.open_tab(&label))
                    class="max-@lg:w-full"
                />
                <p class="text-muted-foreground ml-auto hidden text-xs @4xl:block">
                    "J and K to move, R to refund"
                </p>
            </header>
            <Balance desk=desk />
            <div class="flex min-h-0 flex-1 gap-3">
                <main class="bg-card hairline-ring ring-border flex min-h-0 min-w-0 flex-1 flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <Show
                        when=move || tab.get() == Tab::Payouts
                        fallback=move || view! { <PaymentList desk=desk /> }
                    >
                        <PayoutList desk=desk />
                    </Show>
                </main>
                <Show when=move || has_payment.get()>
                    <aside aria-label="Payment" class=panel_class>
                        {detail}
                    </aside>
                </Show>
            </div>
            <RefundDialog desk=desk />
            <AcceptDialog desk=desk />
            <PayoutDialog desk=desk />
            <LiveRegion message=message />
        </div>
    }
}

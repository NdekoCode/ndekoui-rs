pub mod activity;
pub mod choice_menu;
pub mod data;
pub mod dom;
pub mod format;
pub mod geometry;
pub mod home;
pub mod model;
pub mod navigation;
pub mod parts;
pub mod receive;
pub mod send;
pub mod settings;
pub mod swap;

use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

use crate::components::ui::live_region::LiveRegion;

use self::activity::{ActivityPage, RecentAside};
use self::dom::keep_focus;
use self::home::HomePage;
use self::model::{Page, Wallet};
use self::navigation::{BottomBar, Rail};
use self::receive::ReceivePage;
use self::send::SendPage;
use self::settings::SettingsPage;
use self::swap::SwapPage;

const SETTLE_MS: u64 = 3_200;

#[component]
pub fn App09() -> impl IntoView {
    let wallet = RwSignal::new(Wallet::new());
    let page = Memo::new(move |_| wallet.with(|wallet| wallet.page));
    let message = Memo::new(move |_| wallet.with(|wallet| wallet.spoken.clone()));
    let pending = Memo::new(move |_| wallet.with(Wallet::pending_count));

    Effect::new(move |_| {
        if pending.get() == 0 {
            return;
        }
        let timer = start_timeout(move || wallet.update(Wallet::settle), SETTLE_MS);
        on_cleanup(move || timer.clear());
    });

    let content = move || match page.get() {
        Page::Home => view! { <HomePage wallet=wallet /> }.into_any(),
        Page::Send => view! { <SendPage wallet=wallet /> }.into_any(),
        Page::Swap => view! { <SwapPage wallet=wallet /> }.into_any(),
        Page::Receive => view! { <ReceivePage wallet=wallet /> }.into_any(),
        Page::Activity => view! { <ActivityPage wallet=wallet /> }.into_any(),
        Page::Settings => view! { <SettingsPage wallet=wallet /> }.into_any(),
    };

    view! {
        <div
            tabindex="-1"
            on:click=move |_| keep_focus(Vec::new())
            class="outline-none bg-background text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden">
            <div class="flex h-full flex-col @3xl:flex-row">
                <Rail wallet=wallet />
                <main tabindex="-1" class="outline-none min-h-0 min-w-0 flex-1 overflow-y-auto">
                    <div class="mx-auto flex w-full max-w-xl flex-col gap-4 px-4 py-6">
                        {content}
                        <p class="text-muted-foreground text-center text-xs">
                            "Fictional tokens and illustrative prices."
                        </p>
                    </div>
                </main>
                <RecentAside wallet=wallet />
                <BottomBar wallet=wallet />
                <LiveRegion message=message />
            </div>
        </div>
    }
}

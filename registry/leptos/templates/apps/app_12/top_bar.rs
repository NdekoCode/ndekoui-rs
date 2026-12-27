use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, PlusIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{APP_NAME, OWNER_NAME};
use super::model::{Ledger, PAGES};

const TAB: &str = "relative h-9 shrink-0 cursor-pointer rounded-md px-3 text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

#[component]
pub fn TopBar(ledger: RwSignal<Ledger>) -> impl IntoView {
    let current = Memo::new(move |_| ledger.with(|ledger| ledger.page));
    let tabs = PAGES
        .into_iter()
        .map(|page| {
            view! {
                <button
                    type="button"
                    aria-current=move || current_of(page == current.get())
                    on:click=move |_| ledger.update(|ledger| ledger.go_to(page))
                    class=move || cn(&[TAB, tab_look_of(page == current.get())])
                >
                    {page.label()}
                </button>
            }
        })
        .collect_view();
    view! {
        <header class="bg-card hairline-b border-border sticky top-0 z-20">
            <div class="mx-auto flex w-full max-w-6xl flex-wrap items-center gap-x-4 px-4 @3xl:h-14 @3xl:flex-nowrap">
                <div class="flex h-14 min-w-0 flex-1 items-center gap-2">
                    <CompanyMark seed=APP_NAME class="size-6 rounded-md" />
                    <span class="truncate text-sm font-semibold">{APP_NAME}</span>
                </div>
                <nav
                    aria-label="Pages"
                    class="order-last -mx-4 flex w-[calc(100%+2rem)] gap-0.5 overflow-x-auto px-4 pb-2 @3xl:order-none @3xl:mx-0 @3xl:w-auto @3xl:p-0"
                >
                    {tabs}
                </nav>
                <div class="flex flex-1 items-center justify-end gap-3">
                    <Button
                        attr:aria-label="Add a transaction"
                        on_click=move |_| ledger.update(Ledger::start_adding)
                    >
                        <PlusIcon />
                        <span class="hidden @lg:inline">"Add"</span>
                    </Button>
                    <Avatar seed=OWNER_NAME class="size-8" />
                </div>
            </div>
        </header>
    }
}

#[component]
pub fn MonthSwitcher(ledger: RwSignal<Ledger>) -> impl IntoView {
    let name = Memo::new(move |_| ledger.with(|ledger| ledger.month().name));
    let has_no_earlier = Signal::derive(move || !ledger.with(Ledger::has_earlier));
    let has_no_later = Signal::derive(move || !ledger.with(Ledger::has_later));
    view! {
        <div role="group" aria-label="Month" class="flex items-center gap-1">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Earlier month"
                disabled=has_no_earlier
                on_click=move |_| ledger.update(Ledger::show_earlier)
            >
                <ChevronLeftIcon />
            </Button>
            <span
                aria-live="polite"
                class="min-w-32 text-center text-[13px] font-medium tabular-nums"
            >
                {move || name.get()}
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Later month"
                disabled=has_no_later
                on_click=move |_| ledger.update(Ledger::show_later)
            >
                <ChevronRightIcon />
            </Button>
        </div>
    }
}

use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, LoaderCircleIcon, LogOutIcon, PlusIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::user_menu::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

struct Account {
    mail: &'static str,
    name: &'static str,
    place: &'static str,
    waiting: u32,
}

static ACCOUNTS: [Account; 3] = [
    Account {
        mail: "naomi@halden.example",
        name: "Naomi Adler",
        place: "Halden",
        waiting: 0,
    },
    Account {
        mail: "orders@harbor.example",
        name: "Harbor Orders",
        place: "Harbor Freight Co",
        waiting: 7,
    },
    Account {
        mail: "naomi@post.example",
        name: "Naomi A.",
        place: "Personal",
        waiting: 1,
    },
];

const SWITCH_MS: u64 = 700;

const WAITING: &str = "bg-primary/10 text-primary-ink rounded-full px-1.5 text-[11px] leading-5 font-medium tabular-nums";

fn account_of(mail: &str) -> &'static Account {
    let found = ACCOUNTS.iter().find(|account| account.mail == mail);
    found.unwrap_or(&ACCOUNTS[0])
}

fn hint_of(account: &Account, is_switching: bool) -> &'static str {
    if is_switching {
        return "Switching account";
    }
    account.place
}

#[component]
fn AccountOption(account: &'static Account, current: RwSignal<String>) -> impl IntoView {
    let has_waiting = move || {
        let is_current = current.get() == account.mail;
        account.waiting > 0 && !is_current
    };
    view! {
        <DropdownMenuRadioItem value=account.mail close_on_click=true class="h-11">
            <Avatar seed=account.name class="size-7" />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate font-medium">{account.name}</span>
                <span class="text-muted-foreground truncate text-xs">{account.mail}</span>
            </span>
            <Show when=has_waiting>
                <span class=WAITING>
                    {account.waiting} <span class="sr-only">" waiting"</span>
                </span>
            </Show>
        </DropdownMenuRadioItem>
    }
}

#[component]
pub fn UserMenu04() -> impl IntoView {
    let current = RwSignal::new(ACCOUNTS[0].mail.to_string());
    let is_switching = RwSignal::new(false);
    Effect::new(move |_| {
        if !is_switching.get() {
            return;
        }
        let timer = start_timeout(move || is_switching.set(false), SWITCH_MS);
        on_cleanup(move || timer.clear());
    });
    let account = Signal::derive(move || account_of(&current.get()));
    let name = Signal::derive(move || account.get().name.to_string());
    let hint = Signal::derive(move || hint_of(account.get(), is_switching.get()).to_string());
    let choose = move |mail: String| {
        current.set(mail);
        is_switching.set(true);
    };
    let options = move || {
        let options = ACCOUNTS
            .iter()
            .map(move |option| view! { <AccountOption account=option current=current /> });
        options.collect_view()
    };
    view! {
        <FaceStage>
            <DropdownMenu>
                <DropdownMenuTrigger class=FACE_TRIGGER disabled=is_switching>
                    <Face name=name hint=hint />
                    <Show
                        when=move || is_switching.get()
                        fallback=|| view! { <ChevronsUpDownIcon class=FACE_CHEVRON /> }
                    >
                        <LoaderCircleIcon class="text-muted-foreground size-3.5 shrink-0 animate-spin" />
                    </Show>
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-72">
                    <DropdownMenuLabel>"Accounts on this computer"</DropdownMenuLabel>
                    <DropdownMenuRadioGroup value=current on_value_change=choose>
                        {options()}
                    </DropdownMenuRadioGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on_click=notice("The sign in screen would open here")>
                        <PlusIcon />
                        "Add an account"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=notice("Every account would be signed out here")>
                        <LogOutIcon />
                        "Sign out of all accounts"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <LiveRegion message=Signal::derive(move || format!("Signed in as {}", name.get())) />
        </FaceStage>
    }
}

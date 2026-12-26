use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{BellIcon, CreditCardIcon, Icon, IconProps, LogOutIcon, UserIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};

struct Row {
    label: &'static str,
    icon: Icon,
    done: &'static str,
}

static ROWS: [Row; 4] = [
    Row {
        label: "Profile",
        icon: UserIcon,
        done: "Your profile would open here",
    },
    Row {
        label: "Notifications",
        icon: BellIcon,
        done: "Your notifications would open here",
    },
    Row {
        label: "Billing",
        icon: CreditCardIcon,
        done: "Billing would open here",
    },
    Row {
        label: "Sign out",
        icon: LogOutIcon,
        done: "You would be signed out here",
    },
];

const PHONE: &str = "bg-background hairline-ring ring-border relative flex h-[30rem] w-full min-w-0 max-w-xs flex-col overflow-hidden rounded-2xl";

const AVATAR_BUTTON: &str = "focus-visible:ring-ring/25 relative flex rounded-full outline-none transition-[box-shadow,scale] duration-150 ease-(--ease-out-strong) after:absolute after:-inset-1.5 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:active:scale-100";

const SHEET_ROW: &str = "active:bg-foreground/5 hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-11 w-full items-center gap-3 rounded-md px-3 text-left text-sm outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-4.5";

const PARCEL: &str = "bg-card hairline-ring ring-border flex items-center justify-between gap-3 rounded-xl px-3.5 py-3";

const PARCELS: [(&str, &str); 3] = [
    ("Harbor Freight Co", "Out for delivery"),
    ("Pine and Oak", "Delivered at 9:12"),
    ("Kestrel Studio", "Waiting for pickup"),
];

const SHEET_NAME: &str = "user-menu-11";

const CLOSER: &str = "[data-sheet-close=\"user-menu-11\"]";

const OPENER: &str = "[data-user-opener]";

fn focus_in(phone: NodeRef<Div>, selector: &'static str) {
    let Some(phone) = phone.get_untracked() else {
        return;
    };
    let Ok(Some(element)) = phone.query_selector(selector) else {
        return;
    };
    let Ok(target) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

fn focus_later(phone: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(phone, selector));
}

#[component]
pub fn UserMenu11() -> impl IntoView {
    let phone = NodeRef::<Div>::new();
    let is_open = RwSignal::new(false);
    let open = move |_: ev::MouseEvent| {
        is_open.set(true);
        focus_later(phone, CLOSER);
    };
    let close = Callback::new(move |()| {
        is_open.set(false);
        focus_later(phone, OPENER);
    });
    let parcels = PARCELS.into_iter().map(|(name, state)| {
        view! {
            <li class=PARCEL>
                <span class="truncate text-[13px] font-medium">{name}</span>
                <span class="text-muted-foreground shrink-0 text-xs">{state}</span>
            </li>
        }
    });
    let rows = ROWS.iter().map(move |row| {
        let press = move |_: ev::MouseEvent| {
            toast::message(row.done, ToastOptions::new());
            close.run(());
        };
        view! {
            <button type="button" class=SHEET_ROW on:click=press>
                {(row.icon)(IconProps::builder().build())}
                {row.label}
            </button>
        }
    });
    view! {
        <div node_ref=phone class=PHONE>
            <div inert=move || is_open.get() class="flex flex-1 flex-col gap-3 p-4">
                <div class="flex items-center justify-between gap-3">
                    <h2 class="text-lg font-semibold">"Parcels"</h2>
                    <button
                        type="button"
                        data-user-opener=""
                        class=AVATAR_BUTTON
                        aria-label="Account of Ilan Brook"
                        aria-haspopup="dialog"
                        aria-expanded=move || is_open.get().to_string()
                        on:click=open
                    >
                        <Avatar seed="Ilan Brook" class="size-8" />
                    </button>
                </div>
                <ul class="flex flex-col gap-2">{parcels.collect_view()}</ul>
            </div>
            <InlineSheet
                side=InlineSheetSide::Bottom
                is_open=is_open
                on_close=close
                label="Your account"
                close_label="Close your account"
                closer=InlineSheetCloser::Grip
                name=SHEET_NAME
                panel_class="px-2 pb-2"
            >
                <div class="flex items-center gap-3 px-3 pb-3">
                    <Avatar seed="Ilan Brook" class="size-10" />
                    <div class="min-w-0">
                        <p class="truncate text-sm font-medium">"Ilan Brook"</p>
                        <p class="text-muted-foreground truncate text-xs">"ilan@halden.example"</p>
                    </div>
                </div>
                {rows.collect_view()}
            </InlineSheet>
        </div>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BellIcon, CreditCardIcon, Icon, IconProps, LogOutIcon, UserIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};
use ndekoui_dioxus::use_id;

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

const FOCUS_LATER: &str = r#"
const [id, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.getElementById(id)?.querySelector(selector)?.focus();
});
"#;

fn focus_later(id: String, selector: &'static str) {
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((id, selector));
}

#[component]
pub fn UserMenu11() -> Element {
    let phone_id = use_id();
    let mut is_open = use_signal(|| false);
    let opener_id = phone_id.clone();
    let closer_id = phone_id.clone();
    let open = move |_: MouseEvent| {
        is_open.set(true);
        focus_later(opener_id.clone(), CLOSER);
    };
    let close = use_callback(move |()| {
        is_open.set(false);
        focus_later(closer_id.clone(), OPENER);
    });
    rsx! {
        div { id: phone_id, class: PHONE,
            div { inert: is_open().then_some(true), class: "flex flex-1 flex-col gap-3 p-4",
                div { class: "flex items-center justify-between gap-3",
                    h2 { class: "text-lg font-semibold", "Parcels" }
                    button {
                        r#type: "button",
                        "data-user-opener": "",
                        class: AVATAR_BUTTON,
                        aria_label: "Account of Ilan Brook",
                        aria_haspopup: "dialog",
                        aria_expanded: is_open().to_string(),
                        onclick: open,
                        Avatar { seed: "Ilan Brook", class: "size-8" }
                    }
                }
                ul { class: "flex flex-col gap-2",
                    for (name, state) in PARCELS {
                        li { key: "{name}", class: PARCEL,
                            span { class: "truncate text-[13px] font-medium", "{name}" }
                            span { class: "text-muted-foreground shrink-0 text-xs", "{state}" }
                        }
                    }
                }
            }
            InlineSheet {
                side: InlineSheetSide::Bottom,
                is_open: is_open(),
                on_close: move |()| close.call(()),
                label: "Your account",
                close_label: "Close your account",
                closer: InlineSheetCloser::Grip,
                name: SHEET_NAME,
                panel_class: "px-2 pb-2",
                div { class: "flex items-center gap-3 px-3 pb-3",
                    Avatar { seed: "Ilan Brook", class: "size-10" }
                    div { class: "min-w-0",
                        p { class: "truncate text-sm font-medium", "Ilan Brook" }
                        p { class: "text-muted-foreground truncate text-xs", "ilan@halden.example" }
                    }
                }
                for row in ROWS.iter() {
                    button {
                        key: "{row.label}",
                        r#type: "button",
                        class: SHEET_ROW,
                        onclick: move |_| {
                            toast::message(row.done, ToastOptions::new());
                            close.call(());
                        },
                        {(row.icon)(IconProps::default())}
                        "{row.label}"
                    }
                }
            }
        }
    }
}

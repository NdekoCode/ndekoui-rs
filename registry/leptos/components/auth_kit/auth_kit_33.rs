use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    Icon, LaptopIcon, LoaderCircleIcon, LogOutIcon, MonitorIcon, SmartphoneIcon, TabletIcon,
};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, ICON_TILE, ROW, RowText, glyph,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

const REVOKE_MS: u64 = 900;

#[derive(Clone, Copy)]
struct Session {
    icon: Icon,
    name: &'static str,
    line: &'static str,
}

const SESSIONS: [Session; 4] = [
    Session {
        icon: MonitorIcon,
        name: "Desktop app on Windows",
        line: "Porto, Portugal. Active 20 minutes ago",
    },
    Session {
        icon: SmartphoneIcon,
        name: "Halden on a phone",
        line: "Porto, Portugal. Active yesterday",
    },
    Session {
        icon: TabletIcon,
        name: "Browser on a tablet",
        line: "Lisbon, Portugal. Active on 14 December",
    },
    Session {
        icon: LaptopIcon,
        name: "Browser on an old laptop",
        line: "Ghent, Belgium. Active on 2 November",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Open,
    Revoking,
    Revoked,
}

type Accesses = [Access; SESSIONS.len()];

fn open_count_of(accesses: &Accesses) -> usize {
    let open = accesses.iter().filter(|access| **access != Access::Revoked);
    open.count()
}

fn is_busy(accesses: &Accesses) -> bool {
    accesses.contains(&Access::Revoking)
}

fn all_revoking(accesses: Accesses) -> Accesses {
    accesses.map(|access| match access {
        Access::Open => Access::Revoking,
        other => other,
    })
}

fn all_settled(accesses: Accesses) -> Accesses {
    accesses.map(|access| match access {
        Access::Revoking => Access::Revoked,
        other => other,
    })
}

fn summary_of(open: usize) -> String {
    if open == 0 {
        return "Only this device is signed in".to_string();
    }
    let others = count_of(open, "other device", None);
    format!("This device and {others}")
}

#[component]
fn SessionRow(
    index: usize,
    accesses: RwSignal<Accesses>,
    on_revoke: Callback<usize>,
) -> impl IntoView {
    let session = SESSIONS[index];
    let access = move || accesses.with(|accesses| accesses[index]);
    let is_shown = Signal::derive(move || access() != Access::Revoked);
    let is_revoking = Signal::derive(move || access() == Access::Revoking);
    view! {
        <li>
            <Fold open=is_shown>
                <div class=ROW>
                    <span class=ICON_TILE>{glyph(session.icon, "size-4")}</span>
                    <RowText title=session.name line=session.line />
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        class="rounded-md"
                        disabled=is_revoking
                        attr:aria-label=format!("Sign out {}", session.name)
                        on_click=move |_| on_revoke.run(index)
                    >
                        <Show when=move || is_revoking.get()>
                            <LoaderCircleIcon class="size-3.5 animate-spin" />
                        </Show>
                        "Sign out"
                    </Button>
                </div>
            </Fold>
        </li>
    }
}

#[component]
pub fn AuthKit33() -> impl IntoView {
    let accesses = RwSignal::new([Access::Open; SESSIONS.len()]);
    let timeouts = use_timeouts();
    let open = Memo::new(move |_| accesses.with(open_count_of));
    let is_blocked = Signal::derive(move || accesses.with(is_busy));
    let line = Signal::derive(move || summary_of(open.get()));
    let settle = move || {
        let next = all_settled(accesses.get_untracked());
        accesses.set(next);
    };
    let revoke = Callback::new(move |index: usize| {
        accesses.update(|accesses| accesses[index] = Access::Revoking);
        timeouts.schedule(settle, REVOKE_MS);
    });
    let revoke_all = move |_: ev::MouseEvent| {
        let next = all_revoking(accesses.get_untracked());
        accesses.set(next);
        timeouts.schedule(settle, REVOKE_MS);
    };
    let rows = (0..SESSIONS.len())
        .map(move |index| view! { <SessionRow index=index accesses=accesses on_revoke=revoke /> });
    let foot_line = move || {
        if open.get() == 0 {
            return "Every other device has to sign in again.";
        }
        "If you do not recognise a device, sign it out and change your password."
    };

    view! {
        <AccountPanel
            class="max-w-xl"
            title="Active devices"
            line=line
            action=move || {
                view! {
                    <Show when=move || { open.get() > 0 }>
                        <Button
                            variant=ButtonVariant::Secondary
                            size=ButtonSize::Sm
                            class="rounded-md"
                            disabled=is_blocked
                            on_click=revoke_all
                        >
                            <LogOutIcon class="size-3.5" />
                            "Sign out everywhere else"
                        </Button>
                    </Show>
                }
            }
        >
            <div class=cn(&[ROW, "bg-primary/[0.05]"])>
                <span class=ICON_TILE>
                    <LaptopIcon />
                </span>
                <RowText title="Browser on a laptop" line="Porto, Portugal. Active now" />
                <Badge variant=BadgeVariant::Success>"This device"</Badge>
            </div>
            <ul class="flex flex-col">{rows.collect_view()}</ul>
            <p
                aria-live="polite"
                class="text-muted-foreground px-4 py-3 text-xs text-pretty sm:px-5"
            >
                {foot_line}
            </p>
        </AccountPanel>
    }
}

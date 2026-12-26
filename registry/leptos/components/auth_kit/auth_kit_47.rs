use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BellIcon, CheckIcon, FileTextIcon, FingerprintIcon, Icon, LoaderCircleIcon, MailIcon,
    ShieldCheckIcon, SmartphoneIcon,
};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, ROW, RowText, glyph,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TURN_ON_MS: u64 = 900;

const GROUP_LABEL: &str = "text-muted-foreground px-4 pt-3 pb-1 text-xs font-medium sm:px-5";

#[derive(Clone, Copy)]
struct Protection {
    icon: Icon,
    title: &'static str,
    benefit: &'static str,
    state: &'static str,
    action: &'static str,
}

const PROTECTIONS: [Protection; 5] = [
    Protection {
        icon: SmartphoneIcon,
        title: "Two-factor sign in",
        benefit: "A stolen password is not enough to get in",
        state: "Codes from your authenticator app",
        action: "Turn on",
    },
    Protection {
        icon: FileTextIcon,
        title: "Recovery codes",
        benefit: "A way back in if you lose your phone",
        state: "10 codes left, created today",
        action: "Create",
    },
    Protection {
        icon: FingerprintIcon,
        title: "Passkey",
        benefit: "Sign in with your finger, nothing to type or leak",
        state: "Work laptop",
        action: "Add",
    },
    Protection {
        icon: MailIcon,
        title: "Recovery email",
        benefit: "Where we write if your main address is lost",
        state: "ines.valcourt@postbox.example",
        action: "Add",
    },
    Protection {
        icon: BellIcon,
        title: "Sign in alerts",
        benefit: "An email when a new device signs in",
        state: "Sent to your main email",
        action: "Turn on",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Power {
    Off,
    Starting,
    On,
}

type Powers = [Power; PROTECTIONS.len()];

const FIRST_POWERS: Powers = [Power::Off, Power::Off, Power::On, Power::On, Power::Off];

fn missing_of(powers: &Powers) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..powers.len()).collect();
    indexes.retain(|index| powers[*index] != Power::On);
    indexes
}

fn active_of(powers: &Powers) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..powers.len()).collect();
    indexes.retain(|index| powers[*index] == Power::On);
    indexes
}

fn summary_of(missing: usize) -> String {
    if missing == 0 {
        return "Every protection is on".to_string();
    }
    count_of(missing, "protection is off", Some("protections are off"))
}

fn action_variant_of(is_first: bool) -> ButtonVariant {
    if is_first {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

#[component]
fn MissingRow(
    index: usize,
    powers: RwSignal<Powers>,
    #[prop(into)] on_start: Callback<()>,
) -> impl IntoView {
    let protection = PROTECTIONS[index];
    let is_starting =
        Signal::derive(move || powers.with(|powers| powers[index] == Power::Starting));
    let variant = Signal::derive(move || {
        let first = powers.with(|powers| missing_of(powers).first().copied());
        action_variant_of(first == Some(index))
    });
    view! {
        <li class=cn(&[ROW, ENTER])>
            <span class=ICON_TILE>{glyph(protection.icon, "size-4")}</span>
            <RowText title=protection.title line=protection.benefit />
            <Button
                variant=variant
                size=ButtonSize::Sm
                class="rounded-md"
                disabled=is_starting
                attr:aria-label=format!("{} {}", protection.action, protection.title)
                on_click=move |_| on_start.run(())
            >
                <Show when=move || is_starting.get()>
                    <LoaderCircleIcon class="size-3.5 animate-spin" />
                </Show>
                {protection.action}
            </Button>
        </li>
    }
}

#[component]
fn ActiveRow(index: usize, powers: RwSignal<Powers>) -> impl IntoView {
    let protection = PROTECTIONS[index];
    let stop = move |_: ev::MouseEvent| powers.update(|powers| powers[index] = Power::Off);
    view! {
        <li class=cn(&[ROW, ENTER])>
            <span class="bg-success/15 text-success-foreground flex size-8 shrink-0 items-center justify-center rounded-lg">
                <CheckIcon class="size-4" />
            </span>
            <RowText title=protection.title line=protection.state />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                class="text-muted-foreground"
                attr:aria-label=format!("Turn off {}", protection.title)
                on_click=stop
            >
                "Turn off"
            </Button>
        </li>
    }
}

#[component]
pub fn AuthKit47() -> impl IntoView {
    let powers = RwSignal::new(FIRST_POWERS);
    let timeouts = use_timeouts();
    let missing = Memo::new(move |_| powers.with(missing_of));
    let active = Memo::new(move |_| powers.with(active_of));
    let line = Signal::derive(move || summary_of(missing.with(Vec::len)));
    let set_power = move |index: usize, power: Power| {
        powers.update(|powers| powers[index] = power);
    };
    let start = move |index: usize| {
        set_power(index, Power::Starting);
        timeouts.schedule(move || set_power(index, Power::On), TURN_ON_MS);
    };
    let all_on = || {
        view! {
            <p
                role="status"
                class=cn(
                    &[
                        "bg-success/10 text-success-foreground mx-4 mb-1 flex items-center gap-2 rounded-lg p-3 text-pretty sm:mx-5",
                        ENTER,
                    ],
                )
            >
                <ShieldCheckIcon class="size-4 shrink-0" />
                "Nothing left to do. We write to you if that changes."
            </p>
        }
    };

    view! {
        <AccountPanel class="max-w-xl" title="Account security" line=line>
            <Show when=move || missing.with(|missing| !missing.is_empty()) fallback=all_on>
                <h3 class=GROUP_LABEL>"To turn on, the most useful first"</h3>
                <ul class="hairline-divide-y divide-border flex flex-col">
                    <For each=move || missing.get() key=|index| *index let:index>
                        <MissingRow index=index powers=powers on_start=move |()| start(index) />
                    </For>
                </ul>
            </Show>
            <Show when=move || active.with(|active| !active.is_empty())>
                <h3 class=GROUP_LABEL>"On"</h3>
                <ul class="hairline-divide-y divide-border flex flex-col pb-1">
                    <For each=move || active.get() key=|index| *index let:index>
                        <ActiveRow index=index powers=powers />
                    </For>
                </ul>
            </Show>
        </AccountPanel>
    }
}

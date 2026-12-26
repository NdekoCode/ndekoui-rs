use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronRightIcon, ShieldAlertIcon, ShieldBanIcon};
use ndekoui_leptos::use_id;

use crate::components::crypto::parts::panel::{DetailRow, Outcome, Panel, orb_tone_of};
use crate::components::crypto::parts::wallet::{token_of, usd_of, value_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const SITE: &str = "claim.pinecone-market.example";

const RAW: &str =
    "approve(spender: trn17be1…q940c9, amount: unlimited)\nvalid until: never\nnetwork: tarnway";

struct Finding {
    title: &'static str,
    text: &'static str,
}

const FINDINGS: [Finding; 3] = [
    Finding {
        title: "It can take all your TRN",
        text: "The request has no limit and no end date.",
    },
    Finding {
        title: "The site is 2 days old",
        text: "It copies the name of an app you already use.",
    },
    Finding {
        title: "The receiver is unknown",
        text: "None of your past transactions went there.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Open,
    Rejected,
    Signed,
}

fn choice_title_of(choice: Choice) -> &'static str {
    match choice {
        Choice::Signed => "The request is signed",
        _ => "The request is rejected",
    }
}

fn choice_words_of(choice: Choice) -> &'static str {
    match choice {
        Choice::Signed => {
            "This app can now move your TRN. Revoke the permission as soon as you can."
        }
        _ => "Nothing was signed. The site is blocked on this device.",
    }
}

#[component]
pub fn Crypto20() -> impl IntoView {
    let choice = RwSignal::new(Choice::Open);
    let accepts = RwSignal::new(false);
    let shows_raw = RwSignal::new(false);
    let check_id = StoredValue::new(use_id());
    let is_refused = Signal::derive(move || !accepts.get());
    let hint = Signal::derive(move || {
        let is_open = choice.get() == Choice::Open;
        is_open.then(|| SITE.to_string())
    });

    let reopen = Callback::new(move |_: ev::MouseEvent| {
        accepts.set(false);
        choice.set(Choice::Open);
    });
    let reject = Callback::new(move |_: ev::MouseEvent| choice.set(Choice::Rejected));
    let sign = Callback::new(move |_: ev::MouseEvent| choice.set(Choice::Signed));
    let toggle_raw = move |_| shows_raw.update(|shows| *shows = !*shows);

    let form = move || {
        let at_risk = usd_of(value_of(token_of("TRN")));
        let findings = FINDINGS.into_iter().map(|finding| {
            view! {
                <li class="flex flex-col">
                    <span class="text-[13px] font-medium">{finding.title}</span>
                    <span class="text-muted-foreground text-xs text-pretty">{finding.text}</span>
                </li>
            }
        });
        view! {
            <div role="alert" class="bg-destructive/10 flex flex-col gap-3 rounded-lg p-4">
                <div class="text-destructive-ink flex items-center gap-2">
                    <ShieldAlertIcon class="size-5 shrink-0" />
                    <p class="text-sm font-medium text-balance">
                        "This request looks like a theft"
                    </p>
                </div>
                <ul class="flex flex-col gap-2.5">{findings.collect_view()}</ul>
            </div>
            <DetailRow label="You could lose">{at_risk} ", illustrative"</DetailRow>
            <div>
                <button
                    type="button"
                    aria-expanded=move || shows_raw.get().to_string()
                    class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex cursor-pointer items-center gap-1.5 rounded-sm text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px]"
                    on:click=toggle_raw
                >
                    <ChevronRightIcon class="size-3.5 transition-[rotate] duration-150 in-aria-expanded:rotate-90" />
                    "What the site asked, word for word"
                </button>
                <Fold open=shows_raw>
                    <pre class="bg-foreground/[0.04] mt-2 rounded-lg p-3 font-mono text-xs whitespace-pre-wrap">
                        {RAW}
                    </pre>
                </Fold>
            </div>
            <Button size=ButtonSize::Lg class="w-full" on_click=reject>
                <ShieldBanIcon />
                "Reject and block the site"
            </Button>
            <div class="flex flex-col gap-3">
                <div class="flex items-start gap-2.5">
                    <Checkbox
                        id=check_id.get_value()
                        checked=accepts
                        on_checked_change=move |next: bool| accepts.set(next)
                        class="mt-0.5"
                    />
                    <Label
                        attr:r#for=check_id.get_value()
                        class="text-muted-foreground leading-snug font-normal"
                    >
                        "I know this app and accept that it can take all my TRN."
                    </Label>
                </div>
                <Button
                    variant=ButtonVariant::Destructive
                    class="w-full"
                    disabled=is_refused
                    on_click=sign
                >
                    "Sign anyway"
                </Button>
            </div>
        }
    };
    let body = move || {
        let current = choice.get();
        if current == Choice::Open {
            return form().into_any();
        }
        let is_safe = current != Choice::Signed;
        view! {
            <Outcome
                tone=orb_tone_of(is_safe)
                title=choice_title_of(current)
                text=choice_words_of(current)
            >
                <Button variant=ButtonVariant::Outline on_click=reopen>
                    "Look at the request again"
                </Button>
            </Outcome>
        }
        .into_any()
    };

    view! {
        <Panel title="Signature request" hint=hint>
            {body}
        </Panel>
    }
}

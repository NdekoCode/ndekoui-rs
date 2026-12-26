use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, CheckIcon, CircleCheckIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, ENTER, PANEL_FOOT, ROW, RowText,
};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::progress::Progress;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

const MEMBERS: usize = 14;

const FIRST_GRACE: &str = "14";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Person {
    name: &'static str,
    line: &'static str,
}

const MISSING: [Person; 4] = [
    Person {
        name: "Oskar Lindqvist-Moreau",
        line: "Admin, signs in with a password only",
    },
    Person {
        name: "Tomas Reyle",
        line: "Viewer, signs in with a password only",
    },
    Person {
        name: "Amara Dunfield",
        line: "Member, started the set-up and did not finish",
    },
    Person {
        name: "Juno Hask",
        line: "Viewer, has not signed in yet",
    },
];

type Reminded = [bool; MISSING.len()];

fn grace_segments() -> Vec<Segment> {
    vec![
        Segment::new("7", "7 days"),
        Segment::new(FIRST_GRACE, "14 days"),
        Segment::new("30", "30 days"),
    ]
}

fn protected_count() -> usize {
    MEMBERS - MISSING.len()
}

fn reminded_count_of(reminded: &Reminded) -> usize {
    reminded.iter().filter(|is_reminded| **is_reminded).count()
}

fn consequence_of(is_required: bool, grace: &str) -> String {
    if is_required {
        return format!("Without it after {grace} days, a member can only open the set-up screen");
    }
    "Members choose for themselves, nobody is blocked".to_string()
}

fn remind_line_of(waiting: usize) -> String {
    if waiting == 0 {
        return "Everyone here has been reminded".to_string();
    }
    count_of(waiting, "person to remind", Some("people to remind"))
}

#[component]
fn MissingRow(index: usize, reminded: RwSignal<Reminded>) -> impl IntoView {
    let person = MISSING[index];
    let is_reminded = move || reminded.with(|reminded| reminded[index]);
    let remind = move |_: ev::MouseEvent| reminded.update(|reminded| reminded[index] = true);
    let action = move || {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="rounded-md"
                attr:aria-label=format!("Remind {}", person.name)
                on_click=remind
            >
                "Remind"
            </Button>
        }
    };
    view! {
        <li class=ROW>
            <Avatar seed=person.name class="size-8 shrink-0" />
            <RowText title=person.name line=person.line />
            <Show when=is_reminded fallback=action>
                <span
                    role="status"
                    class=cn(
                        &["text-success-foreground flex h-7 items-center gap-1.5 text-xs", ENTER],
                    )
                >
                    <CheckIcon class="size-3.5" />
                    "Reminded"
                </span>
            </Show>
        </li>
    }
}

#[component]
pub fn AuthKit43() -> impl IntoView {
    let is_required = RwSignal::new(true);
    let grace = RwSignal::new(FIRST_GRACE.to_string());
    let reminded = RwSignal::new([false; MISSING.len()]);
    let waiting = Memo::new(move |_| MISSING.len() - reminded.with(reminded_count_of));
    let is_done = Signal::derive(move || waiting.get() == 0);
    let protected = protected_count();
    let set_up = protected as f64;
    let total = MEMBERS as f64;
    let consequence = move || grace.with(|grace| consequence_of(is_required.get(), grace));
    let change_required = move |is_on: bool| is_required.set(is_on);
    let change_grace = move |days: String| grace.set(days);
    let remind_all = move |_: ev::MouseEvent| {
        reminded.set([true; MISSING.len()]);
        toast::success("Reminders sent", ToastOptions::new());
    };
    let rows =
        (0..MISSING.len()).map(move |index| view! { <MissingRow index=index reminded=reminded /> });

    view! {
        <AccountPanel
            class="max-w-xl"
            title="Two-factor sign in"
            line="A code or a passkey on top of the password, for all of Fernhollow"
            action=move || {
                view! {
                    <Switch
                        attr:aria-label="Require two-factor sign in"
                        checked=is_required
                        on_checked_change=change_required
                    />
                }
            }
        >
            <div class="flex flex-col px-4 pb-4 sm:px-5">
                <p aria-live="polite" class="text-muted-foreground text-pretty">
                    {consequence}
                </p>
                <Fold open=is_required>
                    <div class="flex flex-wrap items-center justify-between gap-2 pt-3">
                        <span class="font-medium">"Time to set it up"</span>
                        <Segments
                            value=grace
                            segments=grace_segments()
                            label="Time to set it up"
                            on_value_change=change_grace
                        />
                    </div>
                </Fold>
            </div>
            <div class="bg-foreground/[0.03] mx-4 mb-3 flex flex-col gap-2.5 rounded-lg p-3 sm:mx-5">
                <p class="flex items-center gap-2">
                    <CircleCheckIcon class="text-success-foreground size-4 shrink-0" />
                    <span class="tabular-nums">
                        {format!("{protected} of {MEMBERS} members are set up")}
                    </span>
                </p>
                <Progress
                    attr:aria-label="Members with two-factor sign in"
                    value=set_up
                    max=total
                >
                    ""
                </Progress>
            </div>
            <h3 class="text-muted-foreground px-4 pt-1 text-xs font-medium sm:px-5">
                "Still missing it"
            </h3>
            <ul class="hairline-divide-y divide-border flex flex-col">{rows.collect_view()}</ul>
            <div class=PANEL_FOOT>
                <span aria-live="polite" class="tabular-nums">
                    {move || remind_line_of(waiting.get())}
                </span>
                <Button
                    variant=ButtonVariant::Secondary
                    size=ButtonSize::Sm
                    class="rounded-md"
                    disabled=is_done
                    on_click=remind_all
                >
                    <BellIcon class="size-3.5" />
                    "Remind everyone"
                </Button>
            </div>
        </AccountPanel>
    }
}
